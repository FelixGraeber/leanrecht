//! DIP watcher: the most recent Gesetzentwürfe of the Bundestag, live from the DIP API
//! (`drucksache-text`), compiled through [`hdr`] and checked by [`cilint`] against every federal
//! law, forward and reverse.
//!
//! Per bill the report states what the parser recognised, which commands it could not model,
//! which existing broken citations the bill repairs and which it would introduce. A command that
//! cannot be executed against today's GII text ("Befehl nicht ausführbar") is reported separately
//! from broken citations: it may mean a wrong amending command, but also that GII lags behind
//! the Bundesgesetzblatt or that the bill builds on another pending bill.

use crate::cilint::{self, EntwurfInfo, Fehler, Richtung};
use crate::fetch;
use crate::gii::{clean_ws, sha256_hex};
use crate::hdr::{self, ArtikelArt};
use crate::patch::PatchOp;
use crate::sanctions::Korpus;
use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

pub const DIP_API: &str = "https://search.dip.bundestag.de/api/v1";

/// Public API key the Bundestag publishes for the DIP API (documented as valid until May 2027).
/// `DIP_API_KEY` overrides it; a personal key is requested from the Bundestag's
/// parliamentary documentation.
pub const OEFFENTLICHER_API_KEY: &str = "R2BZaee.DjdCyihKZMf8AOjtScubP2EVydegzjmBIQ";

/// One Drucksache as the DIP API returns it (text kept out of the report).
#[derive(Debug, Clone, Serialize)]
pub struct DipDokument {
    pub id: String,
    pub dokumentnummer: String,
    pub datum: String,
    pub titel: String,
    pub urheber: Vec<String>,
    pub pdf_url: Option<String>,
    /// MD5 of the PDF as DIP reports it.
    pub pdf_hash: Option<String>,
    pub aktualisiert: Option<String>,
    #[serde(skip)]
    pub text: String,
}

impl DipDokument {
    pub fn aus_json(v: &Value) -> Option<Self> {
        let s = |k: &str| v[k].as_str().map(str::to_string);
        let urheber = v["urheber"]
            .as_array()
            .map(|us| {
                us.iter()
                    .filter_map(|u| {
                        u["titel"]
                            .as_str()
                            .or_else(|| u["bezeichnung"].as_str())
                            .map(str::to_string)
                    })
                    .collect()
            })
            .unwrap_or_default();
        Some(Self {
            id: v["id"]
                .as_str()
                .map(str::to_string)
                .or_else(|| v["id"].as_u64().map(|n| n.to_string()))?,
            dokumentnummer: s("dokumentnummer")?,
            datum: s("datum").unwrap_or_default(),
            titel: s("titel").unwrap_or_default(),
            urheber,
            pdf_url: v["fundstelle"]["pdf_url"].as_str().map(str::to_string),
            pdf_hash: s("pdf_hash"),
            aktualisiert: s("aktualisiert"),
            text: s("text").unwrap_or_default(),
        })
    }

    /// "21/9617" → "21_9617" (cache file stem).
    pub fn dateiname(&self) -> String {
        self.dokumentnummer
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect()
    }

    pub fn dip_url(&self) -> String {
        format!("{DIP_API}/drucksache-text/{}", self.id)
    }
}

/// Numeric sort key of "21/9617".
fn nummer_schluessel(nr: &str) -> (u32, u32) {
    let mut p = nr.split('/').map(|x| x.trim().parse::<u32>().unwrap_or(0));
    (p.next().unwrap_or(0), p.next().unwrap_or(0))
}

/// Newest first: by date, then by Drucksache number.
pub fn sortieren(ds: &mut [DipDokument]) {
    ds.sort_by(|a, b| {
        b.datum.cmp(&a.datum).then_with(|| {
            nummer_schluessel(&b.dokumentnummer).cmp(&nummer_schluessel(&a.dokumentnummer))
        })
    });
}

/// The API pages newest-first by date. Once `limit` documents are known, a page whose oldest
/// date lies before the limit-th newest date cannot contribute any more.
pub fn genug(daten: &[String], seite_min: Option<&str>, limit: usize) -> bool {
    if daten.len() < limit || limit == 0 {
        return limit == 0;
    }
    let mut d: Vec<&String> = daten.iter().collect();
    d.sort_by(|a, b| b.cmp(a));
    seite_min.is_some_and(|m| m < d[limit - 1].as_str())
}

#[derive(Debug, Clone)]
pub struct AbrufOptionen {
    pub limit: usize,
    pub wahlperiode: u32,
    pub cache_dir: PathBuf,
    pub offline: bool,
    pub max_seiten: usize,
    pub api_key: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AbrufInfo {
    pub modus: &'static str,
    /// Query without the key.
    pub url: String,
    pub schluessel: &'static str,
    pub seiten: usize,
    pub treffer_gesamt: Option<u64>,
    pub dokumente_geladen: usize,
    pub abgerufen_unix: u64,
    pub dauer_ms: u128,
}

fn jetzt_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// GET returning JSON; retries transport errors, 429 and 5xx with exponential backoff.
fn json_holen(c: &reqwest::blocking::Client, url: &str, key: &str, retries: u32) -> Result<Value> {
    let mut warte = Duration::from_millis(800);
    let mut letzter = String::new();
    for versuch in 0..=retries {
        if versuch > 0 {
            std::thread::sleep(warte);
            warte = (warte * 2).min(Duration::from_secs(30));
        }
        match c
            .get(url)
            .header("Authorization", format!("ApiKey {key}"))
            .header("Accept", "application/json")
            .send()
        {
            Ok(r) if r.status().is_success() => {
                let mut buf = Vec::new();
                r.take(256 * 1024 * 1024).read_to_end(&mut buf)?;
                return serde_json::from_slice(&buf).context("DIP-Antwort ist kein JSON");
            }
            Ok(r) => {
                let s = r.status();
                letzter = format!("HTTP {s}");
                if !(s.as_u16() == 429 || s.is_server_error()) {
                    break;
                }
            }
            Err(e) => letzter = format!("{e}"),
        }
    }
    bail!("DIP {url}: {letzter}")
}

/// Loads the newest Gesetzentwürfe (live, caching every raw document), or from the cache.
pub fn abrufen(o: &AbrufOptionen) -> Result<(Vec<DipDokument>, AbrufInfo)> {
    let t = Instant::now();
    let basis = format!(
        "{DIP_API}/drucksache-text?f.drucksachetyp=Gesetzentwurf&f.wahlperiode={}&f.zuordnung=BT&format=json",
        o.wahlperiode
    );
    if o.offline {
        let mut ds = Vec::new();
        for e in std::fs::read_dir(&o.cache_dir)
            .with_context(|| format!("Cache {} fehlt", o.cache_dir.display()))?
        {
            let p = e?.path();
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if !name.ends_with(".json") || name == "abruf.json" {
                continue;
            }
            let v: Value = serde_json::from_str(&std::fs::read_to_string(&p)?)?;
            if let Some(d) = DipDokument::aus_json(&v)
                && v["wahlperiode"]
                    .as_u64()
                    .is_none_or(|w| w == u64::from(o.wahlperiode))
            {
                ds.push(d);
            }
        }
        sortieren(&mut ds);
        ds.truncate(o.limit);
        let n = ds.len();
        return Ok((
            ds,
            AbrufInfo {
                modus: "cache",
                url: basis,
                schluessel: "keiner",
                seiten: 0,
                treffer_gesamt: None,
                dokumente_geladen: n,
                abgerufen_unix: jetzt_unix(),
                dauer_ms: t.elapsed().as_millis(),
            },
        ));
    }
    let (key, quelle) = match &o.api_key {
        Some(k) if !k.trim().is_empty() => (k.trim().to_string(), "DIP_API_KEY"),
        _ => (OEFFENTLICHER_API_KEY.to_string(), "oeffentlich"),
    };
    let c = fetch::client()?;
    let mut roh: BTreeMap<String, Value> = BTreeMap::new();
    let mut ds: Vec<DipDokument> = Vec::new();
    let mut cursor: Option<String> = None;
    let mut seiten = 0;
    let mut treffer = None;
    while seiten < o.max_seiten {
        let url = match &cursor {
            Some(c) => format!("{basis}&cursor={}", url_kodieren(c)),
            None => basis.clone(),
        };
        let v = json_holen(&c, &url, &key, 4)?;
        seiten += 1;
        treffer = v["numFound"].as_u64().or(treffer);
        let docs = v["documents"].as_array().cloned().unwrap_or_default();
        let mut seite_min: Option<String> = None;
        for d in &docs {
            if let Some(x) = DipDokument::aus_json(d) {
                if seite_min.as_ref().is_none_or(|m| x.datum < *m) {
                    seite_min = Some(x.datum.clone());
                }
                if roh.insert(x.dokumentnummer.clone(), d.clone()).is_none() {
                    ds.push(x);
                }
            }
        }
        let daten: Vec<String> = ds.iter().map(|d| d.datum.clone()).collect();
        let neu = v["cursor"].as_str().map(str::to_string);
        if docs.is_empty()
            || neu.is_none()
            || neu == cursor
            || genug(&daten, seite_min.as_deref(), o.limit)
        {
            break;
        }
        cursor = neu;
    }
    sortieren(&mut ds);
    ds.truncate(o.limit);
    for d in &ds {
        let v = &roh[&d.dokumentnummer];
        fetch::atomar_schreiben(
            &o.cache_dir.join(format!("{}.json", d.dateiname())),
            serde_json::to_string_pretty(v)?.as_bytes(),
        )?;
    }
    let info = AbrufInfo {
        modus: "live",
        url: basis,
        schluessel: quelle,
        seiten,
        treffer_gesamt: treffer,
        dokumente_geladen: ds.len(),
        abgerufen_unix: jetzt_unix(),
        dauer_ms: t.elapsed().as_millis(),
    };
    fetch::atomar_schreiben(
        &o.cache_dir.join("abruf.json"),
        serde_json::to_string_pretty(&info)?.as_bytes(),
    )?;
    Ok((ds, info))
}

fn url_kodieren(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Legislative text
// ---------------------------------------------------------------------------------------------

static START: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"Der Bundestag hat[^:;]{0,200}?folgende[n]? Gesetz[^:]{0,200}?beschlossen[^:]{0,160}:",
    )
    .unwrap()
});
static ARTIKEL_KOPF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^Artikel \d+[a-z]?\s*$").unwrap());
static ANLAGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^Anlage \d+$").unwrap());
static SEITENKOPF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:Drucksache \d+/\d+|Deutscher Bundestag – \d+\. Wahlperiode) – (\d+) – (?:Drucksache \d+/\d+|Deutscher Bundestag – \d+\. Wahlperiode)$",
    )
    .unwrap()
});

/// PDF text layer quirks of DIP: the opening quote of a block lands after its first label
/// ("(2) „ Das …", "§ 30„") and a closing quote may touch the next word ("“durch").
static ZITAT_VERSETZT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(§ \d+[a-z]*|Artikel \d+[a-z]*|\(\d+[a-z]?\)|\d+[a-z]{0,2}\.|[a-z]{1,3}\))\s*„\s*",
    )
    .unwrap()
});
static ZITAT_ENDE_KLEBT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"“([A-Za-zÄÖÜäöüß])").unwrap());

pub fn zeile_normalisieren(z: &str) -> String {
    let z = ZITAT_VERSETZT.replace(z, "„$1 ");
    ZITAT_ENDE_KLEBT
        .replace_all(z.trim_end(), "“ $1")
        .to_string()
}

/// The enacting text: from the enacting formula (or the first "Artikel 1") up to the
/// Begründung, the signature line or the EU act list; cover-letter remnants removed.
pub fn gesetzestext(text: &str) -> Option<String> {
    let start = match START.find(text) {
        Some(m) => m.end(),
        None => ARTIKEL_KOPF.find(text)?.start(),
    };
    let mut zeilen = Vec::new();
    for z in text[start..].lines() {
        let t = z.trim();
        if t == "Begründung" || t.starts_with("Berlin, den ") || t == "EU-Rechtsakte:" {
            break;
        }
        if ANLAGE.is_match(t) {
            continue;
        }
        if let Some(c) = SEITENKOPF.captures(t) {
            zeilen.push(format!("– {} –", &c[1]));
            continue;
        }
        zeilen.push(zeile_normalisieren(t));
    }
    while zeilen.last().is_some_and(|z| z.is_empty()) {
        zeilen.pop();
    }
    let mut out = zeilen.join("\n").trim().to_string();
    if out.is_empty() {
        return None;
    }
    // Einzelnovelle without article heads: one implicit amending article.
    if !ARTIKEL_KOPF.is_match(&out) {
        out = format!("Artikel 1\nÄnderung\n{out}");
    }
    Some(out + "\n")
}

/// HdR fixture with provenance header, as `hdr::kompiliere` reads it.
pub fn fixture(d: &DipDokument, gesetz: &str) -> String {
    let mut s = String::from(
        "# leanrecht HdR-Fixture aus der DIP-API (Volltext, nicht von Hand bearbeitet)\n",
    );
    s.push_str(&format!("# Drucksache: BT-Drs. {}\n", d.dokumentnummer));
    s.push_str(&format!("# Titel: {}\n", clean_ws(&d.titel)));
    s.push_str(&format!("# Quelle: {}\n", d.dip_url()));
    s.push_str(&format!(
        "# Quelle-SHA256: {}\n",
        sha256_hex(d.text.as_bytes())
    ));
    if let Some(a) = &d.aktualisiert {
        s.push_str(&format!("# Abgerufen: {}\n", a.get(..10).unwrap_or(a)));
    }
    if let Some(p) = &d.pdf_url {
        s.push_str(&format!("# PDF: {p}\n"));
    }
    if let Some(h) = &d.pdf_hash {
        s.push_str(&format!("# PDF-MD5 (DIP): {h}\n"));
    }
    s.push('\n');
    s.push_str(gesetz);
    s
}

// ---------------------------------------------------------------------------------------------
// Check
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DipStatus {
    Bestanden,
    WarnungFehler,
    TeilweiseUnentscheidbar,
    KeinAenderungsgesetz,
}

pub fn status_bestimmen(
    aenderungsartikel: usize,
    befehle: usize,
    neu: usize,
    unentscheidbar: usize,
    nicht_unterstuetzt: usize,
) -> DipStatus {
    if aenderungsartikel == 0 || befehle == 0 {
        DipStatus::KeinAenderungsgesetz
    } else if neu > 0 {
        DipStatus::WarnungFehler
    } else if unentscheidbar > 0 || nicht_unterstuetzt > 0 {
        DipStatus::TeilweiseUnentscheidbar
    } else {
        DipStatus::Bestanden
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FehlerKurz {
    /// An unsupported command of the bill touches the same unit.
    pub fraglich: bool,
    pub richtung: Richtung,
    pub stichtag: String,
    pub quelle: String,
    pub ziel: String,
    pub fundtext: String,
    pub ursache: Vec<String>,
    pub hinweis: String,
}

impl FehlerKurz {
    fn aus(f: &Fehler, b: &Beruehrt) -> Self {
        Self {
            fraglich: b.erklaert(f),
            richtung: f.richtung,
            stichtag: f.stichtag.clone(),
            quelle: f.quelle.clone(),
            ziel: f.ziel.clone(),
            fundtext: f.fundtext.clone(),
            ursache: f.ursache.clone(),
            hinweis: f.hinweis.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct NeuAufgeteilt {
    pub gesamt: usize,
    pub verweisfehler: usize,
    pub befehl_nicht_ausfuehrbar: usize,
    /// Errors at a unit that an unsupported command of the same bill also touches (or in a
    /// law with an unsupported command of unknown location): the unmodelled command may be
    /// exactly what resolves them.
    pub fraglich: usize,
    /// Errors no unsupported command can explain: the findings worth a manual check.
    pub gesichert: usize,
}

/// Units an unsupported command touches, per target law.
#[derive(Debug, Clone, Default)]
pub struct Beruehrt {
    einheiten: BTreeSet<(String, String)>,
    bereiche: Vec<(String, u32, u32)>,
    ganze_gesetze: BTreeSet<String>,
}

static R_EINZEL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:§|Art\.|Artikel) (\d+[a-z]*)").unwrap());
static R_LISTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"§§ (\d+[a-z]*(?:(?:, | und | bis )\d+[a-z]*)*)").unwrap());
static R_BEREICH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d+)[a-z]* bis (?:§ )?(\d+)[a-z]*").unwrap());

fn zahl(s: &str) -> Option<u32> {
    s.trim_end_matches(|c: char| c.is_ascii_alphabetic())
        .parse()
        .ok()
}

/// The unit a report location names ("SGB 11 § 7b Abs. 1" → "§ 7b"; "SGB 11 Inhaltsübersicht").
fn einheit_von(ort: &str) -> Option<String> {
    if ort.contains("Inhaltsübersicht") {
        return Some("Inhaltsübersicht".into());
    }
    let c = R_EINZEL.captures(ort)?;
    let praefix = if c[0].starts_with('§') { "§" } else { "Art." };
    Some(format!("{praefix} {}", &c[1]))
}

impl Beruehrt {
    pub fn aus(e: &hdr::HdrErgebnis) -> Self {
        let slug_von: BTreeMap<&str, &str> = e
            .artikel
            .iter()
            .filter_map(|a| Some((a.bezeichnung.as_str(), a.ziel_slug.as_deref()?)))
            .collect();
        let mut b = Self::default();
        for x in e.nicht_unterstuetzt() {
            let Some(slug) = slug_von.get(x.artikel.as_str()) else {
                continue;
            };
            let kopf = x.wortlaut.split('„').next().unwrap_or("");
            let text = format!("{} | {kopf}", x.kontext);
            let mut gefunden = false;
            if text.contains("Inhaltsübersicht") {
                b.einheiten
                    .insert((slug.to_string(), "Inhaltsübersicht".into()));
                gefunden = true;
            }
            for c in R_EINZEL.captures_iter(&text) {
                let praefix = if c[0].starts_with('§') { "§" } else { "Art." };
                b.einheiten
                    .insert((slug.to_string(), format!("{praefix} {}", &c[1])));
                gefunden = true;
            }
            for c in R_LISTE.captures_iter(&text) {
                for t in c[1].split([',']).flat_map(|t| t.split(" und ")) {
                    let t = t.trim();
                    if let Some((a, z)) = t.split_once(" bis ") {
                        if let (Some(a), Some(z)) = (zahl(a), zahl(z)) {
                            b.bereiche.push((slug.to_string(), a, z));
                        }
                    } else {
                        b.einheiten.insert((slug.to_string(), format!("§ {t}")));
                    }
                }
                gefunden = true;
            }
            for c in R_BEREICH.captures_iter(&text) {
                if let (Some(a), Some(z)) = (zahl(&c[1]), zahl(&c[2])) {
                    b.bereiche.push((slug.to_string(), a, z));
                }
            }
            if !gefunden {
                b.ganze_gesetze.insert(slug.to_string());
            }
        }
        b
    }

    pub fn trifft(&self, slug: &str, einheit: &str) -> bool {
        self.ganze_gesetze.contains(slug)
            || self
                .einheiten
                .contains(&(slug.to_string(), einheit.to_string()))
            || einheit.strip_prefix("§ ").and_then(zahl).is_some_and(|n| {
                self.bereiche
                    .iter()
                    .any(|(s, a, z)| s == slug && *a <= n && n <= *z)
            })
    }

    /// Whether an unsupported command may explain this error.
    pub fn erklaert(&self, f: &Fehler) -> bool {
        let quelle = einheit_von(&f.quelle);
        let ziel = einheit_von(&f.ziel);
        let ziel_slug = f.ziel_slug.as_deref().unwrap_or(&f.quelle_slug);
        match f.richtung {
            Richtung::Befehl => ziel.is_none_or(|z| self.trifft(&f.quelle_slug, &z)),
            _ => {
                quelle.is_some_and(|q| self.trifft(&f.quelle_slug, &q))
                    || ziel.is_some_and(|z| self.trifft(ziel_slug, &z))
            }
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DipErgebnis {
    pub dokumentnummer: String,
    pub dip_id: String,
    pub datum: String,
    pub titel: String,
    pub urheber: Vec<String>,
    pub fundstelle_url: Option<String>,
    pub dip_url: String,
    pub text_sha256: String,
    pub gesetzestext_zeichen: usize,
    pub erkannte_artikel: usize,
    pub aenderungsartikel: usize,
    pub zielgesetze: Vec<String>,
    pub zielgesetze_unaufgeloest: Vec<String>,
    pub erkannte_befehle: usize,
    pub nicht_unterstuetzte_befehle: usize,
    pub nicht_unterstuetzt_gruende: BTreeMap<String, usize>,
    /// Up to 40 unsupported commands: "Art. 2 Nr. 3: <wortlaut> — <grund>".
    pub nicht_unterstuetzt_beispiele: Vec<String>,
    pub behobene_bestandsfehler: usize,
    pub neu_eingefuehrte_fehler: NeuAufgeteilt,
    pub unentscheidbar: usize,
    pub stichtage: Vec<String>,
    pub status: DipStatus,
    pub neu: Vec<FehlerKurz>,
    pub behoben: Vec<FehlerKurz>,
    pub unentscheidbar_details: Vec<String>,
    pub fixture: Option<String>,
    pub dauer_ms: u128,
}

/// "Befehl nicht erkannt (Ort: § 5 Abs. 2)" → "Befehl nicht erkannt".
pub fn grund_normalisieren(g: &str) -> String {
    let g = g.split(" (Ort:").next().unwrap_or(g);
    let g = g.split(" „").next().unwrap_or(g);
    let g = g.split(" (").next().unwrap_or(g);
    g.trim().to_string()
}

const MAX_DETAILS: usize = 40;

/// Compiles and lints one bill. `fixture_pfad` is where its HdR fixture was cached, if at all.
pub fn pruefen(k: &Korpus, d: &DipDokument, fixture_pfad: Option<&Path>) -> Result<DipErgebnis> {
    let t = Instant::now();
    let text_sha = sha256_hex(d.text.as_bytes());
    let leer = |status| DipErgebnis {
        dokumentnummer: d.dokumentnummer.clone(),
        dip_id: d.id.clone(),
        datum: d.datum.clone(),
        titel: clean_ws(&d.titel),
        urheber: d.urheber.clone(),
        fundstelle_url: d.pdf_url.clone(),
        dip_url: d.dip_url(),
        text_sha256: text_sha.clone(),
        gesetzestext_zeichen: 0,
        erkannte_artikel: 0,
        aenderungsartikel: 0,
        zielgesetze: Vec::new(),
        zielgesetze_unaufgeloest: Vec::new(),
        erkannte_befehle: 0,
        nicht_unterstuetzte_befehle: 0,
        nicht_unterstuetzt_gruende: BTreeMap::new(),
        nicht_unterstuetzt_beispiele: Vec::new(),
        behobene_bestandsfehler: 0,
        neu_eingefuehrte_fehler: NeuAufgeteilt {
            gesamt: 0,
            verweisfehler: 0,
            befehl_nicht_ausfuehrbar: 0,
            fraglich: 0,
            gesichert: 0,
        },
        unentscheidbar: 0,
        stichtage: Vec::new(),
        status,
        neu: Vec::new(),
        behoben: Vec::new(),
        unentscheidbar_details: Vec::new(),
        fixture: None,
        dauer_ms: t.elapsed().as_millis(),
    };
    let Some(gesetz) = gesetzestext(&d.text) else {
        return Ok(leer(DipStatus::KeinAenderungsgesetz));
    };
    let fx = fixture(d, &gesetz);
    if let Some(p) = fixture_pfad {
        fetch::atomar_schreiben(p, fx.as_bytes())?;
    }
    let e = hdr::kompiliere(&fx, &k.registry)?;
    let aend: Vec<&hdr::HdrArtikel> = e
        .artikel
        .iter()
        .filter(|a| a.art == ArtikelArt::Aenderung)
        .collect();
    let zielgesetze: BTreeSet<String> = aend.iter().filter_map(|a| a.ziel_slug.clone()).collect();
    let unaufgeloest: BTreeSet<String> = aend
        .iter()
        .filter(|a| a.ziel_slug.is_none())
        .filter_map(|a| a.ziel_name.clone())
        .collect();
    let mut gruende: BTreeMap<String, usize> = BTreeMap::new();
    let mut beispiele = Vec::new();
    for b in e.nicht_unterstuetzt() {
        if let PatchOp::NichtUnterstuetzt { grund, .. } = &b.op {
            *gruende.entry(grund_normalisieren(grund)).or_default() += 1;
            if beispiele.len() < MAX_DETAILS {
                let w: String = b.wortlaut.chars().take(240).collect();
                beispiele.push(format!("{} {}: {w} — {grund}", b.artikel, b.gliederung));
            }
        }
    }
    let n_nicht = e.nicht_unterstuetzt().count();
    let info = EntwurfInfo {
        pfad: fixture_pfad
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| d.dip_url()),
        sha256: sha256_hex(fx.as_bytes()),
        format: "hdr-prosa",
        drucksache: format!("BT-Drs. {}", d.dokumentnummer),
        titel: Some(clean_ws(&d.titel)),
        quelle: e.gesetz.quelle.clone(),
        hinweis: e.gesetz.hinweis.clone(),
        artikel: e.gesetz.artikel.len(),
        befehle: e.befehle.len(),
        nicht_unterstuetzt: n_nicht,
    };
    let lauf = cilint::lint(k, e.gesetz.clone(), info, true);
    let b = &lauf.bericht;
    let befehl_fehler = b
        .neu_eingefuehrte_fehler
        .iter()
        .filter(|f| f.richtung == Richtung::Befehl)
        .count();
    let neu_n = b.neu_eingefuehrte_fehler.len();
    let beruehrt = Beruehrt::aus(&e);
    let mut neu: Vec<FehlerKurz> = b
        .neu_eingefuehrte_fehler
        .iter()
        .map(|f| FehlerKurz::aus(f, &beruehrt))
        .collect();
    let fraglich = neu.iter().filter(|f| f.fraglich).count();
    neu.sort_by_key(|f| f.fraglich);
    let mut r = leer(status_bestimmen(
        aend.len(),
        e.befehle.len(),
        neu_n - fraglich,
        b.unentscheidbar.len() + fraglich,
        n_nicht,
    ));
    r.gesetzestext_zeichen = gesetz.chars().count();
    r.erkannte_artikel = e.artikel.len();
    r.aenderungsartikel = aend.len();
    r.zielgesetze = zielgesetze.into_iter().collect();
    r.zielgesetze_unaufgeloest = unaufgeloest.into_iter().collect();
    r.erkannte_befehle = e.befehle.len();
    r.nicht_unterstuetzte_befehle = n_nicht;
    r.nicht_unterstuetzt_gruende = gruende;
    r.nicht_unterstuetzt_beispiele = beispiele;
    r.behobene_bestandsfehler = b.behobene_bestandsfehler.len();
    r.neu_eingefuehrte_fehler = NeuAufgeteilt {
        gesamt: neu_n,
        verweisfehler: neu_n - befehl_fehler,
        befehl_nicht_ausfuehrbar: befehl_fehler,
        fraglich,
        gesichert: neu_n - fraglich,
    };
    r.unentscheidbar = b.unentscheidbar.len();
    r.stichtage = b.stichtage.iter().map(|s| s.stichtag.clone()).collect();
    neu.truncate(MAX_DETAILS);
    r.neu = neu;
    r.behoben = b
        .behobene_bestandsfehler
        .iter()
        .take(MAX_DETAILS)
        .map(|f| FehlerKurz::aus(f, &Beruehrt::default()))
        .collect();
    r.unentscheidbar_details = b
        .unentscheidbar
        .iter()
        .take(MAX_DETAILS)
        .map(|u| format!("{} [{}]: {}", u.bezeichnung, u.art, u.grund))
        .collect();
    r.fixture = fixture_pfad.map(|p| p.display().to_string());
    r.dauer_ms = t.elapsed().as_millis();
    Ok(r)
}

#[derive(Debug, Clone, Serialize)]
pub struct DipZusammenfassung {
    pub entwuerfe: usize,
    pub nach_status: BTreeMap<String, usize>,
    pub aenderungsgesetze: usize,
    pub erkannte_artikel: usize,
    pub erkannte_befehle: usize,
    pub nicht_unterstuetzte_befehle: usize,
    /// Share of commands the patch engine models.
    pub abdeckung: f64,
    pub behobene_bestandsfehler: usize,
    pub neu_eingefuehrte_fehler: usize,
    pub davon_verweisfehler: usize,
    pub davon_befehl_nicht_ausfuehrbar: usize,
    pub davon_fraglich: usize,
    pub davon_gesichert: usize,
    pub unentscheidbar: usize,
    pub gruende_nicht_unterstuetzt: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DipBericht {
    pub schema: &'static str,
    pub werkzeug: String,
    pub abruf: AbrufInfo,
    pub korpus_dokumente: usize,
    pub hinweis: &'static str,
    pub zusammenfassung: DipZusammenfassung,
    pub entwuerfe: Vec<DipErgebnis>,
    pub dauer_ms: u128,
}

pub const HINWEIS: &str = "Automatische Vorprüfung, keine Rechtsberatung. „befehl_nicht_ausfuehrbar“ heißt: der Änderungsbefehl passt nicht auf den heutigen GII-Text (falscher Befehl, GII-Verzug oder Aufbau auf einem anderen Entwurf). „fraglich“ heißt: ein nicht modellierter Befehl desselben Entwurfs berührt dieselbe Einheit und kann den Befund auflösen. Nur „gesichert“ ist ein Prüfhinweis; auch er ist vor einer Meldung von Hand zu prüfen.";

pub fn zusammenfassen(es: &[DipErgebnis]) -> DipZusammenfassung {
    let mut nach_status = BTreeMap::new();
    let mut gruende: BTreeMap<String, usize> = BTreeMap::new();
    for e in es {
        let s = serde_json::to_value(e.status)
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default();
        *nach_status.entry(s).or_default() += 1;
        for (g, n) in &e.nicht_unterstuetzt_gruende {
            *gruende.entry(g.clone()).or_default() += n;
        }
    }
    let befehle: usize = es.iter().map(|e| e.erkannte_befehle).sum();
    let nicht: usize = es.iter().map(|e| e.nicht_unterstuetzte_befehle).sum();
    DipZusammenfassung {
        entwuerfe: es.len(),
        nach_status,
        aenderungsgesetze: es
            .iter()
            .filter(|e| e.status != DipStatus::KeinAenderungsgesetz)
            .count(),
        erkannte_artikel: es.iter().map(|e| e.erkannte_artikel).sum(),
        erkannte_befehle: befehle,
        nicht_unterstuetzte_befehle: nicht,
        abdeckung: if befehle == 0 {
            0.0
        } else {
            ((befehle - nicht) as f64 / befehle as f64 * 1000.0).round() / 1000.0
        },
        behobene_bestandsfehler: es.iter().map(|e| e.behobene_bestandsfehler).sum(),
        neu_eingefuehrte_fehler: es.iter().map(|e| e.neu_eingefuehrte_fehler.gesamt).sum(),
        davon_verweisfehler: es
            .iter()
            .map(|e| e.neu_eingefuehrte_fehler.verweisfehler)
            .sum(),
        davon_befehl_nicht_ausfuehrbar: es
            .iter()
            .map(|e| e.neu_eingefuehrte_fehler.befehl_nicht_ausfuehrbar)
            .sum(),
        davon_fraglich: es.iter().map(|e| e.neu_eingefuehrte_fehler.fraglich).sum(),
        davon_gesichert: es.iter().map(|e| e.neu_eingefuehrte_fehler.gesichert).sum(),
        unentscheidbar: es.iter().map(|e| e.unentscheidbar).sum(),
        gruende_nicht_unterstuetzt: gruende,
    }
}

/// Fetch (or read the cache), check every bill, summarise.
pub fn watch(k: &Korpus, o: &AbrufOptionen) -> Result<DipBericht> {
    let t = Instant::now();
    let (ds, abruf) = abrufen(o)?;
    let mut es = Vec::new();
    for d in &ds {
        let p = o.cache_dir.join(format!("{}_hdr.txt", d.dateiname()));
        es.push(pruefen(k, d, Some(&p)).with_context(|| d.dokumentnummer.clone())?);
    }
    Ok(DipBericht {
        schema: "leanrecht.dip_ci_live/1",
        werkzeug: format!("leanrecht {}", env!("CARGO_PKG_VERSION")),
        abruf,
        korpus_dokumente: k.dokumente.len(),
        hinweis: HINWEIS,
        zusammenfassung: zusammenfassen(&es),
        entwuerfe: es,
        dauer_ms: t.elapsed().as_millis(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gii::parse_bytes;

    const DIP_TEXT: &str = "Deutscher Bundestag Drucksache 21/1
21. Wahlperiode 01.12.2026
Gesetzentwurf
der Bundesregierung
Entwurf eines Gesetzes zur Änderung des Testgesetzes
A. Problem und Ziel
Der Bundestag hat das folgende Gesetz beschlossen, wie man liest.
Bundesrepublik Deutschland
Der Bundeskanzler
Entwurf eines Gesetzes zur Änderung des Testgesetzes
Vom …
Der Bundestag hat mit Zustimmung des Bundesrates mit der Mehrheit von zwei Dritteln seiner
Mitglieder das folgende Gesetz beschlossen; Artikel 79 Absatz 2 des Grundgesetzes ist eingehalten:
Artikel 1
Änderung des Testgesetzes
Das Testgesetz vom 1. Januar 2000 (BGBl. I S. 1), das zuletzt durch Artikel 2 des Gesetzes vom 2. Februar 2020 (BGBl. I S. 2) geändert worden ist, wird wie folgt geändert:
1. § 1 wird aufgehoben.
Drucksache 21/1 – 6 – Deutscher Bundestag – 21. Wahlperiode
2. In § 3 wird die Angabe „Altes Wort“ durch die Angabe „Neues Wort“ ersetzt.
Anlage 1
Artikel 2
Inkrafttreten
Dieses Gesetz tritt am Tag nach der Verkündung in Kraft.
Berlin, den 1. Dezember 2026
Begründung
A. Allgemeiner Teil
Artikel 1 wird aufgehoben.
";

    fn doc(
        slug: &str,
        jurabk: &str,
        langue: &str,
        normen: &[(&str, &str)],
    ) -> crate::model::NormIndex {
        let normen: String = normen
            .iter()
            .map(|(enbez, text)| {
                format!(
                    r#"<norm doknr="x"><metadaten><jurabk>{jurabk}</jurabk><enbez>{enbez}</enbez></metadaten><textdaten><text format="XML"><Content><P>{text}</P></Content></text><fussnoten/></textdaten></norm>"#
                )
            })
            .collect();
        let xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8" ?><dokumente builddate="1" doknr="BJNR{slug}"><norm doknr="BJNR{slug}"><metadaten><jurabk>{jurabk}</jurabk><amtabk>{jurabk}</amtabk><langue>{langue}</langue></metadaten></norm>{normen}</dokumente>"#
        );
        parse_bytes(xml.as_bytes(), slug, &format!("{slug}.xml"))
    }

    fn dokument(text: &str) -> DipDokument {
        DipDokument::aus_json(&serde_json::json!({
            "id": "1",
            "dokumentnummer": "21/1",
            "datum": "2026-12-01",
            "titel": "Entwurf eines Gesetzes zur Änderung des Testgesetzes",
            "urheber": [{"bezeichnung": "BRg", "titel": "Bundesregierung"}],
            "fundstelle": {"pdf_url": "https://dserver.bundestag.de/btd/21/000/2100001.pdf"},
            "pdf_hash": "abc",
            "aktualisiert": "2026-12-02T10:00:00+01:00",
            "text": text,
        }))
        .unwrap()
    }

    #[test]
    fn extracts_the_enacting_text_only() {
        let g = gesetzestext(DIP_TEXT).unwrap();
        assert!(
            g.starts_with("Artikel 1\nÄnderung des Testgesetzes\n"),
            "{g}"
        );
        assert!(
            g.ends_with("Dieses Gesetz tritt am Tag nach der Verkündung in Kraft.\n"),
            "{g}"
        );
        assert!(!g.contains("Anlage 1") && !g.contains("Begründung") && !g.contains("Berlin"));
        assert!(g.contains("\n– 6 –\n"), "{g}");
        // Without an enacting formula the first article head starts the text; without article
        // heads the whole text is one amending article.
        assert!(
            gesetzestext("Vorblatt\nArtikel 1\nX\nBegründung\n")
                .unwrap()
                .starts_with("Artikel 1\nX")
        );
        assert_eq!(
            gesetzestext("Der Bundestag hat das folgende Gesetz beschlossen:\nDas Testgesetz … wird wie folgt geändert:\n1. § 1 wird aufgehoben.\nBegründung\n").unwrap(),
            "Artikel 1\nÄnderung\nDas Testgesetz … wird wie folgt geändert:\n1. § 1 wird aufgehoben.\n"
        );
        assert!(gesetzestext("Nur Prosa ohne Gesetz.").is_none());
    }

    #[test]
    fn paging_stops_once_older_pages_cannot_matter() {
        let d = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(!genug(
            &d(&["2026-12-08", "2026-12-01"]),
            Some("2026-12-01"),
            3
        ));
        assert!(!genug(
            &d(&["2026-12-08", "2026-12-01", "2026-11-01"]),
            Some("2026-11-01"),
            3
        ));
        assert!(genug(
            &d(&["2026-12-08", "2026-12-01", "2026-11-01", "2026-10-01"]),
            Some("2026-10-01"),
            3
        ));
        let mut ds: Vec<DipDokument> = ["21/8411", "21/9617", "21/8415", "21/950"]
            .iter()
            .zip(["2026-10-07", "2026-12-08", "2026-10-07", "2026-10-07"])
            .map(|(n, t)| {
                let mut x = dokument("");
                x.dokumentnummer = n.to_string();
                x.datum = t.to_string();
                x
            })
            .collect();
        sortieren(&mut ds);
        let nr: Vec<&str> = ds.iter().map(|d| d.dokumentnummer.as_str()).collect();
        assert_eq!(nr, ["21/9617", "21/8415", "21/8411", "21/950"]);
        assert_eq!(url_kodieren("Ao+/=x"), "Ao%2B%2F%3Dx");
    }

    #[test]
    fn dip_quote_quirks_are_normalised() {
        assert_eq!(
            zeile_normalisieren("(2) „ In das Kuratorium"),
            "„(2) In das Kuratorium"
        );
        assert_eq!(zeile_normalisieren("§ 30„"), "„§ 30");
        assert_eq!(
            zeile_normalisieren("c) „ ein Strafverfahren"),
            "„c) ein Strafverfahren"
        );
        assert_eq!(
            zeile_normalisieren("die Angabe „§§ 7a und 7c“durch die Angabe"),
            "die Angabe „§§ 7a und 7c“ durch die Angabe"
        );
        assert_eq!(zeile_normalisieren("1. In § 3 wird"), "1. In § 3 wird");
    }

    #[test]
    fn an_unsupported_command_on_the_same_unit_makes_an_error_questionable() {
        let mut b = Beruehrt::default();
        b.einheiten.insert(("x".into(), "§ 7".into()));
        b.bereiche.push(("x".into(), 10, 12));
        let f = |richtung, quelle: &str, ziel: &str| Fehler {
            stichtag: String::new(),
            richtung,
            quelle: quelle.into(),
            quelle_slug: "x".into(),
            ziel: ziel.into(),
            ziel_slug: Some("x".into()),
            fundtext: String::new(),
            status_vorher: None,
            status_nachher: None,
            ursache: Vec::new(),
            hinweis: String::new(),
            schluessel: None,
        };
        assert!(b.erklaert(&f(Richtung::Vorwaerts, "X § 3 Abs. 1", "§ 11a Abs. 2 x")));
        assert!(b.erklaert(&f(Richtung::Rueckwaerts, "X § 7 Nr. 2", "§ 40 x")));
        assert!(b.erklaert(&f(Richtung::Befehl, "Art. 1", "§ 7 Abs. 4")));
        assert!(!b.erklaert(&f(Richtung::Vorwaerts, "X § 3 Abs. 1", "§ 13 x")));
        assert!(!b.erklaert(&f(Richtung::Befehl, "Art. 1", "§ 70 Abs. 4")));
        b.ganze_gesetze.insert("x".into());
        assert!(b.erklaert(&f(Richtung::Befehl, "Art. 1", "§ 70 Abs. 4")));
    }

    #[test]
    fn status_and_reason_classification() {
        use DipStatus::*;
        assert_eq!(status_bestimmen(0, 0, 0, 0, 0), KeinAenderungsgesetz);
        assert_eq!(status_bestimmen(2, 0, 0, 0, 0), KeinAenderungsgesetz);
        assert_eq!(status_bestimmen(1, 3, 1, 1, 1), WarnungFehler);
        assert_eq!(status_bestimmen(1, 3, 0, 0, 1), TeilweiseUnentscheidbar);
        assert_eq!(status_bestimmen(1, 3, 0, 1, 0), TeilweiseUnentscheidbar);
        assert_eq!(status_bestimmen(1, 3, 0, 0, 0), Bestanden);
        assert_eq!(
            grund_normalisieren("Befehl nicht erkannt (Ort: § 5 Abs. 2)"),
            "Befehl nicht erkannt"
        );
        assert_eq!(
            grund_normalisieren("Zielgesetz „X“ nicht im Korpus aufgelöst"),
            "Zielgesetz"
        );
    }

    #[test]
    fn end_to_end_bill_breaking_a_citation_is_flagged() {
        let k = Korpus::neu(
            vec![
                doc(
                    "testg",
                    "TestG",
                    "Testgesetz",
                    &[
                        ("§ 1", "Allgemeines."),
                        ("§ 2", "Es gilt § 1."),
                        ("§ 3", "Altes Wort."),
                    ],
                ),
                doc(
                    "ag",
                    "AG",
                    "A-Gesetz",
                    &[("§ 1", "Es gilt § 1 des Testgesetzes.")],
                ),
            ],
            None,
        );
        let d = dokument(DIP_TEXT);
        let r = pruefen(&k, &d, None).unwrap();
        assert_eq!(r.aenderungsartikel, 1);
        assert_eq!(r.zielgesetze, ["testg"]);
        assert_eq!(r.erkannte_befehle, 2);
        assert_eq!(r.nicht_unterstuetzte_befehle, 0);
        assert_eq!(r.status, DipStatus::WarnungFehler, "{r:#?}");
        // § 2 TestG and § 1 AG cite the repealed § 1.
        assert_eq!(r.neu_eingefuehrte_fehler.verweisfehler, 2, "{:#?}", r.neu);
        assert_eq!(r.neu_eingefuehrte_fehler.befehl_nicht_ausfuehrbar, 0);
        assert_eq!(r.neu_eingefuehrte_fehler.gesichert, 2);
        assert!(
            r.neu
                .iter()
                .any(|f| f.richtung == Richtung::Rueckwaerts && f.quelle.starts_with("AG § 1"))
        );
        assert_eq!(r.urheber, ["Bundesregierung"]);
        assert_eq!(r.text_sha256, sha256_hex(DIP_TEXT.as_bytes()));
        let z = zusammenfassen(&[r]);
        assert_eq!(z.nach_status["warnung_fehler"], 1);
        assert_eq!(z.abdeckung, 1.0);
    }
}
