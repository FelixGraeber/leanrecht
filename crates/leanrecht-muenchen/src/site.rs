//! Unterseite `leanrecht.de/muenchen/`, erzeugt aus versionierten Dateien.
//!
//! Eingaben: `results/muenchen_report.json` (Scan), `results/muenchen_oparl_live.json`
//! (OParl-Monitor), `fixtures/muenchen_audit_verifiziert.json` (Live-Register) und
//! `lean/LeanRecht/Muenchen/**`. Keine Zahl steht in der Vorlage; das CSS kommt von der
//! Bundesseite ([`leanrecht_core::site::stil`]). Der ZwSt-Rechner rechnet in JavaScript denselben
//! Kern wie Lean und Rust; ein Test lässt ihn unter Node gegen das Lean-Gitter laufen.

use crate::audit::{Eintrag, Fundstelle, Meldestatus, Register, Urteil};
use crate::zweitwohnungsteuer::{self as zwst, LEAN_BEISPIELE};
use anyhow::{Context, Result, bail};
use leanrecht_core::site::{
    dezimal, html, neu_anlegen, platzhalter_fuellen, stil, tausender, zertifikat_auszug,
};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const VORLAGE: &str = include_str!("site_vorlage.html");

/// Bayerische Gesetze der Graph-Spalte (Slug im Landesindex).
const BAYERN_GRAPH: [&str; 9] = [
    "by_baygo",
    "by_baykag",
    "by_baybo",
    "by_baylstvg",
    "by_bayeug",
    "by_baynatschg",
    "by_baystrwg",
    "by_bayvwvfg",
    "by_baykg",
];
/// Bundesgesetze der Graph-Spalte: (Slug, Anzeige). `bbaug` ist der Slug des BauGB auf
/// gesetze-im-internet.de; `sgb` ist die Familie aller SGB-Bücher (`bund_familien`).
const BUND_GRAPH: [(&str, &str); 8] = [
    ("bbaug", "BauGB"),
    ("owig_1968", "OWiG"),
    ("bgb", "BGB"),
    ("sgb", "SGB"),
    ("ao_1977", "AO"),
    ("whg_2009", "WHG"),
    ("krwg", "KrWG"),
    ("waffg_2002", "WaffG"),
];
const MONATE: [&str; 12] = [
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];

static THEOREM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*(?:private |protected )?theorem (\S+)").unwrap());
static SORRY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(sorry|admit)\b").unwrap());
static NATIVE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bnative_decide\b").unwrap());
static AXIOM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^\s*(axiom|opaque)\b").unwrap());

/// Lean-Dateien unter `LeanRecht/Muenchen/` mit ihren Sätzen.
#[derive(Debug, Default)]
struct LeanMuenchen {
    kernel: usize,
    zwst: usize,
    zertifikate: usize,
    sorry: usize,
    native: usize,
    axiome: usize,
    /// Dateiname → (Pfad, Satznamen); alle Zertifikate plus Kernel und Zweitwohnungsteuer.
    dateien: BTreeMap<String, (PathBuf, Vec<String>)>,
    zertifikat_dateien: usize,
}

impl LeanMuenchen {
    fn laden(lean_dir: &Path) -> Result<Self> {
        let wurzel = lean_dir.join("LeanRecht").join("Muenchen");
        let mut pfade = vec![
            wurzel.join("Kernel.lean"),
            wurzel.join("Zweitwohnungsteuer.lean"),
        ];
        let certs = wurzel.join("Certs");
        let mut zert: Vec<PathBuf> = std::fs::read_dir(&certs)
            .with_context(|| format!("{}", certs.display()))?
            .map(|e| e.map(|e| e.path()))
            .collect::<std::io::Result<_>>()?;
        zert.retain(|p| p.extension().is_some_and(|x| x == "lean"));
        zert.sort();
        let mut s = LeanMuenchen {
            zertifikat_dateien: zert.len(),
            ..Default::default()
        };
        pfade.extend(zert);
        for p in pfade {
            let text = std::fs::read_to_string(&p).with_context(|| format!("{}", p.display()))?;
            let saetze: Vec<String> = THEOREM
                .captures_iter(&text)
                .map(|c| c[1].to_string())
                .collect();
            s.sorry += SORRY.find_iter(&text).count();
            s.native += NATIVE.find_iter(&text).count();
            s.axiome += AXIOM.find_iter(&text).count();
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            match name.as_str() {
                "Kernel.lean" => s.kernel += saetze.len(),
                "Zweitwohnungsteuer.lean" => s.zwst += saetze.len(),
                _ => s.zertifikate += saetze.len(),
            }
            s.dateien.insert(name, (p, saetze));
        }
        Ok(s)
    }

    fn saetze(&self) -> usize {
        self.kernel + self.zwst + self.zertifikate
    }
}

fn json_lesen(pfad: &Path) -> Result<Value> {
    let text = std::fs::read_to_string(pfad).with_context(|| format!("{}", pfad.display()))?;
    serde_json::from_str(&text).with_context(|| format!("{} parsen", pfad.display()))
}

fn zahl(v: &Value) -> u64 {
    v.as_u64().unwrap_or(0)
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

/// „2026-12-14“ → „14.12.2026“ (andere Texte unverändert).
fn datum_de(iso: &str) -> String {
    let t: Vec<&str> = iso.get(..10).unwrap_or(iso).split('-').collect();
    match t.as_slice() {
        [j, m, d] if j.len() == 4 => format!("{d}.{m}.{j}"),
        _ => iso.to_string(),
    }
}

fn urteil_text(u: Urteil) -> &'static str {
    match u {
        Urteil::EchterFehler => "Echter Fehler",
        Urteil::Gegenbeleg => "Gegenbeleg",
        Urteil::Fehlalarm => "Fehlalarm",
    }
}

fn status_text(s: &str) -> &str {
    match s {
        "ZielAufgehoben" => "Ziel aufgehoben",
        "ZielFehltInVollstaendigemDokument" => "Ziel fehlt im vollständigen Dokument",
        "DatenlageOffen" => "Datenlage offen",
        "ZielVorhanden" => "Ziel vorhanden",
        s => s,
    }
}

fn badge(u: Urteil) -> String {
    format!(
        r#"<span class="badge b-{}">{}</span>"#,
        u.name(),
        urteil_text(u)
    )
}

fn meldestatus_pille(m: Meldestatus) -> String {
    let klasse = match m {
        Meldestatus::Bestaetigt => "st-Offen",
        Meldestatus::Gemeldet => "st-Gemeldet",
        Meldestatus::ImStadtrat => "st-ImEntwurf",
        Meldestatus::Behoben => "st-Behoben",
    };
    format!(r#"<span class="st {klasse}">{}</span>"#, m.anzeige())
}

/// Das Zitat mit dem markierten Fundtext.
fn zitat_html(zitat: &str, fundtext: &str) -> String {
    match zitat.find(fundtext).filter(|_| !fundtext.is_empty()) {
        Some(i) => format!(
            "{}<mark>{}</mark>{}",
            html(&zitat[..i]),
            html(fundtext),
            html(&zitat[i + fundtext.len()..])
        ),
        None => html(zitat),
    }
}

/// Was der Scanner als Ziel gefunden hat: aufgehobenes Gesetz oder fehlende Einheit.
fn ziel_text(b: &Value) -> String {
    let e = &b["erlass"];
    if e.is_object() {
        let ab = zahl(&e["aufgehoben_ab"]);
        return format!(
            "{} – aufgehoben mit Wirkung vom {:02}.{:02}.{} ({}); Nachfolger laut Erlassregister: {}",
            text(&e["name"]),
            ab % 100,
            ab / 100 % 100,
            ab / 10_000,
            text(&e["beleg"]),
            text(&e["nachfolger"])
        );
    }
    let z = &b["ziel"];
    if z.is_object() {
        return format!(
            "{} {}{} – {}",
            text(&z["bezeichnung"]),
            text(&z["einheit"]),
            text(&z["pfad"]),
            text(&z["detail"])
        );
    }
    String::new()
}

/// `"Keiner"` oder `{"Art": "Beleg"}` aus dem Bericht.
fn gegenbeleg_text(v: &Value) -> Option<String> {
    let (art, beleg) = v.as_object()?.iter().next()?;
    let art = match art.as_str() {
        "HerausgeberHinweis" => "Herausgeberhinweis",
        a => a,
    };
    Some(match beleg.as_str() {
        Some(b) => format!("{art}: {b}"),
        None => art.to_string(),
    })
}

/// Befund aus einer Vorschrift, die nicht die Landeshauptstadt erlassen hat.
fn fremd(b: &Value) -> bool {
    b["erlassbehoerde"]["fremd"].as_bool() == Some(true)
}

struct Kontext<'a> {
    befunde: BTreeMap<&'a str, &'a Value>,
    lean: &'a LeanMuenchen,
}

impl Kontext<'_> {
    /// Seite einer fremden Erlassbehörde (laut Register oder laut Scan).
    fn seite_fremd(&self, e: &Eintrag) -> bool {
        e.erlassbehoerde.is_some()
            || e.fundstellen
                .iter()
                .any(|f| self.befund(&f.befund_id).is_ok_and(fremd))
    }

    fn befund(&self, id: &str) -> Result<&Value> {
        self.befunde
            .get(id)
            .copied()
            .with_context(|| format!("Register-Befund {id} fehlt im Bericht"))
    }

    /// Zertifikatsdatei eines Befunds (`lean_modul` → `Certs/<Name>.lean`).
    fn zertifikat(&self, b: &Value) -> Result<(String, &(PathBuf, Vec<String>))> {
        let modul = text(&b["lean_modul"]);
        let name = format!("{}.lean", modul.rsplit('.').next().unwrap_or_default());
        let datei = self
            .lean
            .dateien
            .get(&name)
            .with_context(|| format!("Befund {}: Zertifikat {modul} fehlt", text(&b["id"])))?;
        Ok((name, datei))
    }

    fn fundstelle_html(&self, f: &Fundstelle, nr: &str) -> Result<String> {
        let b = self.befund(&f.befund_id)?;
        let (name, (pfad, saetze)) = self.zertifikat(b)?;
        let quelltext =
            std::fs::read_to_string(pfad).with_context(|| format!("{}", pfad.display()))?;
        let datei = format!("zertifikate/{name}");
        let mut fakten = vec![
            ("Urteil", html(&f.begruendung)),
            (
                "Nachfolgenorm",
                html(f.nachfolgenorm.as_deref().unwrap_or("–")),
            ),
            ("Ziel laut Scan", html(&ziel_text(b))),
            (
                "Prüfstatus",
                format!(
                    "{} · Konfidenz {} · {}",
                    html(status_text(text(&b["status"]))),
                    html(text(&b["konfidenz"])),
                    html(text(&b["kategorie"]))
                ),
            ),
        ];
        if let Some(g) = gegenbeleg_text(&b["gegenbeleg"]) {
            fakten.push(("Gegenbeleg", html(&g)));
        }
        if fremd(b) {
            fakten.push(("Erlassbehörde", html(text(&b["erlassbehoerde"]["name"]))));
        }
        fakten.push((
            "SHA-256",
            format!(
                r#"<span class="hash">{}</span>"#,
                html(text(&b["source_sha256"]))
            ),
        ));
        fakten.push((
            "Byte-Stelle",
            format!(
                "[{}, {}) in der Quelldatei",
                zahl(&b["byte_span"][0]),
                zahl(&b["byte_span"][1])
            ),
        ));
        let dl: String = fakten
            .iter()
            .map(|(k, v)| format!("<dt>{k}</dt><dd>{v}</dd>"))
            .collect();
        Ok(format!(
            r#"<div class="befund">
<div class="kopfzeile">{badge}<span class="stelle">{stelle} → {zitiert}</span></div>
<div><blockquote class="zitat">{zitat}</blockquote><div class="zitat-quelle">Stadtrecht Nr. {nr}, {stelle} · Fassung gültig ab {fassung} · <a href="{quelle}" rel="noopener">Quelle</a></div></div>
<dl class="fakten">{dl}</dl>
<div class="zert"><details><summary><code>{modul}</code><span class="theoreme">{n} {saetze_wort}: {saetze}</span></summary><pre class="lean"><code>{auszug}</code></pre><div class="datei"><a href="{datei}">Vollständige Datei</a> · {zeilen} Zeilen · {bytes} Bytes</div></details></div>
</div>"#,
            badge = badge(f.urteil),
            stelle = html(&f.stelle),
            zitiert = html(&f.zitiert),
            zitat = zitat_html(text(&b["zitat"]), text(&b["fundtext"])),
            nr = html(nr),
            fassung = datum_de(text(&b["fassung_gueltig_ab"])),
            quelle = html(text(&b["quelle_url"])),
            modul = html(name.trim_end_matches(".lean")),
            n = saetze.len(),
            saetze_wort = if saetze.len() == 1 { "Satz" } else { "Sätze" },
            saetze = html(&saetze.join(", ")),
            auszug = html(&zertifikat_auszug(&quelltext, &datei)),
            zeilen = tausender(quelltext.lines().count() as u64),
            bytes = tausender(quelltext.len() as u64),
        ))
    }

    fn karte(&self, e: &Eintrag) -> Result<String> {
        let urteile: BTreeSet<Urteil> = e.fundstellen.iter().map(|f| f.urteil).collect();
        let fremd = self.seite_fremd(e);
        let mut meta = vec![format!(
            "{} Fundstelle{}",
            e.fundstellen.len(),
            if e.fundstellen.len() == 1 { "" } else { "n" }
        )];
        if urteile.len() > 1 {
            meta.push(format!(
                "gemischt: {}",
                urteile
                    .iter()
                    .map(|u| {
                        let n = e.fundstellen.iter().filter(|f| f.urteil == *u).count();
                        format!("{n} × {}", urteil_text(*u))
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if let Some(b) = &e.erlassbehoerde {
            meta.push(format!("Erlassbehörde: {}", html(b)));
        }
        if e.live_bestaetigt {
            meta.push(format!(
                r#"<span class="abgleich ok">✓ live bestätigt {}</span>"#,
                datum_de(&e.live_geprueft)
            ));
        }
        if e.urteil == Urteil::EchterFehler {
            meta.push(meldestatus_pille(e.meldestatus));
        }
        let mut notizen = String::new();
        for (klasse, titel, inhalt) in [
            ("notiz", "Jahrgänge und Übergang", &e.jahrgangsnotiz),
            ("notiz ziel", "Zielklarstellung", &e.zielklarstellung),
        ] {
            if let Some(t) = inhalt {
                notizen.push_str(&format!(
                    r#"<div class="{klasse}"><strong>{titel}</strong><span>{}</span></div>"#,
                    html(t)
                ));
            }
        }
        if let Some(b) = &e.erlassbehoerde {
            notizen.push_str(&format!(
                r#"<div class="notiz behoerde"><strong>Erlassbehörde</strong><span>{} – nicht die Landeshauptstadt München. Ein Befund hier ist kein Fehler des Münchner Satzungsgebers.</span></div>"#,
                html(b)
            ));
        }
        if e.urteil == Urteil::EchterFehler
            && (e.meldestatus_datum.is_some() || e.meldestatus_beleg.is_some())
        {
            let mut details = vec![e.meldestatus.anzeige().to_string()];
            if let Some(d) = &e.meldestatus_datum {
                details.push(format!("Stand {}", datum_de(d)));
            }
            if let Some(b) = &e.meldestatus_beleg {
                details.push(b.clone());
            }
            notizen.push_str(&format!(
                r#"<div class="notiz ziel"><strong>Fix-Tracker</strong><span>{}</span></div>"#,
                html(&details.join(" · "))
            ));
        }
        let fundstellen = e
            .fundstellen
            .iter()
            .map(|f| self.fundstelle_html(f, &e.nr))
            .collect::<Result<Vec<_>>>()?
            .join("\n");
        let belege: String = e
            .belege
            .iter()
            .map(|b| {
                let art = match b.art.as_str() {
                    "stadtrecht" => "Stadtrecht",
                    "gesetze_bayern" => "Bayern",
                    "gii" => "Bund",
                    a => a,
                };
                format!(
                    r#"<li><span class="art amtlich">{}</span><a href="{}" rel="noopener">{}</a></li>"#,
                    html(art),
                    html(&b.url),
                    html(&b.titel)
                )
            })
            .collect();
        Ok(format!(
            r#"<details class="fall" id="nr-{id}" data-urteile="{urteile}" data-fremd="{fremd}">
<summary class="fall-kopf">{badge}<span class="fall-titel">Nr. {nr} · {kurztitel}</span><svg class="pfeil" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="m6 9 6 6 6-6"/></svg><span class="fall-meta">{meta}</span></summary>
<div class="fall-inhalt">
<p class="begruendung">{kern}</p>
<p class="klein">Live-Fassung, geprüft am {geprueft}: <a href="{live}" rel="noopener">{live_kurz}</a></p>
{notizen}
<div><h4>Fundstelle{plural} mit Lean-Zertifikat</h4><div class="fundstellen">
{fundstellen}
</div></div>
<div><h4>Belege</h4><ul class="belege">{belege}</ul></div>
</div>
</details>"#,
            id = html(&e.nr),
            urteile = urteile
                .iter()
                .map(|u| u.name())
                .collect::<Vec<_>>()
                .join(" "),
            fremd = u8::from(fremd),
            badge = badge(e.urteil),
            nr = html(&e.nr),
            kurztitel = html(&e.kurztitel),
            meta = meta
                .iter()
                .map(|m| format!("<span>{m}</span>"))
                .collect::<String>(),
            kern = html(&e.kern),
            geprueft = datum_de(&e.live_geprueft),
            live = html(&e.live_url),
            live_kurz = html(e.live_url.trim_start_matches("https://")),
            plural = if e.fundstellen.len() == 1 { "" } else { "n" },
        ))
    }
}

/// Eine klickbare Zeile im Blast-Radius-Explorer; Balkenbreite = Anteil an allen Münchner Vorschriften.
fn gesetz_zeile(
    slug: &str,
    name: &str,
    titel: &str,
    n: u64,
    gesamt: u64,
    bund: bool,
    aktiv: bool,
) -> String {
    let anteil = if gesamt == 0 {
        0.0
    } else {
        n as f64 * 100.0 / gesamt as f64
    };
    format!(
        r#"<button type="button" class="gesetz-zeile{}" data-slug="{}" aria-pressed="{}" title="{}"><b>{}</b><span class="spur"><span class="fuell" style="width:{}%"></span></span><span class="num">{}</span></button>"#,
        if bund { " bund" } else { "" },
        html(slug),
        if aktiv { "true" } else { "false" },
        html(titel),
        html(name),
        dezimal(anteil, 1).replace(',', "."),
        n
    )
}

fn normen_fuer_slug(br: &Value, liste: &str, slug: &str) -> Vec<Value> {
    let mut alle: Vec<&Value> = br[liste]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|n| {
            let s = text(&n["slug"]);
            if slug == "sgb" {
                s.starts_with("sgb_")
            } else {
                s == slug
            }
        })
        .collect();
    alle.sort_by(|a, b| {
        let a_kaputt = text(&a["status_heute"]) != "ZielVorhanden";
        let b_kaputt = text(&b["status_heute"]) != "ZielVorhanden";
        b_kaputt
            .cmp(&a_kaputt)
            .then_with(|| zahl(&b["satzungen"]).cmp(&zahl(&a["satzungen"])))
            .then_with(|| text(&a["einheit"]).cmp(text(&b["einheit"])))
    });
    alle.into_iter()
        .take(8)
        .map(|n| {
            let label = if slug == "sgb" {
                format!("{} {}", text(&n["bezeichnung"]), text(&n["einheit"]))
            } else {
                text(&n["einheit"]).to_string()
            };
            json!({
                "einheit": label,
                "satzungen": zahl(&n["satzungen"]),
                "verweise": zahl(&n["verweise"]),
                "status": text(&n["status_heute"]),
            })
        })
        .collect()
}

fn befunde_fuer_slug(register: &Register, kontext: &Kontext<'_>, slug: &str) -> Vec<Value> {
    let mut out = Vec::new();
    for e in &register.eintraege {
        for f in &e.fundstellen {
            let Ok(b) = kontext.befund(&f.befund_id) else {
                continue;
            };
            let ziel_slug = text(&b["ziel"]["slug"]);
            let erlass_slug = text(&b["erlass"]["slug"]);
            let passt = match slug {
                "sgb" => ziel_slug.starts_with("sgb_") || erlass_slug == "bshg",
                "krwg" => ziel_slug == "krwg" || erlass_slug == "krw_abfg",
                s => ziel_slug == s,
            };
            if passt {
                out.push(json!({
                    "nr": e.nr,
                    "kurztitel": e.kurztitel,
                    "stelle": f.stelle,
                    "zitiert": f.zitiert,
                    "urteil": f.urteil.name(),
                    "nachfolgenorm": f.nachfolgenorm,
                }));
            }
        }
    }
    out
}

fn graph(
    bericht: &Value,
    register: &Register,
    kontext: &Kontext<'_>,
) -> Result<(String, Value, Vec<Value>)> {
    let br = &bericht["blast_radius"];
    let gesamt = zahl(&bericht["muenchen"]["dateien"]);
    let titel_bayern: BTreeMap<&str, &str> = bericht["bayern"]["liste"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|g| (text(&g["slug"]), text(&g["titel"])))
        .collect();
    let suchen = |listen: &[&str], slug: &str| -> Result<&Value> {
        listen
            .iter()
            .flat_map(|l| br[*l].as_array().into_iter().flatten())
            .find(|g| text(&g["slug"]) == slug)
            .with_context(|| format!("blast_radius: {slug} fehlt"))
    };
    let mut bayern = Vec::new();
    let mut explorer = Vec::new();
    for slug in BAYERN_GRAPH {
        let g = suchen(&["bayern_gesetze"], slug)?;
        let name = text(&g["bezeichnung"]).to_string();
        let titel = titel_bayern.get(slug).copied().unwrap_or("").to_string();
        let satz = zahl(&g["satzungen"]);
        bayern.push((slug.to_string(), name.clone(), titel.clone(), satz));
        explorer.push(json!({
            "slug": slug,
            "name": name,
            "titel": titel,
            "stufe": "Bayern",
            "satzungen": satz,
            "normtext": zahl(&g["satzungen_normtext"]),
            "eingangsformel": zahl(&g["satzungen_eingangsformel"]),
            "bussgeld": zahl(&g["satzungen_bussgeld"]),
            "verweise": zahl(&g["verweise"]),
            "normen": normen_fuer_slug(br, "bayern_normen", slug),
            "befunde": befunde_fuer_slug(register, kontext, slug),
        }));
    }
    let mut bund = Vec::new();
    for (slug, name) in BUND_GRAPH {
        let g = suchen(&["bund_gesetze", "bund_familien"], slug)?;
        let satz = zahl(&g["satzungen"]);
        let titel = match slug {
            "sgb" => "Sozialgesetzbuch, alle Bücher (Vereinigungsmenge)".to_string(),
            "bbaug" => "Baugesetzbuch (gesetze-im-internet.de/bbaug)".to_string(),
            "ao_1977" => "Abgabenordnung (gesetze-im-internet.de/ao_1977)".to_string(),
            "owig_1968" => "Gesetz über Ordnungswidrigkeiten (owig_1968)".to_string(),
            "bgb" => "Bürgerliches Gesetzbuch (bgb)".to_string(),
            "whg_2009" => "Wasserhaushaltsgesetz (whg_2009)".to_string(),
            "krwg" => "Kreislaufwirtschaftsgesetz (krwg)".to_string(),
            "waffg_2002" => "Waffengesetz (waffg_2002)".to_string(),
            _ => format!("gesetze-im-internet.de/{slug}"),
        };
        bund.push((slug.to_string(), name.to_string(), titel.clone(), satz));
        explorer.push(json!({
            "slug": slug,
            "name": name,
            "titel": titel,
            "stufe": "Bund",
            "satzungen": satz,
            "normtext": zahl(&g["satzungen_normtext"]),
            "eingangsformel": zahl(&g["satzungen_eingangsformel"]),
            "bussgeld": zahl(&g["satzungen_bussgeld"]),
            "verweise": zahl(&g["verweise"]),
            "normen": normen_fuer_slug(br, "bund_normen", slug),
            "befunde": befunde_fuer_slug(register, kontext, slug),
        }));
    }
    bayern.sort_by(|a, b| b.3.cmp(&a.3).then(a.1.cmp(&b.1)));
    bund.sort_by(|a, b| b.3.cmp(&a.3).then(a.1.cmp(&b.1)));
    let v = &bericht["verweise"];
    let html_bayern: String = bayern
        .iter()
        .enumerate()
        .map(|(i, (s, n, t, z))| gesetz_zeile(s, n, t, *z, gesamt, false, i == 0))
        .collect();
    let html_bund: String = bund
        .iter()
        .map(|(s, n, t, z)| gesetz_zeile(s, n, t, *z, gesamt, true, false))
        .collect();
    let seite = format!(
        r#"<div class="sankey-wrap">
  <div class="liste-kopf"><h4>Verweisfluss über drei Ebenen ({verweise} Verweise aus {satzungen} Satzungen)</h4><span class="klein" id="fluss-info">Über ein Band fahren für Details</span></div>
  <div class="sankey-scroll"><svg id="fluss-svg" viewBox="0 0 920 278" role="img" aria-labelledby="fluss-svg-titel"><title id="fluss-svg-titel">Verweisfluss von 348 Münchner Satzungen über München, Bayern und Bund zum vierwertigen Prüfurteil</title></svg></div>
  <div class="legende">
    <span><i class="flaeche-ok"></i>Ziel vorhanden</span>
    <span><i class="flaeche-offen"></i>Datenlage offen (statisch / unaufgelöst / EU)</span>
    <span><i class="flaeche"></i>Ziel fehlt oder aufgehoben (Prüfkandidaten)</span>
  </div>
</div>
<div class="explorer-grid">
  <div class="ebenen-listen">
    <div class="ebene"><h3>Bayern</h3><p class="sub">{bayern_n} Landesgesetze · {bayern_v} Verweise (klickbar)</p>{html_bayern}</div>
    <div class="ebene"><h3>Bund</h3><p class="sub">{bund_n} Bundesgesetze · {bund_v} Verweise (klickbar)</p>{html_bund}</div>
  </div>
  <div class="panel" id="gesetz-detail" aria-live="polite"></div>
</div>
<p class="klein" style="margin-top:12px">Balken: Anteil der {satzungen} Münchner Vorschriften, die das Gesetz zitieren. Klicken Sie ein Gesetz an, um Eingangsformel, Normtext, Bußgeldbezüge, meistzitierte Paragrafen und betroffene bestätigte Befunde zu sehen.</p>"#,
        satzungen = tausender(gesamt),
        verweise = tausender(zahl(&v["gesamt"])),
        bayern_n = tausender(zahl(&bericht["bayern"]["gesetze"])),
        bayern_v = tausender(zahl(&v["bayern"]["gesamt"])),
        bund_n = tausender(zahl(&bericht["bund"]["dokumente"])),
        bund_v = tausender(zahl(&v["bund"]["gesamt"])),
    );
    let daten = json!({
        "bayern": bayern.iter().map(|(_, n, t, z)| json!({"gesetz": n, "titel": t, "satzungen": z})).collect::<Vec<_>>(),
        "bund": bund.iter().map(|(_, n, t, z)| json!({"gesetz": n, "titel": t, "satzungen": z})).collect::<Vec<_>>(),
    });
    Ok((seite, daten, explorer))
}

fn fluss_daten(bericht: &Value, register: &Register) -> Value {
    let v = &bericht["verweise"];
    let st = |ebene: &str, key: &str| zahl(&v[ebene]["nach_status"][key]);
    let intern_v = st("muenchen_intern", "zielVorhanden");
    let intern_o = st("muenchen_intern", "datenlageOffen");
    let intern_f = st("muenchen_intern", "zielFehltInVollstaendigemDokument")
        + st("muenchen_intern", "zielAufgehoben");
    let bayern_v = st("bayern", "zielVorhanden");
    let bayern_o = st("bayern", "datenlageOffen");
    let bayern_f =
        st("bayern", "zielFehltInVollstaendigemDokument") + st("bayern", "zielAufgehoben");
    let bund_v = st("bund", "zielVorhanden");
    let bund_o = st("bund", "datenlageOffen");
    let bund_f = st("bund", "zielFehltInVollstaendigemDokument") + st("bund", "zielAufgehoben");
    let sonst_o = zahl(&v["unaufgeloest"]["gesamt"]) + zahl(&v["eu"]["gesamt"]);
    let echt_seiten = register
        .eintraege
        .iter()
        .filter(|e| e.urteil == Urteil::EchterFehler)
        .count();
    let echt_f: usize = register
        .fundstellen()
        .filter(|(_, f)| f.urteil == Urteil::EchterFehler)
        .count();
    json!({
        "satzungen": zahl(&bericht["muenchen"]["dateien"]),
        "verweise": zahl(&v["gesamt"]),
        "ebenen": [
            { "id": "intern", "label": "München intern", "gesamt": zahl(&v["muenchen_intern"]["gesamt"]), "vorhanden": intern_v, "offen": intern_o, "fehler": intern_f },
            { "id": "bayern", "label": "Freistaat Bayern", "gesamt": zahl(&v["bayern"]["gesamt"]), "vorhanden": bayern_v, "offen": bayern_o, "fehler": bayern_f },
            { "id": "bund", "label": "Bund", "gesamt": zahl(&v["bund"]["gesamt"]), "vorhanden": bund_v, "offen": bund_o, "fehler": bund_f },
            { "id": "sonstige", "label": "Unaufgelöst & EU", "gesamt": sonst_o, "vorhanden": 0, "offen": sonst_o, "fehler": 0 },
        ],
        "status": {
            "vorhanden": intern_v + bayern_v + bund_v,
            "offen": intern_o + bayern_o + bund_o + sonst_o,
            "fehler": intern_f + bayern_f + bund_f,
        },
        "trichter": {
            "befunde": zahl(&bericht["befunde_statistik"]["gesamt"]),
            "hoch": zahl(&bericht["befunde_statistik"]["hoch_plausibel"]),
            "echt_seiten": echt_seiten,
            "echt_fundstellen": echt_f,
        },
    })
}

fn buehne_daten(register: &Register, kontext: &Kontext<'_>) -> Result<Value> {
    let mut faelle = serde_json::Map::new();
    for nr in ["155", "580", "A19", "740", "A10"] {
        let e = register
            .eintraege
            .iter()
            .find(|x| x.nr == nr)
            .with_context(|| format!("Bühne: Nr. {nr} fehlt im Register"))?;
        let mut funde = Vec::new();
        for f in &e.fundstellen {
            let b = kontext.befund(&f.befund_id)?;
            funde.push(json!({
                "stelle": f.stelle,
                "zitiert": f.zitiert,
                "urteil": f.urteil.name(),
                "nachfolgenorm": f.nachfolgenorm,
                "zitat": text(&b["zitat"]),
                "fundtext": text(&b["fundtext"]),
                "fassung": datum_de(text(&b["fassung_gueltig_ab"])),
                "status": text(&b["status"]),
                "sha": text(&b["source_sha256"]).get(..12).unwrap_or(""),
                "lean": text(&b["lean_modul"]).rsplit('.').next().unwrap_or(""),
            }));
        }
        faelle.insert(
            nr.to_string(),
            json!({
                "nr": e.nr,
                "kurztitel": e.kurztitel,
                "live_url": e.live_url,
                "geprueft": datum_de(&e.live_geprueft),
                "urteil": e.urteil.name(),
                "funde": funde,
            }),
        );
    }
    Ok(Value::Object(faelle))
}

/// Erste Zeile eines OParl-Titels (Absätze im Titel trennen Unterpunkte).
fn titel_kopf(name: &str) -> String {
    name.split("\n\n")
        .next()
        .unwrap_or(name)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Vorlagen-ID am Ende der OParl-Papier-URL.
fn papier_id(p: &Value) -> &str {
    text(&p["id"]).rsplit('/').next().unwrap_or_default()
}

fn oparl(o: &Value) -> Result<(String, String, Value)> {
    let mut treffer = String::new();
    let mut daten = Vec::new();
    for t in o["treffer"].as_array().into_iter().flatten() {
        let p = &t["papier"];
        let id = papier_id(p);
        let risi = (text(&p["paper_type"]) == "Stadtratsvorlage")
            .then(|| format!("https://risi.muenchen.de/risi/sitzungsvorlage/detail/{id}"));
        let name = text(&p["name"]);
        let rest: Vec<String> = name
            .split("\n\n")
            .skip(1)
            .map(|a| a.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect();
        for z in t["zuordnungen"].as_array().into_iter().flatten() {
            let mut links = Vec::new();
            if let Some(r) = &risi {
                links.push(format!(
                    r#"<a href="{}" rel="noopener">RIS der Stadt ({id})</a>"#,
                    html(r)
                ));
            }
            links.push(format!(
                r#"<a href="{}" rel="noopener">muenchen-transparent.de</a>"#,
                html(text(&p["web"]))
            ));
            links.push(format!(
                r#"<a href="{}" rel="noopener">Stadtrecht Nr. {}</a>"#,
                html(text(&z["quelle_url"])),
                html(text(&z["stadtrecht_nr"]))
            ));
            treffer.push_str(&format!(
                r#"<article class="papier">
<h4>{titel}</h4>
<p>{reference} · {typ} · eingestellt am {datum}</p>
{rest}<p>Trifft <strong>Stadtrecht Nr. {nr} „{kurztitel}“</strong> (gültig ab {gueltig}) – {grund}, Stärke {staerke}.</p>
<div class="links">{links}</div>
</article>
"#,
                titel = html(&titel_kopf(name)),
                reference = html(text(&p["reference"])),
                typ = html(text(&p["paper_type"])),
                datum = datum_de(text(&p["created"])),
                rest = rest
                    .iter()
                    .map(|r| format!("<p>{}</p>\n", html(r)))
                    .collect::<String>(),
                nr = html(text(&z["stadtrecht_nr"])),
                kurztitel = html(text(&z["kurztitel"])),
                gueltig = datum_de(text(&z["gueltig_ab"])),
                grund = html(text(&z["grund"])),
                staerke = html(text(&z["staerke"])),
                links = links.join(""),
            ));
            daten.push(json!({
                "vorlage": id,
                "reference": p["reference"],
                "titel": titel_kopf(name),
                "risi": risi,
                "web": p["web"],
                "stadtrecht_nr": z["stadtrecht_nr"],
                "kurztitel": z["kurztitel"],
                "staerke": z["staerke"],
            }));
        }
    }
    if daten.is_empty() {
        bail!("OParl: keine zugeordneten Papiere");
    }
    let liste: String = o["relevant_ohne_zuordnung"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| {
            format!(
                r#"<li><a href="{}" rel="noopener">{}</a> ({}, {})</li>
"#,
                html(text(&p["web"])),
                html(&titel_kopf(text(&p["name"]))),
                html(text(&p["reference"])),
                html(text(&p["paper_type"]))
            )
        })
        .collect();
    let zusammen = json!({
        "abgerufen_am": o["abgerufen_am"],
        "created_since": o["created_since"],
        "seiten_geladen": o["seiten_geladen"],
        "papiere_geladen": o["papiere_geladen"],
        "papiere_relevant": o["papiere_relevant"],
        "papiere_zugeordnet": o["papiere_zugeordnet"],
        "relevant_ohne_zuordnung": o["relevant_ohne_zuordnung"].as_array().map_or(0, Vec::len),
        "treffer": daten,
    });
    Ok((treffer, liste, zusammen))
}

fn optionen(werte: impl Iterator<Item = (String, String)>, gewaehlt: &str) -> String {
    werte
        .map(|(v, t)| {
            format!(
                r#"<option value="{v}"{}>{t}</option>"#,
                if v == gewaehlt { " selected" } else { "" }
            )
        })
        .collect()
}

/// Schreibt `out/index.html`, `out/data.json` und `out/zertifikate/` und gibt jede Datei mit
/// ihrer Größe zurück.
pub fn bauen(
    results_dir: &Path,
    lean_dir: &Path,
    fixtures_dir: &Path,
    out: &Path,
    domain: &str,
) -> Result<Vec<(PathBuf, usize)>> {
    let bericht = json_lesen(&results_dir.join("muenchen_report.json"))?;
    let oparl_json = json_lesen(&results_dir.join("muenchen_oparl_live.json"))?;
    let register = Register::laden(&fixtures_dir.join("muenchen_audit_verifiziert.json"))?;
    let lean = LeanMuenchen::laden(lean_dir)?;

    let kontext = Kontext {
        befunde: bericht["befunde"]
            .as_array()
            .context("Bericht: befunde fehlt")?
            .iter()
            .map(|b| (text(&b["id"]), b))
            .collect(),
        lean: &lean,
    };
    // Schwerstes Urteil zuerst, sonst in Registerreihenfolge.
    let mut eintraege: Vec<&Eintrag> = register.eintraege.iter().collect();
    eintraege.sort_by_key(|e| e.urteil);
    let karten = eintraege
        .iter()
        .map(|e| kontext.karte(e))
        .collect::<Result<Vec<_>>>()?
        .join("\n");

    let fundstellen: Vec<&Fundstelle> = register
        .eintraege
        .iter()
        .flat_map(|e| &e.fundstellen)
        .collect();
    let bestaetigt: usize = register
        .eintraege
        .iter()
        .filter(|e| e.live_bestaetigt)
        .map(|e| e.fundstellen.len())
        .sum();
    let je_urteil = |u: Urteil| fundstellen.iter().filter(|f| f.urteil == u).count();
    let seiten_mit = |u: Urteil| {
        register
            .eintraege
            .iter()
            .filter(|e| e.fundstellen.iter().any(|f| f.urteil == u))
            .count()
    };
    let fremd_satzungen: BTreeSet<&str> = kontext
        .befunde
        .values()
        .filter(|b| fremd(b))
        .map(|b| text(&b["satzung_nr"]))
        .collect();
    let seiten_fehlalarm = register
        .eintraege
        .iter()
        .filter(|e| {
            kontext.seite_fremd(e) || e.fundstellen.iter().any(|f| f.urteil == Urteil::Fehlalarm)
        })
        .count();

    let tracker_eintraege: Vec<&Eintrag> = register
        .eintraege
        .iter()
        .filter(|e| e.urteil == Urteil::EchterFehler)
        .collect();
    let ft_seiten = |m: Meldestatus| {
        tracker_eintraege
            .iter()
            .filter(|e| e.meldestatus == m)
            .count()
    };
    let ft_fundstellen = |m: Meldestatus| -> usize {
        tracker_eintraege
            .iter()
            .filter(|e| e.meldestatus == m)
            .map(|e| {
                e.fundstellen
                    .iter()
                    .filter(|f| f.urteil == Urteil::EchterFehler)
                    .count()
            })
            .sum()
    };
    let fixtracker_daten = json!({
        "satzungen": tracker_eintraege.len(),
        "fundstellen": je_urteil(Urteil::EchterFehler),
        "nach_status": {
            "bestaetigt": ft_seiten(Meldestatus::Bestaetigt),
            "gemeldet": ft_seiten(Meldestatus::Gemeldet),
            "im_stadtrat": ft_seiten(Meldestatus::ImStadtrat),
            "behoben": ft_seiten(Meldestatus::Behoben),
        },
        "fundstellen_nach_status": {
            "bestaetigt": ft_fundstellen(Meldestatus::Bestaetigt),
            "gemeldet": ft_fundstellen(Meldestatus::Gemeldet),
            "im_stadtrat": ft_fundstellen(Meldestatus::ImStadtrat),
            "behoben": ft_fundstellen(Meldestatus::Behoben),
        },
    });

    let (graph_html, graph_daten, explorer_daten) = graph(&bericht, &register, &kontext)?;
    let fluss = fluss_daten(&bericht, &register);
    let buehne = buehne_daten(&register, &kontext)?;
    let (oparl_treffer, oparl_liste, oparl_daten) = oparl(&oparl_json)?;
    let gitter_zeilen = zwst::gitter().len();
    let stand = register.stand.clone();
    let jahr_stand: u64 = stand
        .get(..4)
        .and_then(|j| j.parse().ok())
        .context("Register: stand ohne Jahr")?;

    let k = json!({
        "satzungen": bericht["muenchen"]["dateien"],
        "bayern_gesetze": bericht["bayern"]["gesetze"],
        "bund_gesetze": bericht["bund"]["dokumente"],
        "pruefung_ms": bericht["zeiten"]["gesamt_ms"],
        "verweise": bericht["verweise"]["gesamt"],
        "befunde": bericht["befunde_statistik"]["gesamt"],
        "hoch_plausibel": bericht["befunde_statistik"]["hoch_plausibel"],
        "register_seiten": register.eintraege.len(),
        "register_fundstellen": fundstellen.len(),
        "live_bestaetigt": bestaetigt,
        "fundstellen_nach_urteil": {
            "echter_fehler": je_urteil(Urteil::EchterFehler),
            "gegenbeleg": je_urteil(Urteil::Gegenbeleg),
            "fehlalarm": je_urteil(Urteil::Fehlalarm),
        },
        "fremde_erlassbehoerde": fremd_satzungen,
    });
    let register_daten: Vec<Value> = register
        .eintraege
        .iter()
        .map(|e| -> Result<Value> {
            let mut v = serde_json::to_value(e)?;
            for (i, f) in e.fundstellen.iter().enumerate() {
                let b = kontext.befund(&f.befund_id)?;
                let (name, _) = kontext.zertifikat(b)?;
                v["fundstellen"][i]["scan"] = json!({
                    "status": b["status"],
                    "konfidenz": b["konfidenz"],
                    "kategorie": b["kategorie"],
                    "source_sha256": b["source_sha256"],
                    "byte_span": b["byte_span"],
                    "fundtext": b["fundtext"],
                    "lean_modul": b["lean_modul"],
                    "zertifikat": format!("zertifikate/{name}"),
                });
            }
            Ok(v)
        })
        .collect::<Result<_>>()?;
    let zwst_daten = json!({
        "gitter_zeilen": gitter_zeilen,
        "selbsttest": LEAN_BEISPIELE,
    });
    let daten = json!({
        "schema": "leanrecht.muenchen.site/1",
        "stand": stand,
        "kennzahlen": k,
        "lean": {
            "saetze": lean.saetze(),
            "kernel": lean.kernel,
            "zweitwohnungsteuer": lean.zwst,
            "zertifikate": lean.zertifikate,
            "zertifikat_dateien": lean.zertifikat_dateien,
            "sorry": lean.sorry,
            "native_decide": lean.native,
            "axiome": lean.axiome,
        },
        "register": register_daten,
        "fixtracker": fixtracker_daten,
        "graph": graph_daten,
        "oparl": oparl_daten,
        "zweitwohnungsteuer": zwst_daten,
    });
    let seiten_daten = json!({
        "zwst": zwst_daten,
        "fluss": fluss,
        "explorer": explorer_daten,
        "buehne": buehne,
    });

    let pruef_s = zahl(&bericht["zeiten"]["gesamt_ms"]) as f64 / 1000.0;
    let ersetzungen: Vec<(&str, String)> = vec![
        ("STIL", stil().to_string()),
        ("DOMAIN", html(domain)),
        ("STAND", datum_de(&stand)),
        ("SATZUNGEN", tausender(zahl(&k["satzungen"]))),
        ("BAYERN", tausender(zahl(&k["bayern_gesetze"]))),
        ("BUND", tausender(zahl(&k["bund_gesetze"]))),
        ("SCAN_S", dezimal(pruef_s, 1)),
        ("SAETZE", tausender(lean.saetze() as u64)),
        ("SAETZE_ZWST", lean.zwst.to_string()),
        ("SAETZE_ZERT", lean.zertifikate.to_string()),
        ("SAETZE_KERNEL", lean.kernel.to_string()),
        ("ZERT_DATEIEN", lean.zertifikat_dateien.to_string()),
        ("SORRY", lean.sorry.to_string()),
        ("NATIVE", lean.native.to_string()),
        ("AXIOME", lean.axiome.to_string()),
        ("SEITEN", register.eintraege.len().to_string()),
        ("FUNDSTELLEN", fundstellen.len().to_string()),
        ("BESTAETIGT", bestaetigt.to_string()),
        ("ECHT", je_urteil(Urteil::EchterFehler).to_string()),
        ("GEGENBELEG", je_urteil(Urteil::Gegenbeleg).to_string()),
        ("FEHLALARM", je_urteil(Urteil::Fehlalarm).to_string()),
        ("SEITEN_ECHT", seiten_mit(Urteil::EchterFehler).to_string()),
        (
            "SEITEN_GEGENBELEG",
            seiten_mit(Urteil::Gegenbeleg).to_string(),
        ),
        ("SEITEN_FEHLALARM", seiten_fehlalarm.to_string()),
        ("TRACKER_SATZUNGEN", tracker_eintraege.len().to_string()),
        (
            "FT_BESTAETIGT",
            ft_seiten(Meldestatus::Bestaetigt).to_string(),
        ),
        (
            "FT_BESTAETIGT_F",
            ft_fundstellen(Meldestatus::Bestaetigt).to_string(),
        ),
        ("FT_GEMELDET", ft_seiten(Meldestatus::Gemeldet).to_string()),
        (
            "FT_IM_STADTRAT",
            ft_seiten(Meldestatus::ImStadtrat).to_string(),
        ),
        ("FT_BEHOBEN", ft_seiten(Meldestatus::Behoben).to_string()),
        ("FREMD", fremd_satzungen.len().to_string()),
        ("VERWEISE", tausender(zahl(&k["verweise"]))),
        ("BEFUNDE", tausender(zahl(&k["befunde"]))),
        ("HOCH", zahl(&k["hoch_plausibel"]).to_string()),
        ("KARTEN", karten),
        ("GITTER", tausender(gitter_zeilen as u64)),
        (
            "JAHR_OPTIONEN",
            optionen(
                (2006..=jahr_stand).rev().map(|j| {
                    (
                        j.to_string(),
                        format!("{j} · {} %", zwst::steuersatz_prozent(j)),
                    )
                }),
                &jahr_stand.to_string(),
            ),
        ),
        (
            "MONAT_OPTIONEN",
            optionen(
                MONATE
                    .iter()
                    .enumerate()
                    .map(|(i, m)| ((i + 1).to_string(), m.to_string())),
                "",
            ),
        ),
        ("GRAPH", graph_html),
        ("OPARL_DATUM", datum_de(text(&oparl_json["abgerufen_am"]))),
        ("OPARL_SEIT", datum_de(text(&oparl_json["created_since"]))),
        (
            "OPARL_SEITEN",
            zahl(&oparl_json["seiten_geladen"]).to_string(),
        ),
        (
            "OPARL_PAPIERE",
            tausender(zahl(&oparl_json["papiere_geladen"])),
        ),
        (
            "OPARL_RELEVANT",
            zahl(&oparl_json["papiere_relevant"]).to_string(),
        ),
        (
            "OPARL_ZUGEORDNET",
            zahl(&oparl_json["papiere_zugeordnet"]).to_string(),
        ),
        (
            "OPARL_OHNE",
            oparl_daten["relevant_ohne_zuordnung"].to_string(),
        ),
        ("OPARL_TREFFER", oparl_treffer),
        ("OPARL_LISTE", oparl_liste),
        (
            "DATEN",
            serde_json::to_string(&seiten_daten)?.replace('<', "\\u003c"),
        ),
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
        serde_json::to_string_pretty(&daten)?.as_bytes(),
    )?;
    let zdir = out.join("zertifikate");
    neu_anlegen(&zdir)?;
    for (name, (pfad, _)) in &lean.dateien {
        let inhalt = std::fs::read(pfad).with_context(|| format!("{}", pfad.display()))?;
        schreiben(zdir.join(name), &inhalt)?;
    }
    Ok(dateien)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wurzel() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn datum_und_titel() {
        assert_eq!(datum_de("2026-12-14"), "14.12.2026");
        assert_eq!(datum_de("2026-10-28T06:40:18+01:00"), "28.10.2026");
        assert_eq!(titel_kopf("A\nB\n\nC"), "A B");
        assert_eq!(
            zitat_html("a < b Gesetz c", "Gesetz"),
            "a &lt; b <mark>Gesetz</mark> c"
        );
    }

    /// Die Seite entsteht nur aus versionierten Dateien und enthält jede Register-Fundstelle mit
    /// Live-Link, SHA-256 und Zertifikat.
    #[test]
    fn seite_aus_versionierten_dateien() {
        let w = wurzel();
        let out =
            std::env::temp_dir().join(format!("leanrecht-muenchen-site-{}", std::process::id()));
        let dateien = bauen(
            &w.join("results"),
            &w.join("lean"),
            &w.join("fixtures"),
            &out,
            "leanrecht.de",
        )
        .unwrap();
        let seite = std::fs::read_to_string(out.join("index.html")).unwrap();
        let daten: Value =
            serde_json::from_str(&std::fs::read_to_string(out.join("data.json")).unwrap()).unwrap();
        let register =
            Register::laden(&w.join("fixtures/muenchen_audit_verifiziert.json")).unwrap();
        assert!(!seite.contains("{{"), "Platzhalter übrig");
        assert!(seite.contains(r#"href="../""#), "Rücklink zur Bundesseite");
        assert!(
            !seite.contains("<link rel=\"stylesheet\""),
            "kein externes CSS"
        );
        assert!(!seite.contains("<script src"), "kein externes Skript");
        for e in &register.eintraege {
            assert!(
                seite.contains(&format!(r#"id="nr-{}""#, e.nr)),
                "Karte {}",
                e.nr
            );
            assert!(seite.contains(&html(&e.live_url)), "Live-Link {}", e.nr);
        }
        let n_karten = seite.matches(r#"<details class="fall""#).count();
        assert_eq!(n_karten, register.eintraege.len());
        let n_befunde = seite.matches(r#"<div class="befund">"#).count();
        assert_eq!(n_befunde, register.fundstellen().count());
        for f in daten["register"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|e| e["fundstellen"].as_array().unwrap())
        {
            let sha = f["scan"]["source_sha256"].as_str().unwrap();
            assert_eq!(sha.len(), 64);
            assert!(seite.contains(sha));
            let z = f["scan"]["zertifikat"].as_str().unwrap();
            assert!(out.join(z).exists(), "{z}");
            assert!(seite.contains(&format!(r#"href="{z}""#)));
        }
        // Nr. 580: Jahrgangsnotiz und zwei Urteile; A10/A18: fremde Erlassbehörde.
        assert!(seite.contains(r#"id="nr-580" data-urteile="echter_fehler gegenbeleg""#));
        assert!(seite.contains("Jahrgänge und Übergang"));
        assert!(seite.contains(r#"id="nr-A10" data-urteile="gegenbeleg" data-fremd="1""#));
        assert!(seite.contains("Regierung von Oberbayern"));
        assert!(seite.contains("Zielklarstellung"));
        // Graph, OParl, Rechner.
        for g in [
            "BayGO",
            "BayKAG",
            "BayBO",
            "LStVG",
            "BayEUG",
            "BayNatSchG",
            "BayStrWG",
            "BayVwVfG",
            "BayKG",
            "BauGB",
            "OWiG",
            "BGB",
            "SGB",
            "AO",
        ] {
            assert!(seite.contains(&format!("<b>{g}</b>")), "Graph: {g}");
        }
        assert!(seite.contains("https://risi.muenchen.de/risi/sitzungsvorlage/detail/9954581"));
        assert!(seite.contains("https://risi.muenchen.de/risi/sitzungsvorlage/detail/9875281"));
        assert!(seite.contains("§ 2 RDG"));
        assert!(seite.contains("§§ 2, 5 StBerG"));
        assert!(seite.contains("München Fix-Tracker"));
        assert!(seite.contains("id=\"b-svg\""));
        assert!(seite.contains("id=\"fluss-svg\""));
        assert!(seite.contains("id=\"gesetz-detail\""));
        assert_eq!(daten["fixtracker"]["satzungen"], 14);
        assert_eq!(daten["fixtracker"]["fundstellen"], 21);
        assert_eq!(daten["fixtracker"]["nach_status"]["bestaetigt"], 14);
        assert_eq!(daten["fixtracker"]["nach_status"]["gemeldet"], 0);
        assert_eq!(daten["fixtracker"]["nach_status"]["im_stadtrat"], 0);
        assert_eq!(daten["fixtracker"]["nach_status"]["behoben"], 0);
        assert!(seite.contains("/* ZWST-KERN-ANFANG */"));
        assert_eq!(daten["zweitwohnungsteuer"]["gitter_zeilen"], 1512);
        assert!(out.join("zertifikate/Zweitwohnungsteuer.lean").exists());
        assert_eq!(
            dateien
                .iter()
                .filter(|(p, _)| p.starts_with(out.join("zertifikate")))
                .count(),
            daten["lean"]["zertifikat_dateien"].as_u64().unwrap() as usize + 2
        );
        assert_eq!(daten["lean"]["sorry"], 0);
        assert_eq!(daten["lean"]["native_decide"], 0);
        assert_eq!(daten["lean"]["axiome"], 0);
        // Zweiter Bau: Byte für Byte gleich.
        let erst: Vec<(PathBuf, Vec<u8>)> = dateien
            .iter()
            .map(|(p, _)| (p.clone(), std::fs::read(p).unwrap()))
            .collect();
        bauen(
            &w.join("results"),
            &w.join("lean"),
            &w.join("fixtures"),
            &out,
            "leanrecht.de",
        )
        .unwrap();
        for (p, inhalt) in erst {
            assert_eq!(std::fs::read(&p).unwrap(), inhalt, "{}", p.display());
        }
        std::fs::remove_dir_all(&out).unwrap();
    }

    /// Jeder Lean-Name, den der Rechner nennt, und jeder Satz der Selbsttest-Liste steht so in
    /// Zweitwohnungsteuer.lean.
    #[test]
    fn zitierte_lean_namen_existieren() {
        let lean = std::fs::read_to_string(
            wurzel().join("lean/LeanRecht/Muenchen/Zweitwohnungsteuer.lean"),
        )
        .unwrap();
        let genannt = [
            "bemessung_abgerundet",
            "steuersatzProzent",
            "jahressteuer_exakt",
            "vg_muenchen_folgemonat",
            "monate_2006",
            "paragraph11_beispiel",
            "ohne_antrag_volle_steuer",
            "keine_steuer_bis_grenze",
            "festgesetzt_hoechstens_drittel",
            "volle_steuer_ab",
            "gleitender_einstieg",
            "gitter_bitgleich",
        ];
        for n in genannt {
            assert!(VORLAGE.contains(n), "Vorlage nennt {n} nicht");
        }
        for n in genannt
            .into_iter()
            .chain(LEAN_BEISPIELE.iter().map(|b| b.satz))
        {
            let def = Regex::new(&format!(r"(?m)^(theorem|def) {n}\b")).unwrap();
            assert!(def.is_match(&lean), "{n} fehlt in Zweitwohnungsteuer.lean");
        }
    }

    /// Der JavaScript-Kern des Rechners gegen alle 1 512 Lean-Gitterzeilen, die Lean-Beispiele
    /// und Zufallsfälle mit Wegfall-Monat, gerechnet von Rust.
    #[test]
    fn zwst_javascript_wie_lean_und_rust() {
        let a = VORLAGE.find("/* ZWST-KERN-ANFANG */").unwrap();
        let e = VORLAGE.find("/* ZWST-KERN-ENDE */").unwrap();
        let kern = &VORLAGE[a..e];
        let mut faelle: Vec<Value> = zwst::gitter()
            .iter()
            .map(|z| {
                let eintritt = (z[6] > 0).then(|| [z[6] / 100, z[6] % 100]);
                json!({
                    "x": {"jahr": z[0], "art": z[1], "miete": z[2], "gemeinsam": z[3] == 1,
                          "einkuenfte": z[4], "antrag": z[5] == 1, "eintritt": eintritt, "wegfall": null},
                    "soll": {"b": z[7], "s": z[8], "mo": z[9], "t": z[10], "f": z[11]},
                })
            })
            .collect();
        for b in LEAN_BEISPIELE {
            faelle.push(json!({
                "x": {"jahr": b.jahr, "art": b.art, "miete": b.miete, "gemeinsam": b.gemeinsam,
                      "einkuenfte": b.einkuenfte, "antrag": b.antrag,
                      "eintritt": b.eintritt.map(|(m, t)| [m, t]), "wegfall": b.wegfall},
                "soll": {"f": b.viertelcent},
            }));
        }
        let mut x: u64 = 0x2545_f491_4f6c_dd1d;
        let mut zufall = |n: u64| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x % n
        };
        for _ in 0..20_000 {
            let jahr = 2006 + zufall(25);
            let art = zwst::Mietart::ALLE[zufall(3) as usize];
            let miete = zufall(100_000_000);
            let gemeinsam = zufall(2) == 0;
            let einkuenfte = zufall(20_000_000);
            let antrag = zufall(4) != 0;
            let eintritt = (zufall(2) == 0).then(|| (1 + zufall(12), 1 + zufall(31)));
            let wegfall = (zufall(3) == 0).then(|| 1 + zufall(12));
            let f = zwst::steuer_viertelcent(
                jahr, art, miete, gemeinsam, einkuenfte, antrag, eintritt, wegfall,
            );
            faelle.push(json!({
                "x": {"jahr": jahr, "art": art.code(), "miete": miete, "gemeinsam": gemeinsam,
                      "einkuenfte": einkuenfte, "antrag": antrag,
                      "eintritt": eintritt.map(|(m, t)| [m, t]), "wegfall": wegfall},
                "soll": {"mo": zwst::monate(jahr, eintritt, wegfall), "f": f},
            }));
        }
        let pruefer = r#"
const fs = require("fs");
const faelle = JSON.parse(fs.readFileSync(0, "utf8"));
const fehler = [];
for (const f of faelle) {
  const r = ZK.rechnen(f.x);
  for (const k of Object.keys(f.soll)) if (r[k] !== f.soll[k]) { fehler.push({ fall: f, ist: r }); break; }
}
process.stdout.write(JSON.stringify({ geprueft: faelle.length, fehler: fehler.length, beispiele: fehler.slice(0, 5) }));
"#;
        let dir = std::env::temp_dir().join(format!("leanrecht-zwst-js-{}", std::process::id()));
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
                "node fehlt in CI: ZwSt-JS-Abgleich nicht möglich"
            );
            eprintln!("node nicht gefunden: ZwSt-JS-Test übersprungen");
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
