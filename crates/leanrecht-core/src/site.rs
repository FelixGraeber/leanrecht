//! Static site for leanrecht.de, generated from the result files.
//!
//! `bauen` writes one self-contained `index.html` (styles, script and data inline, no CDN), the
//! same data as `data.json`, `CNAME`, every Lean certificate the page cites under
//! `zertifikate/` and every Normfehler-Meldung under `meldungen/`. Every number on the page is
//! read from `results/`, `fixtures/`, `meldungen/` and `lean/` at build time; nothing is typed
//! into the template. The Fristenrechner in the page is a JavaScript port of the Lean model;
//! the page checks it against all Lean-proved cases on load, and a test runs it under Node.

use crate::audit::{AuditEintrag, AuditRegistry, Erwartung, Urteil, erwartung_erfuellt};
use crate::graph::Zusammenfassung;
use crate::model::{Gegenbeleg, Pfad};
use anyhow::{Context, Result, bail};
use leanrecht_fristen::faelle::{FAELLE, Fall, Pruefung};
use leanrecht_fristen::feiertage::{Bundesland, Ort, feiertag_am};
use leanrecht_fristen::frist::{Anfrage, Dauer, FristArt, rohes_fristende};
use leanrecht_fristen::kalender::{Datum, zu_tagen};
use regex::Regex;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const VORLAGE: &str = include_str!("site_vorlage.html");

/// The stylesheet of the main page (between `<style>` and `</style>`), so sub-pages such as
/// `muenchen/` share the same design tokens, light/dark scheme and components.
pub fn stil() -> &'static str {
    let start = VORLAGE.find("<style>").expect("<style> in der Vorlage") + "<style>".len();
    let ende = VORLAGE[start..]
        .find("</style>")
        .expect("</style> in der Vorlage");
    &VORLAGE[start..start + ende]
}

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
    /// `theorem` declarations in every file under `LeanRecht/` (the source theorems whose axioms
    /// `audit.sh` asks the kernel for).
    pub theoreme: usize,
    pub kernel_theoreme: usize,
    /// Source theorems per area: Kernel, Zertifikate, Transfer, Fristen, Muenchen.
    pub bereiche: BTreeMap<String, usize>,
    /// `.lean` files under `LeanRecht/`.
    pub dateien: usize,
    pub zertifikat_dateien: usize,
    /// Occurrences of `sorry`, `admit`, `native_decide` (same pattern as `audit.sh`).
    pub verbotene: usize,
    /// `axiom` / `opaque` declarations.
    pub eigene_axiome: usize,
    /// Statement of `repeal_trifft_jeden_zitierenden` as written in the kernel.
    pub repeal_satz: String,
    /// Statement of `bundesland_divergenz_beweis` (Fristen/Bgb187.lean).
    pub divergenz_satz: String,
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
    pub meldungen: Value,
    pub meldungen_dir: PathBuf,
    pub dip: Value,
    pub dip_bestaetigt: Value,
    pub transfer: Value,
    pub fristen: Value,
    pub graph: Zusammenfassung,
}

fn json_lesen<T: DeserializeOwned>(pfad: &Path) -> Result<T> {
    let text = std::fs::read_to_string(pfad).with_context(|| format!("{}", pfad.display()))?;
    serde_json::from_str(&text).with_context(|| format!("{} parsen", pfad.display()))
}

static VERBOTEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(sorry|admit|native_decide)\b").unwrap());
static AXIOM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^\s*(axiom|opaque)\b").unwrap());
static THEOREM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*(?:private |protected )?theorem (\S+)").unwrap());

impl LeanStand {
    pub fn laden(lean_dir: &Path) -> Result<Self> {
        let wurzel = lean_dir.join("LeanRecht");
        let kernel_pfad = wurzel.join("Kernel.lean");
        let kernel = std::fs::read_to_string(&kernel_pfad)
            .with_context(|| format!("{}", kernel_pfad.display()))?;
        let fristen_pfad = wurzel.join("Fristen").join("Bgb187.lean");
        let fristen = std::fs::read_to_string(&fristen_pfad)
            .with_context(|| format!("{}", fristen_pfad.display()))?;
        let mut s = LeanStand {
            kernel_theoreme: THEOREM.find_iter(&kernel).count(),
            repeal_satz: satz_aus(&kernel, "repeal_trifft_jeden_zitierenden")
                .context("Kernel.lean: repeal_trifft_jeden_zitierenden fehlt")?,
            divergenz_satz: satz_aus(&fristen, "bundesland_divergenz_beweis")
                .context("Bgb187.lean: bundesland_divergenz_beweis fehlt")?,
            ..Default::default()
        };
        // Same scope as `audit.sh`: every file under `LeanRecht/`, recursively.
        let dateien = lean_dateien_rekursiv(&wurzel)?;
        s.dateien = dateien.len();
        for d in &dateien {
            let text = std::fs::read_to_string(d).with_context(|| format!("{}", d.display()))?;
            s.verbotene += VERBOTEN.find_iter(&text).count();
            s.eigene_axiome += AXIOM.find_iter(&text).count();
            let n = THEOREM.find_iter(&text).count();
            s.theoreme += n;
            let rel = d.strip_prefix(&wurzel).unwrap_or(d).to_string_lossy();
            let bereich = if rel.starts_with("Certs") {
                "Zertifikate"
            } else if rel.starts_with("Muenchen") {
                "Muenchen"
            } else if rel.starts_with("Transfer") {
                "Transfer"
            } else if rel.starts_with("Fristen") {
                "Fristen"
            } else {
                "Kernel"
            };
            *s.bereiche.entry(bereich.to_string()).or_default() += n;
            if rel.starts_with("Certs") {
                let modul = d.file_stem().unwrap().to_string_lossy().into_owned();
                s.zertifikate.insert(modul, d.clone());
            }
        }
        s.zertifikat_dateien = s.zertifikate.len();
        Ok(s)
    }
}

fn lean_dateien_rekursiv(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut v = Vec::new();
    for e in std::fs::read_dir(dir).with_context(|| format!("{}", dir.display()))? {
        let p = e?.path();
        if p.is_dir() {
            v.extend(lean_dateien_rekursiv(&p)?);
        } else if p.extension().is_some_and(|x| x == "lean") {
            v.push(p);
        }
    }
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
    pub fn laden(
        results_dir: &Path,
        lean_dir: &Path,
        fixtures_dir: &Path,
        meldungen_dir: &Path,
    ) -> Result<Self> {
        Ok(Quellen {
            sanktionen: json_lesen(&results_dir.join("sanctions_report.json"))?,
            hdr: json_lesen(&results_dir.join("hdr_bench.json"))?,
            ci: json_lesen(&results_dir.join("ci_report.json"))?,
            ci2: json_lesen(&results_dir.join("ci_report_szenario2.json"))?,
            anker: json_lesen(&results_dir.join("anchor_report.json"))?,
            audit: AuditRegistry::laden(&fixtures_dir.join("audit_verifiziert.json"))?,
            lean: LeanStand::laden(lean_dir)?,
            meldungen: json_lesen(&results_dir.join("meldungen_index.json"))?,
            meldungen_dir: meldungen_dir.to_path_buf(),
            dip: json_lesen(&results_dir.join("dip_ci_live.json"))?,
            dip_bestaetigt: json_lesen(&fixtures_dir.join("dip_bestaetigt.json"))?,
            transfer: json_lesen(&results_dir.join("transfer_2026.json"))?,
            fristen: json_lesen(&results_dir.join("fristen_verify.json"))?,
            graph: Zusammenfassung::laden(&results_dir.join("blast_graph_summary.json"))?,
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
        Erwartung::KeinBefund => {
            format!("Scanner findet noch {gemeldet} von {n} früheren Treffern")
        }
        Erwartung::Datenfehler => {
            "Scanner: Konfidenz „niedrig“, kuratierter GII-Datenfehler".to_string()
        }
        Erwartung::BefundMitGegenbeleg => {
            format!("Scanner findet {gemeldet} von {n} samt Gegenbeleg")
        }
        _ => format!("Scanner findet {gemeldet} von {n}"),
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

// ---------------------------------------------------------------------------------------------
// Fix-Tracker (Normfehler-Meldungen)
// ---------------------------------------------------------------------------------------------

fn meldung_json(m: &Value) -> Value {
    let g = &m["gegenprobe"];
    json!({
        "id": m["id"],
        "datei": format!("meldungen/{}", m["datei"].as_str().unwrap_or_default()),
        "status": m["status"],
        "status_quelle": m["status_quelle"],
        "status_datum": m["status_datum"],
        "ministerium": m["ministerium"],
        "normgeber": m["normgeber"],
        "reparatur": m["reparatur"],
        "reparatur_quelle": m["reparatur_quelle"],
        "erlaeuterung": m["erlaeuterung"],
        "pruefhinweis": m["pruefhinweis"],
        "gegenprobe": {
            "ergebnis": g["ergebnis"], "befehle": g["befehle"],
            "behoben": g["behobene_bestandsfehler"], "neu": g["neu_eingefuehrte_fehler"],
            "entwurf_sha256": g["entwurf_sha256"],
        },
    })
}

fn fixtracker_json(m: &Value) -> Value {
    let mut ministerien: BTreeMap<String, Value> = BTreeMap::new();
    for e in m["eintraege"].as_array().into_iter().flatten() {
        let kurz = e["ministerium"]["kurz"].as_str().unwrap_or("?").to_string();
        let eintrag = ministerien.entry(kurz).or_insert_with(|| {
            json!({ "name": e["ministerium"]["name"], "Offen": 0, "ImEntwurf": 0, "Gemeldet": 0, "Behoben": 0 })
        });
        if let Some(st) = e["status"].as_str() {
            eintrag[st] = json!(eintrag[st].as_u64().unwrap_or(0) + 1);
        }
    }
    json!({
        "stand": m["stand"],
        "hinweis": m["hinweis"],
        "meldungen": m["meldungen"],
        "befunde": m["befunde"],
        "nach_status": m["nach_status"],
        "gegenprobe": m["gegenprobe"],
        "ministerien": ministerien,
    })
}

// ---------------------------------------------------------------------------------------------
// 21. Bundestag (DIP live)
// ---------------------------------------------------------------------------------------------

fn dip_json(d: &Value, bestaetigt: &Value) -> Result<Value> {
    let alle: &[Value] = d["entwuerfe"].as_array().map_or(&[], Vec::as_slice);
    let entwuerfe: Vec<Value> = alle
        .iter()
        .map(|e| {
            json!({
                "dokumentnummer": e["dokumentnummer"], "datum": e["datum"], "titel": e["titel"],
                "urheber": e["urheber"], "pdf": e["fundstelle_url"], "status": e["status"],
                "zielgesetze": e["zielgesetze"].as_array().map_or(0, Vec::len),
                "artikel": e["erkannte_artikel"], "befehle": e["erkannte_befehle"],
                "nicht_unterstuetzt": e["nicht_unterstuetzte_befehle"],
                "behoben": e["behobene_bestandsfehler"], "neu": e["neu_eingefuehrte_fehler"],
                "unentscheidbar": e["unentscheidbar"],
            })
        })
        .collect();
    let mut funde = Vec::new();
    for f in bestaetigt["funde"].as_array().into_iter().flatten() {
        let nr = f["dokumentnummer"].as_str().unwrap_or_default();
        let e = alle
            .iter()
            .find(|e| e["dokumentnummer"] == nr)
            .with_context(|| format!("dip_bestaetigt: {nr} fehlt in dip_ci_live.json"))?;
        let gesichert = e["neu_eingefuehrte_fehler"]["gesichert"]
            .as_u64()
            .unwrap_or(0);
        if gesichert == 0 {
            bail!("dip_bestaetigt: {nr} hat im Live-Lauf keinen gesicherten Fund");
        }
        let lauf = e["neu"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|n| n["quelle"] == f["artikel"])
            .cloned()
            .unwrap_or(Value::Null);
        let mut v = f.clone();
        v["dip"] = json!({
            "dip_id": e["dip_id"], "datum": e["datum"], "titel": e["titel"],
            "urheber": e["urheber"], "pdf": e["fundstelle_url"], "text_sha256": e["text_sha256"],
            "status": e["status"], "befehle": e["erkannte_befehle"],
            "lauf": { "richtung": lauf["richtung"], "ziel": lauf["ziel"], "stichtag": lauf["stichtag"] },
        });
        funde.push(v);
    }
    Ok(json!({
        "abruf": {
            "url": d["abruf"]["url"], "treffer_gesamt": d["abruf"]["treffer_gesamt"],
            "dokumente_geladen": d["abruf"]["dokumente_geladen"],
            "abgerufen_unix": d["abruf"]["abgerufen_unix"],
        },
        "hinweis": d["hinweis"],
        "zusammenfassung": d["zusammenfassung"],
        "dauer_ms": d["dauer_ms"],
        "entwuerfe": entwuerfe,
        "bestaetigt": funde,
        "bestaetigt_hinweis": bestaetigt["hinweis"],
    }))
}

// ---------------------------------------------------------------------------------------------
// Transferentzugsraten 2026
// ---------------------------------------------------------------------------------------------

fn cent(v: &Value) -> i64 {
    (v.as_f64().unwrap_or(0.0) * 100.0).round() as i64
}

/// The households' 10-€ grids as integer columns (cents; marginal burden in tenths of a percent).
fn transfer_json(t: &Value) -> Result<Value> {
    let mut haushalte = Vec::new();
    for h in t["haushalte"].as_array().into_iter().flatten() {
        let kurve = h["kurve"]
            .as_array()
            .context("transfer_2026: kurve fehlt")?;
        let spalte = |k: &str| kurve.iter().map(|p| cent(&p[k])).collect::<Vec<_>>();
        for (i, p) in kurve.iter().enumerate() {
            if cent(&p["brutto"]) != i as i64 * 1000 {
                bail!(
                    "transfer_2026: Haushalt {} Punkt {i} liegt nicht auf dem 10-€-Gitter",
                    h["id"]
                );
            }
        }
        let grenz: Vec<Value> = kurve
            .iter()
            .map(|p| {
                p["grenzbelastung_prozent"]
                    .as_f64()
                    .map_or(Value::Null, |g| json!((g * 10.0).round() as i64))
            })
            .collect();
        let regime: String = kurve
            .iter()
            .map(|p| if p["regime"] == "vorrang" { 'v' } else { 'g' })
            .collect();
        haushalte.push(json!({
            "id": h["id"], "name": h["name"], "annahme": h["haushalts_annahme"],
            "kennzahlen": h["kennzahlen"], "lean_gitter": h["lean_gitter_theorem"],
            "lean_pruefsumme": h["lean_pruefsummen_theorem"],
            "steuern": spalte("steuern"), "sv": spalte("sozialabgaben"),
            "gsg": spalte("buergergeld"), "sofort": spalte("davon_sofortzuschlag"),
            "wohngeld": spalte("wohngeld"), "kiz": spalte("kinderzuschlag"),
            "kindergeld": spalte("kindergeld"), "netto": spalte("netto_gesamt"),
            "grenz": grenz, "regime": regime,
        }));
    }
    let fallen: Vec<Value> = t["fallen"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|f| {
            json!({
                "id": f["id"], "haushalt": f["haushalt"],
                "von": f["brutto_von"], "bis": f["brutto_bis"], "erholung": f["brutto_erholung"],
                "netto_von": f["netto_von"], "netto_bis": f["netto_bis"],
                "verlust": f["netto_verlust_eur"], "grenz": f["grenzbelastung_mittel_prozent"],
                "klassifikation": f["klassifikation"], "ursachen": f["ursache_paragrafen"],
                "zerlegung": f["zerlegung_eur"],
                "gegenproben": f["gegenproben"],
                "voraussetzungen": f["voraussetzungen"].as_array().map(|v| v.iter().map(|x| json!({ "norm": x["norm"], "bedingung": x["bedingung"] })).collect::<Vec<_>>()),
                "lean": f["lean_theorem"],
            })
        })
        .collect();
    Ok(json!({
        "beschreibung": t["beschreibung"],
        "lean": t["lean"],
        "haushalte": haushalte,
        "fallen": fallen,
        "belege": t["belege"].as_array().map_or(0, Vec::len),
        "quellen": t["quellen"].as_array().map_or(0, Vec::len),
    }))
}

// ---------------------------------------------------------------------------------------------
// Fristenrechner
// ---------------------------------------------------------------------------------------------

fn ort_json(o: Ort) -> Value {
    json!({
        "land": o.land.kuerzel(), "mariae_himmelfahrt": o.mariae_himmelfahrt,
        "friedensfest": o.friedensfest, "fronleichnam": o.fronleichnam,
    })
}

fn anfrage_json(a: &Anfrage) -> Value {
    let (n, einheit) = match a.dauer {
        Dauer::Tage(n) => (n, "tage"),
        Dauer::Wochen(n) => (n, "wochen"),
        Dauer::Monate(n) => (n, "monate"),
        Dauer::Jahre(n) => (n, "jahre"),
    };
    json!({
        "gebiet": a.gebiet.kuerzel(),
        "art": if a.art == FristArt::Ereignisfrist { "ereignis" } else { "beginn" },
        "anker": a.anker.iso(),
        "n": n, "einheit": einheit,
        "ort": ort_json(a.ort),
        "eol": a.erklaerung_oder_leistung,
        "hinweis": a.hinweis_auf_bestimmten_tag,
        "blz": a.behoerdlicher_leistungszeitraum,
    })
}

fn fall_json(f: &Fall) -> Value {
    let satz = format!(
        "LeanRecht.Fristen.Faelle.{}",
        leanrecht_fristen::lean_gen::satzname(f)
    );
    match f.pruefung {
        Pruefung::Frist { anfrage, roh, ende } => json!({
            "id": f.id, "gruppe": f.gruppe, "titel": f.titel, "normen": f.normen, "lean": satz,
            "typ": "frist", "anfrage": anfrage_json(&anfrage),
            "soll": { "roh": roh.iso(), "ende": ende.iso() },
        }),
        Pruefung::Bekanntgabe {
            ort,
            aufgabe,
            bekanntgabe,
            einspruch_ende,
        } => json!({
            "id": f.id, "gruppe": f.gruppe, "titel": f.titel, "normen": f.normen, "lean": satz,
            "typ": "bekanntgabe", "ort": ort_json(ort), "aufgabe": aufgabe.iso(),
            "soll": { "bekanntgabe": bekanntgabe.iso(), "ende": einspruch_ende.iso() },
        }),
    }
}

static D: &str = r"⟨(\d+), (\d+), (\d+)⟩";
static DIVERGENZ: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(einspruchsfrist|beschwerdefrist) (?:{D}|\(bekanntgabeAO \(\.nurLand \.(\w\w)\) {D}\)) \.(\w\w) = {D}|bekanntgabeAO \(\.nurLand \.(\w\w)\) {D} = {D}"
    ))
    .unwrap()
});

fn datum_aus(c: &regex::Captures, i: usize) -> Datum {
    let z = |k: usize| c[k].parse::<u64>().unwrap_or(0);
    Datum::new(z(i), z(i + 1), z(i + 2))
}

/// The cards of `bundesland_divergenz_beweis`: one per anchor date, each with the proved end
/// per Land and the holiday that makes the Länder differ.
fn divergenz_karten(satz: &str) -> Result<Vec<Value>> {
    let mut karten: Vec<(&str, Datum, Vec<Value>)> = Vec::new();
    for c in DIVERGENZ.captures_iter(satz) {
        let (art, anker, aussage) = if c.get(1).is_none() {
            (
                "bekanntgabe",
                datum_aus(&c, 14),
                json!({ "land": &c[13], "bekanntgabe": datum_aus(&c, 17).iso() }),
            )
        } else {
            let aussage = json!({ "land": &c[9], "ende": datum_aus(&c, 10).iso() });
            if c.get(2).is_none() {
                ("bekanntgabe", datum_aus(&c, 6), aussage)
            } else if &c[1] == "einspruchsfrist" {
                ("einspruch", datum_aus(&c, 2), aussage)
            } else {
                ("beschwerde", datum_aus(&c, 2), aussage)
            }
        };
        match karten.iter_mut().find(|(a, d, _)| *a == art && *d == anker) {
            Some((_, _, v)) => v.push(aussage),
            None => karten.push((art, anker, vec![aussage])),
        }
    }
    if karten.is_empty() {
        bail!("bundesland_divergenz_beweis: keine Aussagen erkannt");
    }
    let mut out = Vec::new();
    for (art, anker, aussagen) in karten {
        // Merge the per-Land statements (Bekanntgabe and Fristende come separately).
        let mut je_land: BTreeMap<String, Value> = BTreeMap::new();
        let mut reihenfolge = Vec::new();
        for a in &aussagen {
            let l = a["land"].as_str().unwrap_or_default().to_string();
            if !je_land.contains_key(&l) {
                reihenfolge.push(l.clone());
            }
            let e = je_land.entry(l).or_insert_with(|| json!({}));
            for (k, v) in a.as_object().unwrap() {
                e[k] = v.clone();
            }
        }
        // The holiday behind the divergence: at the raw end (or the fictitious notification day).
        let (gebiet_text, roh) = match art {
            "einspruch" => (
                "§ 355 Abs. 1, § 108 Abs. 3 AO",
                rohes_fristende(FristArt::Ereignisfrist, anker, Dauer::Monate(1)),
            ),
            "beschwerde" => (
                "§ 569 Abs. 1, § 222 Abs. 2 ZPO",
                rohes_fristende(FristArt::Ereignisfrist, anker, Dauer::Wochen(2)),
            ),
            _ => (
                "§ 122 Abs. 2 Nr. 1, § 108 Abs. 3 AO",
                zu_tagen(anker) + leanrecht_fristen::frist::bekanntgabe_tage_ao(anker),
            ),
        };
        let ursache = reihenfolge.iter().find_map(|l| {
            let land = Bundesland::von_kuerzel(l)?;
            feiertag_am(Ort::nur_land(land), roh).map(|f| {
                json!({ "land": l, "feiertag": f.name(), "datum": leanrecht_fristen::kalender::von_tagen(roh).iso() })
            })
        });
        let titel = ursache
            .as_ref()
            .map(|u| {
                format!(
                    "{} {}",
                    u["feiertag"].as_str().unwrap_or_default(),
                    &u["datum"].as_str().unwrap_or_default()[..4]
                )
            })
            .unwrap_or_else(|| format!("Fristbeginn {}", anker.iso()));
        out.push(json!({
            "art": art, "titel": titel, "normen": gebiet_text, "anker": anker.iso(),
            "ursache": ursache,
            "ergebnisse": reihenfolge.iter().map(|l| { let mut v = je_land[l].clone(); v["land"] = json!(l); v }).collect::<Vec<_>>(),
            "lean": "LeanRecht.Fristen.bundesland_divergenz_beweis",
        }));
    }
    Ok(out)
}

fn fristen_json(f: &Value, lean: &LeanStand) -> Result<Value> {
    let bd = &f["bundesland_divergenz"];
    Ok(json!({
        "ok": f["ok"],
        "faelle": FAELLE.iter().map(fall_json).collect::<Vec<_>>(),
        "karten": divergenz_karten(&lean.divergenz_satz)?,
        "satz": lean.divergenz_satz,
        "szenarien": bd["szenarien"],
        "feiertage_2026": bd["feiertage_2026"],
        "laender": Bundesland::ALLE.iter().map(|b| json!({ "kuerzel": b.kuerzel(), "name": b.name() })).collect::<Vec<_>>(),
        "pruefsummen": f["differential"]["pruefsummen"].as_array().map(|v| v.iter().map(|p| json!({ "name": p["name"], "wert": p["rust"], "gleich": p["gleich"] })).collect::<Vec<_>>()),
        "quellen": f["quellen"].as_array().map(|v| v.iter().map(|q| json!({ "gesetz": q["gesetz"], "sha256": q["sha256"], "anker_ok": q["anker_ok"] })).collect::<Vec<_>>()),
        "toolchain": f["lean"]["toolchain"],
        "saetze": lean.bereiche.get("Fristen").copied().unwrap_or(0),
        "postmodg_stichtag": leanrecht_fristen::frist::POSTMODG_STICHTAG.iso(),
    }))
}

// ---------------------------------------------------------------------------------------------
// Verweis- und EU-Graph, MCP
// ---------------------------------------------------------------------------------------------

fn graph_json(z: &Zusammenfassung) -> Value {
    let anzahl = |v: &[crate::graph::GesetzAnzahl], n: usize| {
        v.iter()
            .take(n)
            .map(|g| json!([g.jurabk, g.slug, g.anzahl]))
            .collect::<Vec<_>>()
    };
    let b = &z.beispiel_owig_36;
    json!({
        "statistik": z.statistik,
        "normen": z.meistzitiert.iter().map(|n| json!({
            "slug": n.rang.slug, "jurabk": n.rang.jurabk, "einheit": n.rang.einheit,
            "normen": n.rang.normen, "gesetze": n.rang.gesetze, "fundstellen": n.rang.fundstellen,
            "url": n.rang.url, "funktion": n.nach_funktion, "zitierende": anzahl(&n.zitierende, 5),
            "grad2_normen": n.zweiter_grad_normen, "grad2_gesetze": n.zweiter_grad_gesetze,
        })).collect::<Vec<_>>(),
        "gesetze": z.gesetze_meistzitiert.iter().take(30).map(|g| json!({
            "slug": g.slug, "jurabk": g.jurabk, "titel": g.titel, "ein_gesetze": g.ein_gesetze, "ein": g.ein,
        })).collect::<Vec<_>>(),
        "eu": z.eu_meistzitiert.iter().map(|e| json!({
            "celex": e.celex, "typ": e.typ, "bezeichnung": e.bezeichnung, "url": e.url,
            "gesetze": e.gesetze, "fundstellen": e.fundstellen,
            "umsetzung": e.umsetzungsgesetze_anzahl,
            "zitierende": anzahl(&e.zitierende_gesetze, 6),
            "ersetzt_durch": e.ersetzt_durch,
            "ueber_entsprechung": e.ueber_entsprechung_gesetze,
            "ueber_entsprechung_top": anzahl(&e.ueber_entsprechung, 6),
        })).collect::<Vec<_>>(),
        "entsprechungen": z.entsprechungen,
        "celex_unklar": z.celex_unklar,
        "beispiel": {
            "slug": b.slug, "jurabk": b.jurabk, "einheit": b.einheit, "url": b.url,
            "erster_grad": b.erster_grad, "zweiter_grad": b.zweiter_grad,
            "nach_funktion": b.nach_funktion,
            "zitierende": b.zitierende.iter().take(12).map(|g| json!({
                "jurabk": g.jurabk, "slug": g.slug, "normen": g.normen,
                "stellen": g.stellen.iter().take(3).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "zweiter_grad_gesetze": anzahl(&b.zweiter_grad_gesetze, 10),
            "eu": b.eu.iter().map(|e| json!({ "celex": e.celex, "bezeichnung": e.bezeichnung, "beziehung": e.beziehung })).collect::<Vec<_>>(),
        },
    })
}

fn mcp_json() -> Value {
    json!(
        crate::mcp::werkzeuge()
            .iter()
            .map(|w| json!({ "name": w["name"], "titel": w["title"], "beschreibung": w["description"] }))
            .collect::<Vec<_>>()
    )
}

/// Everything the page shows, in one JSON document (also written as `data.json`).
pub fn daten(q: &Quellen, domain: &str) -> Result<Value> {
    let s = &q.sanktionen;
    let nach_id: BTreeMap<&str, &BefundJson> =
        s.befunde.iter().map(|b| (b.id.as_str(), b)).collect();
    let mut module: BTreeSet<String> = BTreeSet::new();
    let mut auditiert: BTreeSet<&str> = BTreeSet::new();
    let mut faelle = Vec::new();
    let meldungen: BTreeMap<&str, &Value> = q.meldungen["eintraege"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| Some((m["id"].as_str()?, m)))
        .collect();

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
            "meldung": meldungen.get(e.id.as_str()).map_or(Value::Null, |m| meldung_json(m)),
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
            "meldung": Value::Null,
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
            "live_funde": q.dip_bestaetigt["funde"].as_array().map_or(0, Vec::len),
        },
        "lean": {
            "theoreme": q.lean.theoreme,
            "kernel_theoreme": q.lean.kernel_theoreme,
            "bereiche": q.lean.bereiche,
            "dateien": q.lean.dateien,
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
        "fixtracker": fixtracker_json(&q.meldungen),
        "ci": [ci_szenario(&q.ci, &q.lean, false), ci_szenario(&q.ci2, &q.lean, true)],
        "dip": dip_json(&q.dip, &q.dip_bestaetigt)?,
        "transfer": transfer_json(&q.transfer)?,
        "fristen": fristen_json(&q.fristen, &q.lean)?,
        "graph": graph_json(&q.graph),
        "mcp": mcp_json(),
        "hdr": hdr_json(&q.hdr),
    }))
}

/// HTML escaping for text and attribute values.
pub fn html(s: &str) -> String {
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
    let bereich = |b: &str| tausender(q.lean.bereiche.get(b).copied().unwrap_or(0) as u64);
    let live = &d["dip"]["bestaetigt"][0];
    let gs = &d["graph"]["statistik"];
    let ersetzungen: Vec<(&str, String)> = vec![
        ("DOMAIN", html(domain)),
        ("STAND", html(d["stand"].as_str().unwrap_or_default())),
        ("DOKUMENTE", tausender(zahl(&k["dokumente"]))),
        ("VERWEISE", tausender(zahl(&k["verweise"]))),
        ("SCAN_S", dezimal(scan_s, 2)),
        ("THEOREME", tausender(q.lean.theoreme as u64)),
        ("LEAN_DATEIEN", q.lean.dateien.to_string()),
        ("SAETZE_KERNEL", bereich("Kernel")),
        ("SAETZE_ZERT", bereich("Zertifikate")),
        ("SAETZE_TRANSFER", bereich("Transfer")),
        ("SAETZE_FRISTEN", bereich("Fristen")),
        ("SAETZE_MUENCHEN", bereich("Muenchen")),
        ("ZERT_DATEIEN", q.lean.zertifikat_dateien.to_string()),
        ("SORRY", q.lean.verbotene.to_string()),
        ("AXIOME", q.lean.eigene_axiome.to_string()),
        ("AUDIT_FAELLE", q.audit.eintraege.len().to_string()),
        ("MELDUNGEN", zahl(&d["fixtracker"]["meldungen"]).to_string()),
        ("LIVE_FUNDE", zahl(&k["live_funde"]).to_string()),
        (
            "LIVE_FUND",
            html(&format!(
                "{} {}",
                live["drucksache"].as_str().unwrap_or_default(),
                live["artikel"].as_str().unwrap_or_default()
            )),
        ),
        (
            "DIP_ENTWUERFE",
            zahl(&d["dip"]["zusammenfassung"]["entwuerfe"]).to_string(),
        ),
        (
            "DIP_TREFFER",
            zahl(&d["dip"]["abruf"]["treffer_gesamt"]).to_string(),
        ),
        ("TRANSFER_FALLEN", laenge(&d["transfer"]["fallen"])),
        ("FRISTEN_FAELLE", laenge(&d["fristen"]["faelle"])),
        ("FRISTEN_KARTEN", laenge(&d["fristen"]["karten"])),
        ("GRAPH_VERWEISE", tausender(zahl(&gs["verweise"]))),
        ("GRAPH_EU_AKTE", tausender(zahl(&gs["eu_akte"]))),
        ("GRAPH_EU_GESETZE", tausender(zahl(&gs["eu_gesetze"]))),
        ("MCP_WERKZEUGE", laenge(&d["mcp"])),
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
    neu_anlegen(&zdir)?;
    for m in d["zertifikate"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(m, _)| m)
    {
        let inhalt = std::fs::read(&q.lean.zertifikate[m])?;
        schreiben(zdir.join(format!("{m}.lean")), &inhalt)?;
    }
    // `meldungen/`: the Markdown drafts the Fix-Tracker links to, regenerated the same way.
    let mdir = out.join("meldungen");
    neu_anlegen(&mdir)?;
    for m in q.meldungen["eintraege"].as_array().into_iter().flatten() {
        let datei = m["datei"]
            .as_str()
            .context("meldungen_index: datei fehlt")?;
        let quelle = q.meldungen_dir.join(datei);
        let inhalt = std::fs::read(&quelle).with_context(|| format!("{}", quelle.display()))?;
        schreiben(mdir.join(datei), &inhalt)?;
    }
    Ok(dateien)
}

static PLATZHALTER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{\{([A-Z0-9_]+)\}\}").unwrap());

/// Fills every `{{NAME}}` in one pass, so inserted values are never scanned again. A placeholder
/// without a value is an error, as is a value no placeholder uses.
pub fn platzhalter_fuellen(vorlage: &str, werte: &BTreeMap<&str, String>) -> Result<String> {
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

/// Length of a JSON array as page text (0 if it is no array).
fn laenge(v: &Value) -> String {
    v.as_array().map_or(0, Vec::len).to_string()
}

/// Removes a generated output directory and creates it empty, so no stale file survives.
pub fn neu_anlegen(dir: &Path) -> Result<()> {
    if dir.exists() {
        std::fs::remove_dir_all(dir).with_context(|| format!("{}", dir.display()))?;
    }
    std::fs::create_dir_all(dir).with_context(|| format!("{}", dir.display()))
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
            &root.join("meldungen"),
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

        // Every source theorem under LeanRecht/ is counted, the same set audit.sh checks.
        assert_eq!(q.lean.theoreme, q.lean.bereiche.values().sum::<usize>());
        assert!(q.lean.theoreme >= 500, "{}", q.lean.theoreme);
        // Each verified bug carries its report; nothing else does.
        let faelle = d["faelle"].as_array().unwrap();
        let echt = faelle.iter().filter(|f| f["urteil"] == "echter_fehler");
        assert!(echt.clone().all(|f| f["meldung"]["id"] == f["id"]));
        assert_eq!(
            faelle.iter().filter(|f| !f["meldung"].is_null()).count(),
            echt.count()
        );
        assert_eq!(
            d["fixtracker"]["meldungen"],
            d["audit"]["echter_fehler"]["faelle"]
        );
        // The confirmed live finding quotes the GII file it names, byte for byte.
        let live = d["dip"]["bestaetigt"].as_array().unwrap();
        assert_eq!(live.len(), 1);
        assert_eq!(d["kennzahlen"]["live_funde"], 1);
        let gii = &live[0]["gii"];
        let xml = root.join(gii["datei"].as_str().unwrap());
        if let Ok(bytes) = std::fs::read(&xml) {
            assert_eq!(crate::gii::sha256_hex(&bytes), gii["sha256"]);
            let von = gii["byte_span"][0].as_u64().unwrap() as usize;
            let bis = gii["byte_span"][1].as_u64().unwrap() as usize;
            let stelle = String::from_utf8_lossy(&bytes[von..bis]);
            assert!(stelle.contains(live[0]["geltender_wortlaut"].as_str().unwrap()));
            assert!(!stelle.contains(live[0]["entwurf_wortlaut"].as_str().unwrap()));
        }
        // Transfer columns add up to the household net at every grid point.
        for h in d["transfer"]["haushalte"].as_array().unwrap() {
            let c = |k: &str, i: usize| h[k][i].as_i64().unwrap();
            for i in 0..h["netto"].as_array().unwrap().len() {
                let summe = i as i64 * 1000 - c("steuern", i) - c("sv", i)
                    + c("gsg", i)
                    + c("wohngeld", i)
                    + c("kiz", i)
                    + c("kindergeld", i);
                assert_eq!(summe, c("netto", i), "{} bei Index {i}", h["id"]);
            }
        }
        assert_eq!(d["fristen"]["karten"].as_array().unwrap().len(), 7);
        assert_eq!(
            d["fristen"]["faelle"].as_array().unwrap().len(),
            FAELLE.len()
        );
        assert_eq!(d["mcp"].as_array().unwrap().len(), 8);

        let out = std::env::temp_dir().join(format!("leanrecht-site-test-{}", std::process::id()));
        let dateien = bauen(&q, &out, "leanrecht.de").unwrap();
        let seite = std::fs::read_to_string(out.join("index.html")).unwrap();
        let cname = std::fs::read_to_string(out.join("CNAME")).unwrap();
        let zert = dateien
            .iter()
            .filter(|(p, _)| p.starts_with(out.join("zertifikate")))
            .count();
        for f in faelle.iter().filter(|f| !f["meldung"].is_null()) {
            let datei = out.join(f["meldung"]["datei"].as_str().unwrap());
            assert!(datei.is_file(), "{}", datei.display());
        }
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

    /// The Fristen kernel embedded in the page is a line-by-line port of the Rust mirror of
    /// `LeanRecht.Fristen`. Node runs it against every Lean-proved case and a deterministic sweep
    /// over all Länder, Rechtsgebiete, Fristarten and units; skipped where Node is missing.
    #[test]
    fn fristen_js_kernel_matches_the_rust_mirror() {
        use leanrecht_fristen::feiertage::Bundesland;
        use leanrecht_fristen::frist::{FristArt, Rechtsgebiet, bekanntgabe_ao, berechne};
        use leanrecht_fristen::kalender::von_tagen;

        let kern = VORLAGE
            .split("/* FRISTEN-KERN-ANFANG */")
            .nth(1)
            .and_then(|r| r.split("/* FRISTEN-KERN-ENDE */").next())
            .expect("Fristen-Kern in der Vorlage");
        let frist = |a: &Anfrage| {
            let e = berechne(a);
            let ueber: Vec<Value> = e
                .uebersprungen
                .iter()
                .map(|(d, g)| json!([d.iso(), g]))
                .collect();
            json!({ "a": anfrage_json(a), "roh": e.roh.iso(), "ende": e.ende.iso(),
                    "ueber": ueber, "lean": a.lean() })
        };
        let bekanntgabe = |o: Ort, aufgabe: Datum| {
            let b = bekanntgabe_ao(o, aufgabe);
            json!({ "o": ort_json(o), "aufgabe": aufgabe.iso(), "bekanntgabe": b.iso(),
                    "ende": berechne(&leanrecht_fristen::faelle::einspruch(o, b)).ende.iso() })
        };
        let mut faelle = Vec::new();
        for f in FAELLE {
            faelle.push(match f.pruefung {
                Pruefung::Frist { anfrage, .. } => frist(&anfrage),
                Pruefung::Bekanntgabe { ort, aufgabe, .. } => bekanntgabe(ort, aufgabe),
            });
        }
        let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut zufall = |n: u64| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x % n
        };
        let (von, bis) = (
            zu_tagen(Datum::new(1991, 1, 1)),
            zu_tagen(Datum::new(2199, 10, 1)),
        );
        for k in 0..24_000u64 {
            let land = Bundesland::ALLE[zufall(16) as usize];
            let ort = Ort {
                land,
                mariae_himmelfahrt: land == Bundesland::BY && zufall(2) == 0,
                friedensfest: land == Bundesland::BY && zufall(2) == 0,
                fronleichnam: matches!(land, Bundesland::SN | Bundesland::TH) && zufall(2) == 0,
            };
            let anker = von_tagen(von + zufall(bis - von));
            if k % 5 == 0 {
                faelle.push(bekanntgabe(ort, anker));
                continue;
            }
            let dauer = match zufall(4) {
                0 => Dauer::Tage(1 + zufall(40)),
                1 => Dauer::Wochen(1 + zufall(8)),
                2 => Dauer::Monate(1 + zufall(24)),
                _ => Dauer::Jahre(1 + zufall(3)),
            };
            let mut a = Anfrage::neu(
                Rechtsgebiet::ALLE[zufall(4) as usize],
                if zufall(2) == 0 {
                    FristArt::Ereignisfrist
                } else {
                    FristArt::Beginnfrist
                },
                anker,
                dauer,
                ort,
            );
            a.erklaerung_oder_leistung = zufall(4) != 0;
            a.hinweis_auf_bestimmten_tag = zufall(4) == 0;
            a.behoerdlicher_leistungszeitraum = zufall(4) == 0;
            faelle.push(frist(&a));
        }
        let pruefer = r#"
const fs = require("fs");
const faelle = JSON.parse(fs.readFileSync(0, "utf8"));
const fehler = [];
for (const f of faelle) {
  if (f.a) {
    const e = FK.berechne(f.a);
    const lean = FK.anfrageLean(f.a);
    if (e.roh !== f.roh || e.ende !== f.ende || JSON.stringify(e.uebersprungen) !== JSON.stringify(f.ueber) || lean !== f.lean)
      fehler.push({ soll: f, ist: e, lean });
  } else {
    const b = FK.bekanntgabeAO(f.o, f.aufgabe);
    const e = FK.berechne(FK.einspruch(f.o, b.datum));
    if (b.datum !== f.bekanntgabe || e.ende !== f.ende) fehler.push({ soll: f, ist: [b, e] });
  }
}
process.stdout.write(JSON.stringify({ geprueft: faelle.length, fehler: fehler.length, beispiele: fehler.slice(0, 5) }));
"#;
        let dir = std::env::temp_dir().join(format!("leanrecht-fristen-js-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let skript = dir.join("pruefen.js");
        std::fs::write(&skript, format!("{kern}\n{pruefer}")).unwrap();
        let kind = std::process::Command::new("node")
            .arg(&skript)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn();
        let Ok(mut kind) = kind else {
            std::fs::remove_dir_all(&dir).unwrap();
            // In CI muss der Abgleich laufen; lokal ohne Node wird er übersprungen.
            assert!(
                std::env::var_os("CI").is_none(),
                "node fehlt in CI: Fristen-JS-Abgleich nicht möglich"
            );
            eprintln!("node nicht gefunden: Fristen-JS-Test übersprungen");
            return;
        };
        {
            use std::io::Write;
            let eingabe = serde_json::to_vec(&faelle).unwrap();
            kind.stdin.take().unwrap().write_all(&eingabe).unwrap();
        }
        let aus = kind.wait_with_output().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(
            aus.status.success(),
            "{}",
            String::from_utf8_lossy(&aus.stderr)
        );
        let v: Value = serde_json::from_slice(&aus.stdout).unwrap();
        assert_eq!(v["geprueft"], faelle.len());
        assert_eq!(v["fehler"], 0, "{:#}", v["beispiele"]);
    }
}
