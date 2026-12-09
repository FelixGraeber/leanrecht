//! Static site for leanrecht.de, generated from the result files.
//!
//! `bauen` writes one self-contained `index.html` (styles, script and data inline, no CDN), the
//! same data as `data.json`, `CNAME`, and every Lean certificate the page cites under
//! `zertifikate/`. Every number on the page is read from `results/`, `fixtures/` and `lean/` at
//! build time; nothing is typed into the template.

use crate::audit::{AuditEintrag, AuditRegistry, Erwartung, Urteil, erwartung_erfuellt};
use crate::model::{Gegenbeleg, Pfad};
use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const VORLAGE: &str = include_str!("site_vorlage.html");
/// Longest quote shown per finding (characters around the citation).
const ZITAT_FENSTER: usize = 420;
/// Lines of a certificate excerpt before only the theorems are kept.
const AUSZUG_ZEILEN: usize = 220;

#[derive(Debug, Clone, Deserialize)]
pub struct QuelleJson {
    pub bjnr_doknr: String,
    pub gii_slug: String,
    pub jurabk: String,
    pub fassung_stand: String,
    pub source_sha256: String,
    pub einheit: String,
    pub pfad: Pfad,
    pub byte_span: (usize, usize),
}

#[derive(Debug, Clone, Deserialize)]
pub struct VerweisJson {
    pub quelle: QuelleJson,
    pub zitat: String,
    pub fundtext: String,
    pub ziel_slug: Option<String>,
    pub ziel_einheit: String,
    pub ziel_pfad: Pfad,
    pub zeitbindung: Value,
    pub funktion: String,
}

/// A finding as `scan-sanctions` writes it (only the fields the page shows).
#[derive(Debug, Clone, Deserialize)]
pub struct BefundJson {
    pub id: String,
    pub kategorie: String,
    pub konfidenz: String,
    pub titel: String,
    pub verweis: VerweisJson,
    pub status: String,
    pub ziel_detail: String,
    pub gegenbeleg: Gegenbeleg,
    pub zertifikat: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SanktionsBericht {
    pub korpus: Value,
    pub statistik: Value,
    pub befunde: Vec<BefundJson>,
    pub dauer_ms: Value,
}

/// Lean side of the project, read from the sources (the gate itself is `lean/scripts/audit.sh`).
#[derive(Debug, Clone, Default)]
pub struct LeanStand {
    /// `theorem` declarations in `Kernel.lean` and `Certs/*.lean` (what `audit.sh` probes).
    pub theoreme: usize,
    pub kernel_theoreme: usize,
    pub zertifikat_dateien: usize,
    /// Occurrences of `sorry`, `admit`, `native_decide` (same pattern as `audit.sh`).
    pub verbotene: usize,
    /// `axiom` / `opaque` declarations.
    pub eigene_axiome: usize,
    /// Statement of `repeal_trifft_jeden_zitierenden` as written in the kernel.
    pub repeal_satz: String,
    /// Certificate module (file stem) → file.
    pub zertifikate: BTreeMap<String, PathBuf>,
}

pub struct Quellen {
    pub sanktionen: SanktionsBericht,
    pub hdr: Value,
    pub ci: Value,
    pub ci2: Value,
    pub anker: Value,
    pub audit: AuditRegistry,
    pub lean: LeanStand,
}

fn json_lesen<T: DeserializeOwned>(pfad: &Path) -> Result<T> {
    let text = std::fs::read_to_string(pfad).with_context(|| format!("{}", pfad.display()))?;
    serde_json::from_str(&text).with_context(|| format!("{} parsen", pfad.display()))
}

static VERBOTEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(sorry|admit|native_decide)\b").unwrap());
static AXIOM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^\s*(axiom|opaque)\b").unwrap());
static THEOREM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^theorem (\S+)").unwrap());

impl LeanStand {
    pub fn laden(lean_dir: &Path) -> Result<Self> {
        let wurzel = lean_dir.join("LeanRecht");
        let kernel_pfad = wurzel.join("Kernel.lean");
        let kernel = std::fs::read_to_string(&kernel_pfad)
            .with_context(|| format!("{}", kernel_pfad.display()))?;
        let mut s = LeanStand {
            kernel_theoreme: THEOREM.find_iter(&kernel).count(),
            repeal_satz: satz_aus(&kernel, "repeal_trifft_jeden_zitierenden")
                .context("Kernel.lean: repeal_trifft_jeden_zitierenden fehlt")?,
            ..Default::default()
        };
        // Same scope as the text check in `audit.sh`: everything under `LeanRecht/`.
        let mut dateien = lean_dateien(&wurzel)?;
        dateien.extend(lean_dateien(&wurzel.join("Certs"))?);
        for d in &dateien {
            let text = std::fs::read_to_string(d).with_context(|| format!("{}", d.display()))?;
            s.verbotene += VERBOTEN.find_iter(&text).count();
            s.eigene_axiome += AXIOM.find_iter(&text).count();
        }
        for d in lean_dateien(&wurzel.join("Certs"))? {
            let text = std::fs::read_to_string(&d)?;
            s.theoreme += THEOREM.find_iter(&text).count();
            let modul = d.file_stem().unwrap().to_string_lossy().into_owned();
            s.zertifikate.insert(modul, d);
        }
        s.zertifikat_dateien = s.zertifikate.len();
        s.theoreme += s.kernel_theoreme;
        Ok(s)
    }
}

fn lean_dateien(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .with_context(|| format!("{}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "lean"))
        .collect();
    v.sort();
    Ok(v)
}

/// The declaration head of a theorem: from `theorem <name>` up to and including `:= by` / `:=`.
fn satz_aus(text: &str, name: &str) -> Option<String> {
    let start = text.find(&format!("theorem {name} "))?;
    let rest = &text[start..];
    let ende = rest.find(":=")?;
    Some(format!("{} :=", rest[..ende].trim_end()))
}

impl Quellen {
    pub fn laden(results_dir: &Path, lean_dir: &Path, fixtures_dir: &Path) -> Result<Self> {
        Ok(Quellen {
            sanktionen: json_lesen(&results_dir.join("sanctions_report.json"))?,
            hdr: json_lesen(&results_dir.join("hdr_bench.json"))?,
            ci: json_lesen(&results_dir.join("ci_report.json"))?,
            ci2: json_lesen(&results_dir.join("ci_report_szenario2.json"))?,
            anker: json_lesen(&results_dir.join("anchor_report.json"))?,
            audit: AuditRegistry::laden(&fixtures_dir.join("audit_verifiziert.json"))?,
            lean: LeanStand::laden(lean_dir)?,
        })
    }
}

/// gesetze-im-internet.de page of a unit; the law's index when the unit has no page of its own.
pub fn gii_url(slug: &str, einheit: &str) -> String {
    let basis = format!("https://www.gesetze-im-internet.de/{slug}/");
    let seite = |p: &str, n: &str| {
        n.chars()
            .all(|c| c.is_ascii_alphanumeric())
            .then(|| format!("{basis}{p}{n}.html"))
    };
    einheit
        .strip_prefix("§ ")
        .and_then(|n| seite("__", n))
        .or_else(|| {
            einheit
                .strip_prefix("Art. ")
                .or_else(|| einheit.strip_prefix("Art "))
                .and_then(|n| seite("art_", n))
        })
        .unwrap_or_else(|| format!("{basis}index.html"))
}

/// German digit grouping: 375742 → "375.742".
pub fn tausender(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

/// "0,95" for 0.95 with the given decimals.
pub fn dezimal(x: f64, stellen: usize) -> String {
    format!("{x:.stellen$}").replace('.', ",")
}

/// At most `ZITAT_FENSTER` characters of the quote, centred on the citation.
fn zitat_fenster(zitat: &str, fundtext: &str) -> String {
    let zeichen: Vec<char> = zitat.chars().collect();
    if zeichen.len() <= ZITAT_FENSTER {
        return zitat.to_string();
    }
    let pos = zitat
        .find(fundtext)
        .map(|b| zitat[..b].chars().count())
        .unwrap_or(0);
    let start = pos.saturating_sub(ZITAT_FENSTER / 3);
    let ende = (start + ZITAT_FENSTER).min(zeichen.len());
    let mut s: String = zeichen[start..ende].iter().collect();
    if start > 0 {
        s.insert_str(0, "… ");
    }
    if ende < zeichen.len() {
        s.push_str(" …");
    }
    s
}

fn gegenbeleg_json(g: &Gegenbeleg) -> Value {
    let (art, text) = match g {
        Gegenbeleg::Keiner => return Value::Null,
        Gegenbeleg::HerausgeberHinweis(t) => ("Herausgeberhinweis", t),
        Gegenbeleg::Entsprechungsklausel(t) => ("Entsprechungsklausel", t),
        Gegenbeleg::Fortgeltungsanordnung(t) => ("Fortgeltungsanordnung", t),
        Gegenbeleg::Uebergangsvorschrift(t) => ("Übergangsvorschrift", t),
    };
    json!({ "art": art, "text": text })
}

fn zeitbindung_text(z: &Value) -> String {
    match z {
        Value::String(s) => s.clone(),
        Value::Object(m) => m
            .iter()
            .map(|(k, v)| format!("{k}: {}", v.as_str().unwrap_or_default()))
            .collect::<Vec<_>>()
            .join(", "),
        _ => String::new(),
    }
}

fn modul_kurz(zertifikat: &str) -> &str {
    zertifikat.rsplit('.').next().unwrap_or(zertifikat)
}

fn befund_json(b: &BefundJson) -> Value {
    let v = &b.verweis;
    let q = &v.quelle;
    let ziel = format!("{}{}", v.ziel_einheit, v.ziel_pfad.anzeige());
    json!({
        "id": b.id,
        "kategorie": b.kategorie,
        "konfidenz": b.konfidenz,
        "titel": b.titel,
        "status": b.status,
        "ziel_detail": b.ziel_detail,
        "quelle": {
            "jurabk": q.jurabk,
            "slug": q.gii_slug,
            "stelle": format!("{} {}{}", q.jurabk, q.einheit, q.pfad.anzeige()),
            "fassung": q.fassung_stand,
            "sha256": q.source_sha256,
            "byte_span": [q.byte_span.0, q.byte_span.1],
            "datei": format!("data/gii/xml/{}/{}.xml", q.gii_slug, q.bjnr_doknr),
            "gii_url": gii_url(&q.gii_slug, &q.einheit),
            "xml_url": format!("https://www.gesetze-im-internet.de/{}/xml.zip", q.gii_slug),
        },
        "zitat": zitat_fenster(&v.zitat, &v.fundtext),
        "fundtext": v.fundtext,
        "ziel": ziel,
        "ziel_slug": v.ziel_slug,
        "ziel_url": v.ziel_slug.as_deref().map(|s| gii_url(s, &v.ziel_einheit)),
        "zeitbindung": zeitbindung_text(&v.zeitbindung),
        "funktion": v.funktion,
        "gegenbeleg": gegenbeleg_json(&b.gegenbeleg),
        "zertifikat": b.zertifikat.as_deref().map(modul_kurz),
    })
}

/// Shortened certificate text: long index lists and runs of similar definitions are folded into
/// Lean comments that say how much was left out; theorems are always kept.
pub fn zertifikat_auszug(text: &str, datei: &str) -> String {
    let zeilen: Vec<&str> = text.lines().collect();
    let mut out: Vec<String> = Vec::new();
    // Pass 1: fold runs of list entries (`{ enbez := …`, `{ label := …`).
    let ist_eintrag = |z: &str| {
        let t = z.trim_start();
        t.starts_with("{ enbez :=") || t.starts_with("{ label :=") || t.starts_with("}] }")
    };
    let mut i = 0;
    while i < zeilen.len() {
        if !ist_eintrag(zeilen[i]) {
            out.push(zeilen[i].to_string());
            i += 1;
            continue;
        }
        let start = i;
        while i < zeilen.len() && ist_eintrag(zeilen[i]) {
            i += 1;
        }
        let lauf = &zeilen[start..i];
        if lauf.len() <= 10 {
            out.extend(lauf.iter().map(|z| z.to_string()));
            continue;
        }
        let behalten: BTreeSet<usize> = (0..4)
            .chain(lauf.len() - 2..lauf.len())
            .chain(
                lauf.iter()
                    .enumerate()
                    .filter(|(_, z)| z.contains("status :="))
                    .map(|(k, _)| k)
                    .take(6),
            )
            .collect();
        let einrueckung: String = lauf[0].chars().take_while(|c| c.is_whitespace()).collect();
        let mut vorher = None;
        for &k in &behalten {
            if let Some(v) = vorher
                && k > v + 1
            {
                out.push(format!(
                    "{einrueckung}-- … {} Einträge ausgelassen",
                    k - v - 1
                ));
            }
            out.push(lauf[k].to_string());
            vorher = Some(k);
        }
    }
    // Pass 2: keep the first three of a run of `def v<n>` blocks (blank-line separated).
    let bloecke: Vec<Vec<String>> = out
        .split(|z| z.trim().is_empty())
        .map(|b| b.to_vec())
        .filter(|b| !b.is_empty())
        .collect();
    let schluessel = |b: &[String]| -> Option<String> {
        b.iter().find(|z| z.starts_with("def ")).and_then(|z| {
            let name = z[4..].split_whitespace().next()?;
            let stamm = name.trim_end_matches(|c: char| c.is_ascii_digit());
            (stamm.len() < name.len()).then(|| stamm.to_string())
        })
    };
    let mut gefaltet: Vec<Vec<String>> = Vec::new();
    let mut k = 0;
    while k < bloecke.len() {
        let Some(s) = schluessel(&bloecke[k]) else {
            gefaltet.push(bloecke[k].clone());
            k += 1;
            continue;
        };
        let start = k;
        while k < bloecke.len() && schluessel(&bloecke[k]).as_deref() == Some(s.as_str()) {
            k += 1;
        }
        gefaltet.extend(bloecke[start..k].iter().take(3).cloned());
        if k - start > 3 {
            gefaltet.push(vec![format!(
                "-- … {} weitere Definitionen `{s}…` ausgelassen",
                k - start - 3
            )]);
        }
    }
    // Pass 3: when still long, keep the header, the namespace and every block with a theorem.
    let anzahl: usize = gefaltet.iter().map(|b| b.len() + 1).sum();
    if anzahl > AUSZUG_ZEILEN {
        let mut ausgelassen = 0;
        let mut knapp = Vec::new();
        for (n, b) in gefaltet.into_iter().enumerate() {
            let wichtig = n < 3
                || b.iter().any(|z| {
                    z.starts_with("theorem ")
                        || z.starts_with("namespace ")
                        || z.starts_with("end ")
                        || z.starts_with("open ")
                });
            if wichtig {
                if ausgelassen > 0 {
                    knapp.push(vec![format!("-- … {ausgelassen} Definitionen ausgelassen")]);
                    ausgelassen = 0;
                }
                knapp.push(b);
            } else {
                ausgelassen += 1;
            }
        }
        gefaltet = knapp;
    }
    let mut s = gefaltet
        .iter()
        .map(|b| b.join("\n"))
        .collect::<Vec<_>>()
        .join("\n\n");
    s.push_str(&format!("\n\n-- Vollständige Datei: {datei}\n"));
    s
}

fn zertifikat_json(modul: &str, pfad: &Path) -> Result<Value> {
    let text = std::fs::read_to_string(pfad).with_context(|| format!("{}", pfad.display()))?;
    let datei = format!("zertifikate/{modul}.lean");
    Ok(json!({
        "modul": format!("LeanRecht.Certs.{modul}"),
        "datei": datei,
        "bytes": text.len(),
        "zeilen": text.lines().count(),
        "theoreme": THEOREM.captures_iter(&text).map(|c| c[1].to_string()).collect::<Vec<_>>(),
        "auszug": zertifikat_auszug(&text, &datei),
    }))
}

fn urteil_name(u: Urteil) -> &'static str {
    match u {
        Urteil::EchterFehler => "echter_fehler",
        Urteil::Gegenbeleg => "gegenbeleg",
        Urteil::Fehlalarm => "fehlalarm",
    }
}

fn erwartung_name(e: Erwartung) -> &'static str {
    match e {
        Erwartung::Befund => "befund",
        Erwartung::BefundMitGegenbeleg => "befund_mit_gegenbeleg",
        Erwartung::Datenfehler => "datenfehler",
        Erwartung::KeinBefund => "kein_befund",
        Erwartung::Anker => "anker",
    }
}

/// Plain-language result of comparing today's scanner output with the registry.
fn abgleich(e: &AuditEintrag, befunde: &BTreeMap<&str, &BefundJson>, ci: &Value) -> (bool, String) {
    if e.erwartung == Erwartung::Anker {
        let behoben = ci["zusammenfassung"]["behobene_bestandsfehler"]
            .as_u64()
            .unwrap_or(0);
        let neu = ci["zusammenfassung"]["neu_eingefuehrte_fehler"]
            .as_u64()
            .unwrap_or(0);
        return (
            behoben >= 1 && neu == 0,
            format!("ci-lint BR-Drs. 692/26: {behoben} behoben, {neu} neu (Anker-Prüfung)"),
        );
    }
    let ok = e.befund_ids.iter().all(|id| {
        let g = befunde
            .get(id.as_str())
            .map(|b| (b.konfidenz.as_str(), &b.gegenbeleg));
        erwartung_erfuellt(e.erwartung, g)
    });
    let n = e.befund_ids.len();
    let gemeldet = e
        .befund_ids
        .iter()
        .filter(|id| befunde.contains_key(id.as_str()))
        .count();
    let text = match e.erwartung {
        Erwartung::KeinBefund if gemeldet == 0 => {
            format!("Scanner meldet keinen der {n} früheren Treffer mehr")
        }
        Erwartung::KeinBefund => format!("{gemeldet} von {n} früheren Treffern noch gemeldet"),
        Erwartung::Datenfehler => {
            "Gemeldet mit Konfidenz „niedrig“ und kuratiertem GII-Datenfehler".to_string()
        }
        Erwartung::BefundMitGegenbeleg => {
            format!("{gemeldet} von {n} gemeldet, Gegenbeleg vom Scanner gefunden")
        }
        _ => format!("{gemeldet} von {n} gemeldet"),
    };
    (ok, text)
}

fn runde_text(r: &AuditRegistry, id: &str) -> String {
    r.runden
        .iter()
        .find(|x| x.id == id)
        .map(|x| format!("{} ({}, {})", x.id, x.pruefer, x.datum))
        .unwrap_or_else(|| id.to_string())
}

fn ci_zeile(z: &Value) -> Value {
    json!({
        "quelle": z["quelle"], "quelle_slug": z["quelle_slug"], "ziel": z["ziel"],
        "fundtext": z["fundtext"], "vorher": z["status_vorher"], "nachher": z["status_nachher"],
        "hinweis": z["hinweis"], "richtung": z["richtung"],
    })
}

fn ci_szenario(c: &Value, lean: &LeanStand, synthetisch: bool) -> Value {
    let zeilen = |k: &str| -> Vec<Value> {
        c[k].as_array()
            .map(|a| a.iter().map(ci_zeile).collect())
            .unwrap_or_default()
    };
    let neu = zeilen("neu_eingefuehrte_fehler");
    let gesetze: BTreeSet<&str> = c["neu_eingefuehrte_fehler"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|z| z["quelle_slug"].as_str())
        .collect();
    let modul = c["zertifikat"].as_str().map(modul_kurz).unwrap_or_default();
    json!({
        "synthetisch": synthetisch,
        "drucksache": c["entwurf"]["drucksache"],
        "titel": c["entwurf"]["titel"],
        "pfad": c["entwurf"]["pfad"],
        "sha256": c["entwurf"]["sha256"],
        "quelle": c["entwurf"]["quelle"],
        "hinweis": c["entwurf"]["hinweis"],
        "zusammenfassung": c["zusammenfassung"],
        "stichtage": c["stichtage"].as_array().map(|a| a.iter().map(|s| json!({
            "stichtag": s["stichtag"], "artikel": s["artikel"], "befehle": s["befehle"],
            "geaenderte_einheiten": s["geaenderte_einheiten"],
            "vorwaerts_vorher": s["vorwaerts_verweise_vorher"], "vorwaerts_nachher": s["vorwaerts_verweise_nachher"],
            "rueckwaerts_verweise": s["rueckwaerts_verweise"], "rueckwaerts_gesetze": s["rueckwaerts_gesetze"],
        })).collect::<Vec<_>>()),
        "behoben": zeilen("behobene_bestandsfehler"),
        "neu_gesetze": gesetze.len(),
        "neu": neu,
        "unentscheidbar": c["unentscheidbar"],
        "annahmen": c["annahmen"],
        "rueckwaertsindex": c["rueckwaertsindex"],
        "dauer_ms": c["dauer_ms"]["gesamt"],
        "zertifikat": modul,
        "zertifikat_vorhanden": lean.zertifikate.contains_key(modul),
    })
}

fn hdr_json(h: &Value) -> Value {
    let eintraege: Vec<Value> = h["eintraege"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|e| {
            let zitat = e["zitat"].as_str().unwrap_or_default();
            json!({
                "nr": e["nr"], "slug": e["gii_slug"], "einheit": e["einheit"], "ort": e["ort"],
                "kategorie": e["kategorie"], "unterkategorie": e["unterkategorie"],
                "urteil": e["urteil"], "begruendung": e["begruendung"],
                "zitat": zitat_fenster(zitat, ""),
            })
        })
        .collect();
    json!({
        "goldlabels": h["goldlabels"],
        "korpus_dokumente": h["korpus_dokumente"],
        "kategorien": h["kategorien"],
        "unterkategorien": h["unterkategorien"],
        "abdeckung": h["abdeckung"],
        "strukturpruefung": h["strukturpruefung"],
        "zeitlogik": {
            "geprueft": h["zeitlogik"]["geprueft"], "konsistent": h["zeitlogik"]["konsistent"],
            "hinweis": h["zeitlogik"]["hinweis"],
        },
        "br_drs_692_26": {
            "artikel": h["br_drs_692_26"]["artikel"], "befehle": h["br_drs_692_26"]["befehle"],
            "auslassungen": h["br_drs_692_26"]["auslassungen"],
            "nicht_unterstuetzt": h["br_drs_692_26"]["nicht_unterstuetzt"],
            "patch_batch_identisch": h["br_drs_692_26"]["patch_batch_identisch"],
            "inkrafttretensvorschrift_identisch": h["br_drs_692_26"]["inkrafttretensvorschrift_identisch"],
            "prosa_sha256": h["br_drs_692_26"]["prosa_sha256"],
        },
        "eintraege": eintraege,
        "dauer_ms": h["dauer_ms"]["gesamt"],
    })
}

/// Everything the page shows, in one JSON document (also written as `data.json`).
pub fn daten(q: &Quellen, domain: &str) -> Result<Value> {
    let s = &q.sanktionen;
    let nach_id: BTreeMap<&str, &BefundJson> =
        s.befunde.iter().map(|b| (b.id.as_str(), b)).collect();
    let mut module: BTreeSet<String> = BTreeSet::new();
    let mut auditiert: BTreeSet<&str> = BTreeSet::new();
    let mut faelle = Vec::new();

    for e in &q.audit.eintraege {
        auditiert.extend(e.befund_ids.iter().map(String::as_str));
        let (ok, text) = abgleich(e, &nach_id, &q.ci);
        let gemeldet: Vec<Value> = e
            .befund_ids
            .iter()
            .filter_map(|id| nach_id.get(id.as_str()).map(|b| befund_json(b)))
            .collect();
        let entfallen: Vec<&String> = e
            .befund_ids
            .iter()
            .filter(|id| !nach_id.contains_key(id.as_str()))
            .collect();
        let mut zert: Vec<String> = e
            .lean_zertifikate
            .iter()
            .filter_map(|p| {
                Path::new(p)
                    .file_stem()
                    .map(|x| x.to_string_lossy().into_owned())
            })
            .collect();
        for b in e
            .befund_ids
            .iter()
            .filter_map(|id| nach_id.get(id.as_str()))
        {
            if let Some(z) = &b.zertifikat {
                let m = modul_kurz(z).to_string();
                if !zert.contains(&m) {
                    zert.push(m);
                }
            }
        }
        zert.retain(|m| q.lean.zertifikate.contains_key(m));
        module.extend(zert.iter().cloned());
        let ci_zeilen: Vec<Value> = if e.erwartung == Erwartung::Anker {
            q.ci["behobene_bestandsfehler"]
                .as_array()
                .into_iter()
                .flatten()
                .map(ci_zeile)
                .collect()
        } else {
            Vec::new()
        };
        faelle.push(json!({
            "id": e.id,
            "runde": e.runde,
            "runde_text": runde_text(&q.audit, &e.runde),
            "urteil": urteil_name(e.urteil),
            "erwartung": erwartung_name(e.erwartung),
            "fall": e.fall,
            "gesetz": e.gesetz,
            "begruendung": e.begruendung,
            "belege": e.belege,
            "abgleich": { "ok": ok, "text": text },
            "befunde": gemeldet,
            "entfallen": entfallen,
            "ci": ci_zeilen,
            "zertifikate": zert,
        }));
    }
    for b in s
        .befunde
        .iter()
        .filter(|b| !auditiert.contains(b.id.as_str()))
    {
        let zert: Vec<String> = b
            .zertifikat
            .as_deref()
            .map(modul_kurz)
            .filter(|m| q.lean.zertifikate.contains_key(*m))
            .map(str::to_string)
            .into_iter()
            .collect();
        module.extend(zert.iter().cloned());
        let q0 = &b.verweis.quelle;
        faelle.push(json!({
            "id": b.id,
            "runde": "",
            "runde_text": "",
            "urteil": "ungeprueft",
            "erwartung": "",
            "fall": b.titel,
            "gesetz": q0.jurabk,
            "begruendung": "",
            "belege": [{ "titel": format!("{} {} (gesetze-im-internet.de)", q0.jurabk, q0.einheit),
                         "url": gii_url(&q0.gii_slug, &q0.einheit), "art": "gii" }],
            "abgleich": Value::Null,
            "befunde": [befund_json(b)],
            "entfallen": [],
            "ci": [],
            "zertifikate": zert,
        }));
    }

    for c in [&q.ci, &q.ci2, &q.anker] {
        if let Some(m) = c["zertifikat"].as_str().map(modul_kurz)
            && q.lean.zertifikate.contains_key(m)
        {
            module.insert(m.to_string());
        }
    }
    let mut zertifikate = serde_json::Map::new();
    for m in &module {
        zertifikate.insert(m.clone(), zertifikat_json(m, &q.lean.zertifikate[m])?);
    }

    let mut konfidenz: BTreeMap<&str, usize> = BTreeMap::new();
    let mut kategorie: BTreeMap<&str, usize> = BTreeMap::new();
    for b in &s.befunde {
        *konfidenz.entry(b.konfidenz.as_str()).or_default() += 1;
        *kategorie.entry(b.kategorie.as_str()).or_default() += 1;
    }
    let a = &q.audit;
    let audit_zahl = |u: Urteil| json!({ "faelle": a.anzahl(u), "befunde": a.befunde(u) });
    Ok(json!({
        "domain": domain,
        "werkzeug": "leanrecht",
        "stand": a.stand,
        "kennzahlen": {
            "dokumente": s.korpus["dokumente"],
            "vollstaendig": s.korpus["vollstaendig"],
            "einheiten": s.korpus["einheiten"],
            "bytes": s.korpus["bytes"],
            "verweise": s.statistik["verweise_gesamt"],
            "verweise_aufgeloest": s.statistik["verweise_aufgeloest"],
            "verweise_extern_bund": s.statistik["verweise_extern_bund"],
            "katalog_glieder": s.statistik["katalog_glieder"],
            "glieder_status": s.statistik["glieder_status"],
            "scan_ms": s.dauer_ms["gesamt"],
            "laden_ms": s.dauer_ms["laden_parsen"],
            "pruefung_ms": s.dauer_ms["pruefung_parallel"],
            "befunde": s.befunde.len(),
            "befunde_konfidenz": konfidenz,
            "befunde_kategorie": kategorie,
        },
        "lean": {
            "theoreme": q.lean.theoreme,
            "kernel_theoreme": q.lean.kernel_theoreme,
            "zertifikat_dateien": q.lean.zertifikat_dateien,
            "verbotene": q.lean.verbotene,
            "eigene_axiome": q.lean.eigene_axiome,
            "repeal_satz": q.lean.repeal_satz,
        },
        "audit": {
            "stand": a.stand,
            "hinweis": a.hinweis,
            "runden": a.runden,
            "echter_fehler": audit_zahl(Urteil::EchterFehler),
            "gegenbeleg": audit_zahl(Urteil::Gegenbeleg),
            "fehlalarm": audit_zahl(Urteil::Fehlalarm),
            "ungeprueft": s.befunde.iter().filter(|b| !auditiert.contains(b.id.as_str())).count(),
        },
        "faelle": faelle,
        "zertifikate": zertifikate,
        "ci": [ci_szenario(&q.ci, &q.lean, false), ci_szenario(&q.ci2, &q.lean, true)],
        "hdr": hdr_json(&q.hdr),
    }))
}

fn html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn zahl(v: &Value) -> u64 {
    v.as_u64().unwrap_or(0)
}

/// Writes the site and returns every written file with its size in bytes.
pub fn bauen(q: &Quellen, out: &Path, domain: &str) -> Result<Vec<(PathBuf, usize)>> {
    let d = daten(q, domain)?;
    let k = &d["kennzahlen"];
    let ci2 = &d["ci"][1];
    let hdr = &d["hdr"];
    let sp = &hdr["strukturpruefung"];
    let scan_s = zahl(&k["scan_ms"]) as f64 / 1000.0;
    let ersetzungen: Vec<(&str, String)> = vec![
        ("DOMAIN", html(domain)),
        ("STAND", html(d["stand"].as_str().unwrap_or_default())),
        ("DOKUMENTE", tausender(zahl(&k["dokumente"]))),
        ("VERWEISE", tausender(zahl(&k["verweise"]))),
        ("SCAN_S", dezimal(scan_s, 2)),
        ("THEOREME", tausender(q.lean.theoreme as u64)),
        ("ZERT_DATEIEN", q.lean.zertifikat_dateien.to_string()),
        ("SORRY", q.lean.verbotene.to_string()),
        ("AXIOME", q.lean.eigene_axiome.to_string()),
        ("BEFUNDE", s_len(&q.sanktionen.befunde)),
        ("ECHT", d["audit"]["echter_fehler"]["faelle"].to_string()),
        ("GEGENBELEG", d["audit"]["gegenbeleg"]["faelle"].to_string()),
        ("FEHLALARM", d["audit"]["fehlalarm"]["faelle"].to_string()),
        (
            "CI2_NEU",
            zahl(&ci2["zusammenfassung"]["neu_eingefuehrte_fehler"]).to_string(),
        ),
        ("CI2_GESETZE", zahl(&ci2["neu_gesetze"]).to_string()),
        ("HDR_GOLD", zahl(&hdr["goldlabels"]).to_string()),
        (
            "HDR_PRECISION",
            dezimal(sp["precision"].as_f64().unwrap_or(0.0), 2),
        ),
        (
            "HDR_RECALL",
            dezimal(sp["recall"].as_f64().unwrap_or(0.0), 2),
        ),
        (
            "HDR_ABDECKUNG",
            dezimal(
                hdr["abdeckung"]["anteil"].as_f64().unwrap_or(0.0) * 100.0,
                1,
            ),
        ),
        (
            "HDR_ZEIT",
            format!(
                "{}/{}",
                zahl(&hdr["zeitlogik"]["konsistent"]),
                zahl(&hdr["zeitlogik"]["geprueft"])
            ),
        ),
        ("REPEAL_SATZ", html(&q.lean.repeal_satz)),
        // `<` never appears raw inside the script element, so `</script>` cannot end it early.
        ("DATEN", serde_json::to_string(&d)?.replace('<', "\\u003c")),
    ];
    let werte: BTreeMap<&str, String> = ersetzungen.into_iter().collect();
    let seite = platzhalter_fuellen(VORLAGE, &werte)?;

    std::fs::create_dir_all(out).with_context(|| format!("{}", out.display()))?;
    let mut dateien = Vec::new();
    let mut schreiben = |pfad: PathBuf, inhalt: &[u8]| -> Result<()> {
        std::fs::write(&pfad, inhalt).with_context(|| format!("{}", pfad.display()))?;
        dateien.push((pfad, inhalt.len()));
        Ok(())
    };
    schreiben(out.join("index.html"), seite.as_bytes())?;
    schreiben(
        out.join("data.json"),
        serde_json::to_string_pretty(&d)?.as_bytes(),
    )?;
    schreiben(out.join("CNAME"), format!("{domain}\n").as_bytes())?;
    // `zertifikate/` is generated output of this command only; stale certificates are removed.
    let zdir = out.join("zertifikate");
    if zdir.exists() {
        std::fs::remove_dir_all(&zdir).with_context(|| format!("{}", zdir.display()))?;
    }
    std::fs::create_dir_all(&zdir)?;
    for m in d["zertifikate"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(m, _)| m)
    {
        let inhalt = std::fs::read(&q.lean.zertifikate[m])?;
        schreiben(zdir.join(format!("{m}.lean")), &inhalt)?;
    }
    Ok(dateien)
}

static PLATZHALTER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{\{([A-Z0-9_]+)\}\}").unwrap());

/// Fills every `{{NAME}}` in one pass, so inserted values are never scanned again. A placeholder
/// without a value is an error, as is a value no placeholder uses.
fn platzhalter_fuellen(vorlage: &str, werte: &BTreeMap<&str, String>) -> Result<String> {
    let mut fehlend = BTreeSet::new();
    let mut benutzt = BTreeSet::new();
    let seite = PLATZHALTER.replace_all(vorlage, |c: &regex::Captures| match werte.get(&c[1]) {
        Some(w) => {
            benutzt.insert(c[1].to_string());
            w.clone()
        }
        None => {
            fehlend.insert(c[1].to_string());
            String::new()
        }
    });
    if !fehlend.is_empty() {
        bail!("Vorlage: Platzhalter ohne Wert: {fehlend:?}");
    }
    let unbenutzt: Vec<&&str> = werte.keys().filter(|k| !benutzt.contains(**k)).collect();
    if !unbenutzt.is_empty() {
        bail!("Vorlage: Werte ohne Platzhalter: {unbenutzt:?}");
    }
    Ok(seite.into_owned())
}

fn s_len<T>(v: &[T]) -> String {
    v.len().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_are_filled_once_and_checked() {
        let w: BTreeMap<&str, String> = [("A", "{{B}}".to_string()), ("B", "x".to_string())]
            .into_iter()
            .collect();
        assert_eq!(platzhalter_fuellen("{{A}}-{{B}}", &w).unwrap(), "{{B}}-x");
        assert!(platzhalter_fuellen("{{A}}-{{C}}", &w).is_err());
        assert!(platzhalter_fuellen("{{A}}", &w).is_err());
    }

    #[test]
    fn german_number_formats() {
        assert_eq!(tausender(6153), "6.153");
        assert_eq!(tausender(375742), "375.742");
        assert_eq!(tausender(999), "999");
        assert_eq!(tausender(1_000_000), "1.000.000");
        assert_eq!(dezimal(0.95, 2), "0,95");
        assert_eq!(dezimal(97.87, 1), "97,9");
    }

    #[test]
    fn gii_links_follow_the_site_layout() {
        assert_eq!(
            gii_url("b_rsg_2007", "§ 26e"),
            "https://www.gesetze-im-internet.de/b_rsg_2007/__26e.html"
        );
        assert_eq!(
            gii_url("einigvtr", "Art. 8"),
            "https://www.gesetze-im-internet.de/einigvtr/art_8.html"
        );
        assert_eq!(
            gii_url("weinv_1995", "Anlage 8"),
            "https://www.gesetze-im-internet.de/weinv_1995/index.html"
        );
    }

    #[test]
    fn quote_window_keeps_the_citation() {
        let lang = format!(
            "{} entgegen § 12 Abs. 2 Satz 2 handelt {}",
            "a".repeat(900),
            "b".repeat(900)
        );
        let f = zitat_fenster(&lang, "§ 12 Abs. 2 Satz 2");
        assert!(f.contains("§ 12 Abs. 2 Satz 2"));
        assert!(f.starts_with("… ") && f.ends_with(" …"));
        assert!(f.chars().count() <= ZITAT_FENSTER + 4);
        assert_eq!(zitat_fenster("kurz", "x"), "kurz");
    }

    #[test]
    fn theorem_statement_is_cut_at_the_proof() {
        let t = "theorem a_b (x : Nat)\n    (h : x = 1) :\n    x = 1 := by\n  exact h\n";
        assert_eq!(
            satz_aus(t, "a_b").unwrap(),
            "theorem a_b (x : Nat)\n    (h : x = 1) :\n    x = 1 :="
        );
        assert!(satz_aus(t, "c").is_none());
    }

    #[test]
    fn certificate_excerpt_folds_lists_and_keeps_theorems() {
        let mut t = String::from(
            "import LeanRecht.Kernel\n\nnamespace N\n\ndef zielIndex : DokumentIndex :=\n  { einheiten := [\n",
        );
        for i in 0..50 {
            t.push_str(&format!("      {{ enbez := \"§ {i}\" }},\n"));
        }
        t.push_str("      { enbez := \"§ 50\", status := .weggefallen }] }\n\n");
        for i in 0..8 {
            t.push_str(&format!(
                "def v{i} : Verweis :=\n  {{ zitat := \"{i}\" }}\n\n"
            ));
        }
        t.push_str("theorem befund : pruefe v0 = .zielAufgehoben := by decide\n\nend N\n");
        let a = zertifikat_auszug(&t, "zertifikate/N.lean");
        assert!(a.contains("Einträge ausgelassen"));
        assert!(a.contains("status := .weggefallen"));
        assert!(a.contains("5 weitere Definitionen `v…` ausgelassen"));
        assert!(a.contains("theorem befund"));
        assert!(a.ends_with("-- Vollständige Datei: zertifikate/N.lean\n"));
        assert!(a.lines().count() < t.lines().count());
    }

    /// The committed `results/`, `lean/` and `fixtures/` agree: every audited case matches
    /// today's scanner output, every cited certificate exists, and the page builds.
    #[test]
    fn committed_results_build_a_consistent_site() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let q = Quellen::laden(
            &root.join("results"),
            &root.join("lean"),
            &root.join("fixtures"),
        )
        .unwrap();
        assert_eq!((q.lean.verbotene, q.lean.eigene_axiome), (0, 0));
        let d = daten(&q, "leanrecht.de").unwrap();
        for f in d["faelle"].as_array().unwrap() {
            if let Some(a) = f["abgleich"].as_object() {
                assert_eq!(a["ok"], true, "{}: {}", f["id"], a["text"]);
            }
            if matches!(f["urteil"].as_str(), Some("echter_fehler" | "gegenbeleg")) {
                assert!(
                    !f["zertifikate"].as_array().unwrap().is_empty(),
                    "{}",
                    f["id"]
                );
            }
            for z in f["zertifikate"].as_array().unwrap() {
                assert!(d["zertifikate"].get(z.as_str().unwrap()).is_some(), "{z}");
            }
        }
        let ci2 = &d["ci"][1];
        let neu = ci2["neu"].as_array().unwrap().len() as u64;
        assert_eq!(ci2["zusammenfassung"]["neu_eingefuehrte_fehler"], neu);
        assert!((1..=neu).contains(&ci2["neu_gesetze"].as_u64().unwrap()));

        let out = std::env::temp_dir().join(format!("leanrecht-site-test-{}", std::process::id()));
        let dateien = bauen(&q, &out, "leanrecht.de").unwrap();
        let seite = std::fs::read_to_string(out.join("index.html")).unwrap();
        let cname = std::fs::read_to_string(out.join("CNAME")).unwrap();
        let zert = dateien
            .iter()
            .filter(|(p, _)| p.starts_with(out.join("zertifikate")))
            .count();
        std::fs::remove_dir_all(&out).unwrap();
        assert_eq!(cname, "leanrecht.de\n");
        let ab = seite.find("id=\"daten\">").unwrap() + "id=\"daten\">".len();
        assert!(!PLATZHALTER.is_match(&seite[..ab]));
        assert!(!seite.contains("src=\"http") && !seite.contains("href=\"http://"));
        // The embedded JSON runs to the first `</script>` and is the complete data document.
        let eingebettet = &seite[ab..ab + seite[ab..].find("</script>").unwrap()];
        assert_eq!(serde_json::from_str::<Value>(eingebettet).unwrap(), d);
        assert_eq!(zert, d["zertifikate"].as_object().unwrap().len());
    }
}
