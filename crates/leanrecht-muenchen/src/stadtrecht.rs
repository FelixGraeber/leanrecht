//! Parser für das Münchner Stadtrecht (`data/muenchen/ortsrecht/*.md`, ARS 091620000000).
//!
//! Jede Datei trägt einen Kopf (`Stadtrecht Nr.`, `Fassung gültig ab`, amtliche Quelle) und den
//! amtlichen Text der Stadt. Ergebnis je Datei: Metadaten, MüABl.-Historie, Eingangsformel,
//! Einheiten (`§`, `Art.`, `Anlage`) mit vierwertigem Status, Bußgeldvorschriften und die
//! Kernstruktur [`NormIndex`] (Slug `muc_<nr>`), gegen die `pruefe_pfad` entscheidet.

use crate::gliederung::{Gliederung, gliedern, titel_mit_wegfall};
use crate::text::{Normalisiert, Zeile, zeilen};
use anyhow::{Context, Result};
use leanrecht_core::gii::{clean_ws, sha256_hex};
use leanrecht_core::model::{EinheitStatus, NormEinheit, NormIndex, Pfad};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub const ARS_MUENCHEN: &str = "091620000000";

static KOPF_FELD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^- ([^:]+):\s*(.*)$").unwrap());
static QUELLE_URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(https?://\S+)").unwrap());
/// „§ 12a Titel“, „§ 17 a Titel“ (Münchner Schreibweise), „§ 1a. Titel“.
static UEBERSCHRIFT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(§|Art\.|Artikel)\s?(\d{1,3})((?:\s?[a-z])?)\.?((?:[\s\[].*)?)$").unwrap()
});
/// Abkürzungen, die in Überschriften keinen Satz beenden („bzw.“, „Art. 1“, „Abt.“).
static ABKUERZUNG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:bzw|z\. ?B|u\. ?a|d\. ?h|i\. ?V\. ?m|ggf|gem|Abs|Nr|Nrn|Art|Abt|Buchst|Ziff|St|Str|Dr|sog|vgl|inkl|ca|evtl|usw|lfd|Ord)\.").unwrap()
});
static GRUPPE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:[A-Z]\.|[IVX]{1,4}\.|(?:Teil|Abschnitt|Kapitel|Unterabschnitt)\s+[\dA-Z]{1,4}\b)\s*[:.]?\s*\S").unwrap()
});
static TITEL_VERBOTEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:Abs\.|Abs\b|Absatz\b|Absätze\b|Satz\b|Sätze\b|Nr\.|Nrn\.|Nummer\b|Nummern\b|Buchst\.|Buchstabe\b|Ziff\.|Ziffer\b|S\. |Halbs\.|Halbsatz\b|i\.\s?V|in Verbindung\b|bis\b|und\b|oder\b|ff?\.|[a-zäöüß])").unwrap()
});
static ANLAGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Anlage(?:\s+(\d{1,2}[a-z]?|[IVX]{1,4})\b)?(?:\s*$|\s*[:(\[–-]|\s+(?:zu|zur|zum|der|des)\b)")
        .unwrap()
});
static BEGRUENDUNG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:Allgemeine )?(?:Begründung|Erläuterungen?|Hinweise?)(?: zu.*| zur.*)?\s*:?$")
        .unwrap()
});
static FUSSNOTE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[\d{1,3}\]").unwrap());
static EINGANG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:^(?:aufgrund|auf grund|gemäß|nach)\b|erl(?:ä|ae)ss?t|erläßt|beschließt|verordnet)",
    )
    .unwrap()
});
static MUEABL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d{1,2}\.\d{1,2}\.\d{4})\s*\((MüABl\.?[^)]*)\)").unwrap());
static VOM_ZEILE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^vom\s+(\d{1,2})\.\s*([A-Za-zäÄ]+|\d{1,2}\.)\s*(\d{4})").unwrap()
});
static KURZ_IN_KLAMMERN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(([^()]*?)\s+[-–]\s+([^()\s]{2,30})\s*\)\s*$").unwrap());
/// Fremde Erlassbehörde im Vorspann: das Stadtrecht führt auch Verordnungen der Regierung von
/// Oberbayern und benachbarter Landratsämter (Schutzgebiete über die Stadtgrenze).
static ERLASSBEHOERDE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"erl(?:ä|ae)sst (?:die |das )?(Regierung von [A-ZÄÖÜ][\wäöüß-]+|Landratsamt(?:es)? [A-ZÄÖÜ][\wäöüß-]+)|^(?:Rechts)?[Vv]erordnung (?:des (Landratsamt(?:es)? [A-ZÄÖÜ][\wäöüß-]+)|der (Regierung von [A-ZÄÖÜ][\wäöüß-]+))").unwrap()
});
static TITEL_FUSSNOTE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(\d{1,3})\]").unwrap());
static GEGENSTANDSLOS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bgegenstandslos\b").unwrap());
static BUSSGELD_TITEL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)ordnungswidrig|bußgeld|zuwiderhandlung|geldbuße").unwrap());
static BUSSGELD_TEXT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)geldbuße|ordnungswidrig\b|ordnungswidrig handelt|bußgeld").unwrap()
});
static BUSSGELD_KERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)handelt,?\s+wer|belegt werden,?\s+wer|geahndet werden|mit Geldbuße").unwrap()
});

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

/// Wo im Dokument eine Zeile steht (bestimmt Zeitbindung und Prüfstrenge).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, PartialOrd, Ord)]
pub enum Bereich {
    /// Titel, Datum, Beschluss- und Bekanntmachungsangaben.
    Vorspann,
    /// Rechtsgrundlagen bei Erlass — historisch, nie als Bruch gewertet.
    Eingangsformel,
    /// Verfügender Normtext (`§`, `Art.`).
    Normtext,
    Anlage,
    /// Begründung, Erläuterungen, Hinweise (nicht normativ).
    Begruendung,
    Fussnote,
}

/// Eine Inhaltszeile mit Ort und normalisiertem Text (Grundlage der Zitationsanalyse).
#[derive(Debug, Clone)]
pub struct Stelle {
    pub einheit: String,
    pub pfad: Pfad,
    pub bereich: Bereich,
    /// Zeile steht in einem Bußgeld-Absatz oder einer Bußgeld-Einheit.
    pub bussgeld: bool,
    pub norm: Normalisiert,
    pub zeile: (usize, usize),
}

#[derive(Debug, Clone, Serialize)]
pub struct MueAblEintrag {
    pub art: String,
    pub datum: String,
    pub fundstelle: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Textstelle {
    pub text: String,
    pub byte_span: (usize, usize),
}

#[derive(Debug, Clone, Serialize)]
pub struct Bussgeldvorschrift {
    pub einheit: String,
    pub absatz: Option<String>,
    pub byte_span: (usize, usize),
    pub zitat: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EinheitInfo {
    pub enbez: String,
    pub titel: Option<String>,
    pub status: EinheitStatus,
    pub absaetze: usize,
    pub gliederung_bekannt: bool,
    pub byte_span: (usize, usize),
}

/// Eine Satzung oder Verordnung des Münchner Stadtrechts.
#[derive(Debug, Clone, Serialize)]
pub struct Satzung {
    /// Stadtrecht Nr. wie amtlich („997“, „A5“, „950a“).
    pub nr: String,
    /// Dateiname ohne Endung („0997“, „A5“).
    pub slug: String,
    pub titel: String,
    pub kurztitel: String,
    pub kopf_titel: String,
    pub gueltig_ab: String,
    pub vom: Option<String>,
    pub quelle_url: String,
    pub source_path: String,
    pub source_sha256: String,
    pub bytes: usize,
    pub mueabl_historie: Vec<MueAblEintrag>,
    pub eingangsformel: Option<Textstelle>,
    pub erlassbehoerde: Erlassbehoerde,
    /// Fußnote am Titel, nach der die ganze Vorschrift gegenstandslos ist (Herausgeberhinweis
    /// der Stadt, z. B. A17: „… mit dem Außer-Kraft-Treten der StaffelbauO gegenstandslos“).
    pub titel_hinweis: Option<String>,
    pub einheiten: Vec<EinheitInfo>,
    pub bussgeldvorschriften: Vec<Bussgeldvorschrift>,
    pub vollstaendig: bool,
    pub unvollstaendig_grund: Option<String>,
    #[serde(skip)]
    pub index: NormIndex,
    #[serde(skip)]
    pub stellen: Vec<Stelle>,
    #[serde(skip)]
    pub roh: String,
}

/// Wer die Vorschrift erlassen hat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Erlassbehoerde {
    /// „Landeshauptstadt München“, „Regierung von Oberbayern“, „Landratsamt Dachau“.
    pub name: String,
    /// Nicht die Stadt selbst: Befunde sind dann kein Fehler des Münchner Satzungsgebers.
    pub fremd: bool,
    /// Wortlaut im Vorspann, aus dem die fremde Behörde stammt.
    pub beleg: Option<String>,
}

pub const LANDESHAUPTSTADT: &str = "Landeshauptstadt München";

/// Erlassbehörde aus dem Vorspann (Titel- und Eingangszeilen vor der ersten Einheit). Die
/// Eingangsformel kann über mehrere Zeilen laufen, daher zusätzlich auf dem verbundenen Text.
pub fn erlassbehoerde(vorspann: &[&str]) -> Erlassbehoerde {
    let verbunden = clean_ws(&vorspann.join(" ").replace('\u{ad}', ""));
    let treffer = vorspann
        .iter()
        .find_map(|z| ERLASSBEHOERDE.captures(z.trim()))
        .or_else(|| ERLASSBEHOERDE.captures(&verbunden));
    match treffer {
        Some(c) => Erlassbehoerde {
            name: c
                .iter()
                .skip(1)
                .flatten()
                .next()
                .map(|m| m.as_str().replacen("Landratsamtes", "Landratsamt", 1))
                .unwrap_or_default(),
            fremd: true,
            beleg: c.get(0).map(|m| clean_ws(m.as_str())),
        },
        None => Erlassbehoerde {
            name: LANDESHAUPTSTADT.into(),
            fremd: false,
            beleg: None,
        },
    }
}

impl Satzung {
    pub fn gii_slug(&self) -> String {
        muc_slug(&self.slug)
    }

    pub fn ist_verordnung(&self) -> bool {
        let t = format!("{} {}", self.titel, self.kopf_titel);
        t.contains("Verordnung") || self.kurztitel.ends_with('V')
    }
}

pub fn muc_slug(dateiname: &str) -> String {
    format!("muc_{}", dateiname.to_lowercase())
}

/// Datum „22. Dezember 2006“ / „22.12.2006“ → „2006-12-22“.
pub fn iso_datum(tag: &str, monat: &str, jahr: &str) -> Option<String> {
    let t: u32 = tag.trim().parse().ok()?;
    let m = monat.trim().trim_end_matches('.');
    let m: u32 = match m.parse::<u32>() {
        Ok(n) => n,
        Err(_) => MONATE.iter().position(|x| *x == m)? as u32 + 1,
    };
    (1..=12)
        .contains(&m)
        .then(|| format!("{jahr}-{m:02}-{t:02}"))
}

struct Kopf {
    kopf_titel: String,
    nr: String,
    gueltig_ab: String,
    quelle_url: String,
    koerper_start: usize,
}

fn kopf_lesen(z: &[Zeile<'_>]) -> Option<Kopf> {
    let kopf_titel = z.first()?.text.strip_prefix("# ")?.trim().to_string();
    let mut felder: HashMap<String, String> = HashMap::new();
    let mut koerper_start = None;
    for (i, l) in z.iter().enumerate().skip(1) {
        if l.text.trim() == "---" {
            koerper_start = Some(i + 1);
            break;
        }
        if let Some(m) = KOPF_FELD.captures(l.text) {
            felder.insert(m[1].trim().to_string(), m[2].trim().to_string());
        }
    }
    let quelle = felder.get("Quelle")?;
    Some(Kopf {
        kopf_titel,
        nr: felder.get("Stadtrecht Nr.")?.clone(),
        gueltig_ab: felder.get("Fassung gültig ab").cloned().unwrap_or_default(),
        quelle_url: QUELLE_URL
            .captures(quelle)
            .map(|c| c[1].to_string())
            .unwrap_or_default(),
        koerper_start: koerper_start?,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Art {
    Paragraf,
    Anlage,
    Bereich,
}

struct Kopfzeile {
    enbez: String,
    titel: Option<String>,
    art: Art,
}

/// Erkennt eine Einheitenüberschrift; Fließtext, der zufällig mit „§ 4 Abs. 1 …“ beginnt, nicht.
fn ueberschrift(text: &str) -> Option<Kopfzeile> {
    let t = text.trim();
    if t.starts_with("§§") || t.chars().count() > 220 {
        return None;
    }
    if let Some(m) = UEBERSCHRIFT.captures(t) {
        let praefix = if &m[1] == "§" { "§" } else { "Art." };
        let enbez = format!("{praefix} {}{}", &m[2], m[3].trim());
        let rest = m[4].trim();
        if rest.is_empty() {
            return Some(Kopfzeile {
                enbez,
                titel: None,
                art: Art::Paragraf,
            });
        }
        if rest.starts_with(['–', '-']) && rest.chars().nth(2).is_some_and(|c| c.is_ascii_digit())
            || rest.starts_with("– ")
                && rest[3..]
                    .trim_start()
                    .starts_with(|c: char| c.is_ascii_digit())
        {
            return Some(Kopfzeile {
                enbez: format!("{enbez} {rest}"),
                titel: None,
                art: Art::Bereich,
            });
        }
        if !m[4].starts_with(char::is_whitespace) || TITEL_VERBOTEN.is_match(rest) {
            return None;
        }
        let erstes = rest.chars().next()?;
        if !(erstes.is_uppercase() || matches!(erstes, '(' | '[' | '„' | '"')) {
            return None;
        }
        let ohne_abk = ABKUERZUNG.replace_all(rest, "Abk");
        let saetze = ohne_abk.matches(". ").count();
        if (ohne_abk.ends_with('.') && ohne_abk.split(' ').count() >= 3)
            || saetze > 0
            || rest.ends_with([',', ';'])
        {
            return None;
        }
        return Some(Kopfzeile {
            enbez,
            titel: Some(rest.to_string()),
            art: Art::Paragraf,
        });
    }
    if let Some(m) = ANLAGE.captures(t) {
        if t.ends_with('.') && t.split(' ').count() > 6 {
            return None;
        }
        let enbez = match m.get(1) {
            Some(n) => format!("Anlage {}", n.as_str()),
            None => "Anlage".to_string(),
        };
        return Some(Kopfzeile {
            enbez,
            titel: Some(t.to_string()),
            art: Art::Anlage,
        });
    }
    None
}

/// Zeilen eines Inhaltsverzeichnisses: mindestens drei Überschriften unmittelbar hintereinander
/// (nur Leerzeilen dazwischen). Die letzte der Folge ist die erste echte Überschrift und bleibt;
/// Wegfallvermerke („§ 5 (aufgehoben)“) sind echte Einheiten.
fn inhaltsverzeichnis_zeilen(z: &[Zeile<'_>], k0: usize) -> BTreeSet<usize> {
    let kandidaten: Vec<usize> = z
        .iter()
        .enumerate()
        .skip(k0)
        .filter(|(_, l)| !l.leer() && ueberschrift(l.text.trim()).is_some())
        .map(|(i, _)| i)
        .collect();
    // Leerzeilen, Trennlinien und Gruppenüberschriften („B. Rechte und Pflichten“, „Teil 2“)
    // unterbrechen ein Inhaltsverzeichnis nicht.
    let trenner = |l: &Zeile<'_>| {
        let t = l.text.trim();
        l.leer()
            || t.chars().all(|c| matches!(c, '_' | '-' | '*' | '=' | '–'))
            || GRUPPE.is_match(t) && t.chars().count() <= 90
    };
    let direkt = |a: usize, b: usize| z[a + 1..b].iter().all(trenner);
    let mut out = BTreeSet::new();
    let mut lauf: Vec<usize> = Vec::new();
    let mut abschliessen = |lauf: &mut Vec<usize>| {
        if lauf.len() >= 3 {
            // Die letzte Überschrift der Folge ist die erste echte – außer sie ist eine Anlage.
            let letzte = *lauf.last().unwrap();
            let kopf = ueberschrift(z[letzte].text.trim());
            let letzte_anlage = kopf.as_ref().is_some_and(|k| k.art == Art::Anlage);
            let spaeter_wieder = kopf.as_ref().is_some_and(|k| {
                kandidaten
                    .iter()
                    .filter(|&&j| j > letzte)
                    .any(|&j| ueberschrift(z[j].text.trim()).is_some_and(|x| x.enbez == k.enbez))
            });
            let bis = if letzte_anlage || spaeter_wieder {
                lauf.len()
            } else {
                lauf.len() - 1
            };
            for &i in &lauf[..bis] {
                if !titel_mit_wegfall(z[i].text) {
                    out.insert(i);
                }
            }
        }
        lauf.clear();
    };
    for &k in &kandidaten {
        if let Some(&letzte) = lauf.last()
            && !direkt(letzte, k)
        {
            abschliessen(&mut lauf);
        }
        lauf.push(k);
    }
    abschliessen(&mut lauf);
    out
}

pub(crate) fn nummer_von(enbez: &str) -> Option<(String, u32, String)> {
    let (praefix, rest) = enbez.split_once(' ')?;
    let ziffern: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    let n = ziffern.parse().ok()?;
    Some((praefix.to_string(), n, rest[ziffern.len()..].to_string()))
}

/// Zweiter Versuch für Überschriften, die die strenge Heuristik verwirft (lange Titel, Titel
/// mit Abkürzungen): akzeptiert nur die *nächste* Nummer der Folge am Blockanfang.
fn folge_ueberschrift(t: &str, bisher: &[RohEinheit]) -> Option<Kopfzeile> {
    if t.chars().count() > 260 {
        return None;
    }
    let m = UEBERSCHRIFT.captures(t)?;
    let praefix = if &m[1] == "§" { "§" } else { "Art." };
    let enbez = format!("{praefix} {}{}", &m[2], m[3].trim());
    let rest = m[4].trim();
    if !m[4].starts_with(char::is_whitespace)
        || TITEL_VERBOTEN.is_match(rest)
        || !rest.chars().next().is_some_and(char::is_uppercase)
        || rest.ends_with(':')
    {
        return None;
    }
    let (_, n, zusatz) = nummer_von(&enbez)?;
    let letzte = bisher
        .iter()
        .rev()
        .find(|e| e.kopf.art == Art::Paragraf && e.kopf.enbez.starts_with(praefix))
        .and_then(|e| nummer_von(&e.kopf.enbez));
    let passt = match letzte {
        None => n == 1 && zusatz.is_empty(),
        Some((_, m, _)) => (n == m + 1 && zusatz.is_empty()) || (n == m && !zusatz.is_empty()),
    };
    passt.then(|| Kopfzeile {
        enbez,
        titel: Some(rest.to_string()),
        art: Art::Paragraf,
    })
}

/// Lücken in der Paragrafen- bzw. Artikelfolge des normativen Teils.
fn luecken(einheiten: &[RohEinheit]) -> Vec<String> {
    let mut out = Vec::new();
    for praefix in ["§", "Art."] {
        let mut nummern: Vec<u32> = einheiten
            .iter()
            .filter(|e| e.kopf.art == Art::Paragraf && !e.anlagenbereich)
            .filter_map(|e| nummer_von(&e.kopf.enbez))
            .filter(|(p, _, _)| p == praefix)
            .map(|(_, n, _)| n)
            .collect();
        if nummern.is_empty() {
            continue;
        }
        nummern.sort_unstable();
        nummern.dedup();
        let max = *nummern.last().unwrap();
        let fehlend: Vec<String> = (1..=max)
            .filter(|k| nummern.binary_search(k).is_err())
            .map(|k| format!("{praefix} {k}"))
            .collect();
        if !fehlend.is_empty() {
            out.push(format!(
                "Lücke in der Folge (nicht erkannt: {})",
                fehlend
                    .iter()
                    .take(8)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }
    out
}

struct RohEinheit {
    kopf: Kopfzeile,
    zeile_idx: usize,
    ende_idx: usize,
    anlagenbereich: bool,
}

/// Parst eine Datei des Münchner Stadtrechts.
pub fn parse_satzung(roh: &str, dateiname: &str, pfad: &str) -> Result<Satzung> {
    let z = zeilen(roh);
    let kopf = kopf_lesen(&z).with_context(|| format!("{pfad}: Kopf unvollständig"))?;
    let k0 = kopf.koerper_start;
    // Einheitenüberschriften suchen; ab der ersten Anlage beginnt der Anlagenbereich, in dem
    // eigene §§ (z. B. Kataloge) keine Einheiten der Satzung sind; ab „Begründung“ endet der
    // normative Teil.
    let mut einheiten: Vec<RohEinheit> = Vec::new();
    let mut anlagenbereich = false;
    let mut begruendung_ab: Option<usize> = None;
    // Fußnoten: der abschließende Block, in dem jede nichtleere Zeile mit „[n]“ beginnt.
    // Einzelne „[4] …“-Zeilen mitten im Text (Platzhalter) beenden den Normtext nicht.
    let mut fussnoten_ab: Option<usize> = None;
    for (i, l) in z.iter().enumerate().skip(k0).rev() {
        if l.leer() {
            continue;
        }
        if FUSSNOTE.is_match(l.text.trim()) {
            fussnoten_ab = Some(i);
        } else {
            break;
        }
    }
    let inhaltsverzeichnis = inhaltsverzeichnis_zeilen(&z, k0);
    for (i, l) in z.iter().enumerate().skip(k0) {
        let t = l.text.trim();
        if t.is_empty() || inhaltsverzeichnis.contains(&i) {
            continue;
        }
        if begruendung_ab.is_none() && BEGRUENDUNG.is_match(t) && !einheiten.is_empty() {
            begruendung_ab = Some(i);
            continue;
        }
        if begruendung_ab.is_some() {
            continue;
        }
        if fussnoten_ab.is_some_and(|f| i >= f) {
            break;
        }
        let vorige_leer = i == 0 || z[i - 1].leer();
        let Some(k) = ueberschrift(t).or_else(|| {
            (vorige_leer && !anlagenbereich)
                .then(|| folge_ueberschrift(t, &einheiten))
                .flatten()
        }) else {
            continue;
        };
        let paragraf_gesehen = einheiten.iter().any(|e| e.kopf.art == Art::Paragraf);
        if k.art == Art::Anlage && !paragraf_gesehen && !inhaltsverzeichnis.is_empty() {
            // Anlage-Eintrag eines Inhaltsverzeichnisses vor dem ersten Paragrafen.
            continue;
        }
        if k.art == Art::Anlage {
            anlagenbereich = true;
        } else if anlagenbereich {
            continue;
        }
        einheiten.push(RohEinheit {
            kopf: k,
            zeile_idx: i,
            ende_idx: z.len(),
            anlagenbereich,
        });
    }
    let n = einheiten.len();
    for j in 0..n {
        let naechste = if j + 1 < n {
            einheiten[j + 1].zeile_idx
        } else {
            z.len()
        };
        let mut ende = naechste;
        for grenze in [begruendung_ab, fussnoten_ab].into_iter().flatten() {
            if grenze > einheiten[j].zeile_idx && grenze < ende {
                ende = grenze;
            }
        }
        einheiten[j].ende_idx = ende;
    }

    // Vorspann: Titel, Datum, Beschluss/Bekanntmachung, Eingangsformel.
    let vorspann_ende = einheiten.first().map(|e| e.zeile_idx).unwrap_or(z.len());
    let vorspann: Vec<&Zeile<'_>> = z[k0..vorspann_ende].iter().filter(|l| !l.leer()).collect();
    let titel = vorspann
        .first()
        .map(|l| clean_ws(l.text))
        .unwrap_or_else(|| kopf.kopf_titel.clone());
    let vom = vorspann.iter().find_map(|l| {
        VOM_ZEILE
            .captures(l.text.trim())
            .and_then(|c| iso_datum(&c[1], &c[2], &c[3]))
    });
    let mut mueabl_historie = Vec::new();
    for l in &vorspann {
        let t = l.text.trim();
        let art = if t.starts_with("Bekanntmachung") {
            "Bekanntmachung"
        } else if t.starts_with("Änderung") {
            "Änderung"
        } else if t.starts_with("Berichtigung") {
            "Berichtigung"
        } else if t.contains("MüABl") {
            "Sonstige"
        } else {
            continue;
        };
        for c in MUEABL.captures_iter(t) {
            mueabl_historie.push(MueAblEintrag {
                art: art.into(),
                datum: c[1].to_string(),
                fundstelle: clean_ws(&c[2]),
            });
        }
    }
    let mut eingang: Option<(usize, usize)> = None;
    for (pos, l) in vorspann.iter().enumerate() {
        let t = l.text.trim();
        if pos == 0 || t.starts_with("vom ") || t.contains("MüABl") && t.len() < 160 {
            continue;
        }
        if eingang.is_none() && EINGANG.is_match(t) {
            eingang = Some((l.start, l.ende));
        }
        if let Some((s, _)) = eingang {
            eingang = Some((s, l.ende));
            if t.ends_with(':') {
                break;
            }
        }
    }
    let eingangsformel = eingang.map(|(s, e)| Textstelle {
        text: clean_ws(&roh[s..e]),
        byte_span: (s, e),
    });
    let kurztitel = KURZ_IN_KLAMMERN
        .captures(&titel)
        .map(|c| c[2].trim_end_matches(['.', ',']).to_string())
        .unwrap_or_else(|| kopf.kopf_titel.clone());
    let erlassbehoerde = erlassbehoerde(&vorspann.iter().map(|l| l.text).collect::<Vec<_>>());

    // Einheiten gliedern.
    let slug = dateiname.to_string();
    let gii = muc_slug(&slug);
    let mut stellen: Vec<Stelle> = Vec::new();
    let mut ne: Vec<NormEinheit> = Vec::new();
    let mut infos = Vec::new();
    let mut bussgeldvorschriften = Vec::new();
    let mut grund: Vec<String> = Vec::new();
    for e in &einheiten {
        let koerper = &z[e.zeile_idx + 1..e.ende_idx];
        let g: Gliederung = gliedern(koerper);
        let kz = &z[e.zeile_idx];
        let letzte = koerper
            .iter()
            .rev()
            .find(|l| !l.leer())
            .map(|l| l.ende)
            .unwrap_or(kz.ende);
        let titel = e.kopf.titel.clone().or(g.titel_zeile.clone());
        let status = if e.kopf.art == Art::Bereich {
            EinheitStatus::Unbekannt
        } else if titel.as_deref().is_some_and(titel_mit_wegfall) || g.nur_wegfall {
            EinheitStatus::Weggefallen
        } else {
            EinheitStatus::Aktiv
        };
        if e.kopf.art == Art::Bereich {
            grund.push(format!("Bereichsüberschrift „{}“", clean_ws(kz.text)));
        }
        let bereich = if e.anlagenbereich {
            Bereich::Anlage
        } else {
            Bereich::Normtext
        };
        let einheit_bussgeld = titel.as_deref().is_some_and(|t| BUSSGELD_TITEL.is_match(t));
        // Bußgeld-Absätze und -vorschriften.
        let mut bussgeld_abs: Vec<Option<String>> = Vec::new();
        for a in &g.absaetze {
            let ist = einheit_bussgeld || BUSSGELD_TEXT.is_match(&a.text);
            if ist {
                let label = (!a.label.is_empty()).then(|| a.label.clone());
                bussgeld_abs.push(label.clone());
                if BUSSGELD_KERN.is_match(&a.text) && bereich == Bereich::Normtext {
                    bussgeldvorschriften.push(Bussgeldvorschrift {
                        einheit: e.kopf.enbez.clone(),
                        absatz: label,
                        byte_span: a.byte_span,
                        zitat: crate::text::ausschnitt(&a.text, 0, 400).to_string(),
                    });
                }
            }
        }
        // Titel als Stelle (enthält gelegentlich Verweise, z. B. „Anlage zu § 9 Abs. 1“).
        if let Some(t) = &e.kopf.titel {
            let off = kz.text.find(t.as_str()).unwrap_or(0);
            stellen.push(Stelle {
                einheit: e.kopf.enbez.clone(),
                pfad: Pfad::default(),
                bereich,
                bussgeld: einheit_bussgeld,
                norm: Normalisiert::neu(t, kz.start + off),
                zeile: (kz.start, kz.ende),
            });
        }
        let zeile_nach_start: HashMap<usize, &Zeile<'_>> =
            koerper.iter().map(|l| (l.start, l)).collect();
        for ort in &g.zeilenorte {
            let Some(l) = zeile_nach_start.get(&ort.zeile_start) else {
                continue;
            };
            let bussgeld = einheit_bussgeld || bussgeld_abs.contains(&ort.absatz);
            stellen.push(Stelle {
                einheit: e.kopf.enbez.clone(),
                pfad: Pfad {
                    absatz: ort.absatz.clone(),
                    satz_heuristik: None,
                    nummer: ort.nummer.clone(),
                    buchstabe: ort.buchstabe.clone(),
                },
                bereich,
                bussgeld,
                norm: Normalisiert::neu(l.text, l.start),
                zeile: (l.start, l.ende),
            });
        }
        infos.push(EinheitInfo {
            enbez: e.kopf.enbez.clone(),
            titel: titel.clone(),
            status,
            absaetze: g.absaetze.len(),
            gliederung_bekannt: g.bekannt,
            byte_span: (kz.start, letzte),
        });
        let absaetze: Vec<String> = g.absaetze.iter().map(|a| a.label.clone()).collect();
        let nummern = g
            .absaetze
            .iter()
            .flat_map(|a| {
                a.nummern
                    .iter()
                    .map(move |n| format!("{}/{}", a.label, n.label))
            })
            .collect();
        let weg = status == EinheitStatus::Weggefallen;
        ne.push(NormEinheit {
            enbez: e.kopf.enbez.clone(),
            enbez_roh: clean_ws(kz.text),
            doknr: format!("MUC-{}#{}", kopf.nr, e.kopf.enbez),
            titel,
            status,
            absaetze: if weg { Vec::new() } else { absaetze },
            nummern: if weg { Vec::new() } else { nummern },
            gliederung: if weg { Vec::new() } else { g.absaetze },
            gliederung_bekannt: g.bekannt && !weg,
            text: g.text,
            fussnoten: String::new(),
            kursiv: Vec::new(),
            byte_span: (kz.start, letzte),
            aus_bereich: None,
        });
    }
    // Vorspann-, Begründungs- und Fußnotenzeilen als Stellen (für Erlass- und DM-Prüfung).
    for (i, l) in z.iter().enumerate().skip(k0) {
        if l.leer() {
            continue;
        }
        let bereich = if i < vorspann_ende {
            let in_eingang = eingang.is_some_and(|(s, e)| l.start >= s && l.ende <= e);
            if in_eingang {
                Bereich::Eingangsformel
            } else {
                Bereich::Vorspann
            }
        } else if begruendung_ab.is_some_and(|b| i >= b) {
            Bereich::Begruendung
        } else if fussnoten_ab.is_some_and(|f| i >= f) {
            Bereich::Fussnote
        } else {
            continue;
        };
        stellen.push(Stelle {
            einheit: String::new(),
            pfad: Pfad::default(),
            bereich,
            bussgeld: false,
            norm: Normalisiert::neu(l.text, l.start),
            zeile: (l.start, l.ende),
        });
    }
    stellen.sort_by_key(|s| s.zeile.0);
    // Titel-Fußnote „gegenstandslos“: Herausgeberhinweis für die ganze Vorschrift. Gesucht wird
    // die Fußnotenzeile selbst (auch ohne erkannte Einheiten oder Fußnotenblock, z. B. A16).
    let titel_hinweis = TITEL_FUSSNOTE.captures_iter(&titel).find_map(|m| {
        let marke = format!("[{}]", &m[1]);
        z.iter()
            .skip(k0)
            .map(|l| l.text.trim())
            .find(|t| t.starts_with(&marke))
            .filter(|t| GEGENSTANDSLOS.is_match(t))
            .map(|t| {
                // Marker im Stadtrecht: „[1])“ – die schließende Klammer gehört zum Marker.
                let rest = t[marke.len()..].trim_start_matches(')');
                format!("Titel-Fußnote {marke}: {}", clean_ws(rest))
            })
    });

    // Vollständigkeit: TOC-Einträge (leere Einheit direkt vor einer weiteren) fallen weg;
    // verbleibende Doppelbezeichnungen unter §/Art. machen den Index unvollständig.
    let mut zaehler: BTreeMap<String, usize> = BTreeMap::new();
    for (j, e) in einheiten.iter().enumerate() {
        let leer = ne[j].text.is_empty() && ne[j].status == EinheitStatus::Aktiv;
        if leer && e.kopf.art == Art::Paragraf {
            continue;
        }
        *zaehler.entry(ne[j].enbez.clone()).or_default() += 1;
    }
    let doppelt: Vec<String> = zaehler
        .iter()
        .filter(|(k, v)| **v > 1 && !k.starts_with("Anlage"))
        .map(|(k, _)| k.clone())
        .collect();
    if !doppelt.is_empty() {
        grund.push(format!("doppelte Bezeichnungen {}", doppelt.join(", ")));
    }
    grund.extend(luecken(&einheiten));
    // Doppelte Anlagenbezeichnungen: die erste bleibt, Status offen.
    for (k, v) in &zaehler {
        if *v > 1
            && k.starts_with("Anlage")
            && let Some(x) = ne.iter_mut().find(|x| &x.enbez == k)
        {
            x.status = EinheitStatus::Unbekannt;
        }
    }
    // Leere TOC-Einträge aus dem Index nehmen, wenn die Bezeichnung später mit Inhalt folgt.
    let mut behalten = vec![true; ne.len()];
    for j in 0..ne.len() {
        if ne[j].text.is_empty()
            && ne[j].status == EinheitStatus::Aktiv
            && ne[j + 1..].iter().any(|x| x.enbez == ne[j].enbez)
        {
            behalten[j] = false;
        }
    }
    let mut it = behalten.iter();
    ne.retain(|_| *it.next().unwrap());
    if ne.is_empty() {
        grund.push("keine Einheiten erkannt".into());
    }
    let vollstaendig = grund.is_empty();
    let sha = sha256_hex(roh.as_bytes());
    let index = NormIndex {
        bjnr_doknr: format!("MUC-{}", kopf.nr),
        gii_slug: gii,
        source_path: pfad.to_string(),
        source_sha256: sha.clone(),
        source_bytes: roh.len(),
        builddate: kopf.gueltig_ab.clone(),
        jurabk: kurztitel.clone(),
        amtabk: Some(kurztitel.clone()),
        kurzue: Some(kopf.kopf_titel.clone()),
        langue: Some(titel.clone()),
        ausfertigung_datum: vom.clone(),
        fassung_stand: format!(
            "Stadtrecht Nr. {}, Fassung gültig ab {}",
            kopf.nr, kopf.gueltig_ab
        ),
        standangaben: mueabl_historie
            .iter()
            .map(|m| (m.art.clone(), format!("{} ({})", m.datum, m.fundstelle)))
            .collect(),
        vollstaendig,
        unvollstaendig_grund: (!vollstaendig).then(|| grund.join("; ")),
        einheiten: ne,
        bereiche: Vec::new(),
        goldlabels: Vec::new(),
    };
    Ok(Satzung {
        nr: kopf.nr,
        slug,
        titel,
        kurztitel,
        kopf_titel: kopf.kopf_titel,
        gueltig_ab: kopf.gueltig_ab,
        vom,
        quelle_url: kopf.quelle_url,
        source_path: pfad.to_string(),
        source_sha256: sha,
        bytes: roh.len(),
        mueabl_historie,
        eingangsformel,
        erlassbehoerde,
        titel_hinweis,
        einheiten: infos,
        bussgeldvorschriften,
        vollstaendig,
        unvollstaendig_grund: index.unvollstaendig_grund.clone(),
        index,
        stellen,
        roh: roh.to_string(),
    })
}

/// Alle `*.md` unter `<muenchen_dir>/ortsrecht`, sortiert.
pub fn dateien(muenchen_dir: &Path) -> Result<Vec<PathBuf>> {
    let dir = muenchen_dir.join("ortsrecht");
    let mut v: Vec<PathBuf> = std::fs::read_dir(&dir)
        .with_context(|| format!("{}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    v.sort();
    Ok(v)
}

/// Parst das gesamte Münchner Stadtrecht parallel (rayon). Fehler je Datei werden gemeldet.
pub fn laden(muenchen_dir: &Path) -> Result<(Vec<Satzung>, Vec<String>)> {
    let files = dateien(muenchen_dir)?;
    let ergebnisse: Vec<Result<Satzung>> = files
        .par_iter()
        .map(|p| {
            let roh = std::fs::read_to_string(p).with_context(|| format!("{}", p.display()))?;
            let name = p
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            parse_satzung(&roh, &name, &p.to_string_lossy())
        })
        .collect();
    let mut ok = Vec::new();
    let mut fehler = Vec::new();
    for r in ergebnisse {
        match r {
            Ok(s) => ok.push(s),
            Err(e) => fehler.push(format!("{e:#}")),
        }
    }
    ok.sort_by(|a, b| a.slug.cmp(&b.slug));
    Ok((ok, fehler))
}

#[cfg(test)]
mod tests {
    use super::*;
    use leanrecht_core::model::{PruefStatus, pruefe_pfad};

    pub const MINI: &str = "# TestS\n\n- Gemeinde: Landeshauptstadt München (ARS 091620000000)\n- Stadtrecht Nr.: 42\n- Fassung gültig ab: 2020-01-01\n- Quelle: https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/42.html (Landeshauptstadt München, Stadtrecht)\n- Text: HTML-Fassung der Stadt (Word-HTML), als Text\n\n---\n\nSatzung über Tests in der Landeshauptstadt München (Testsatzung - TestS)\n\nvom 22. Dezember 2006\n\nBekanntmachung: 10.01.2007 (MüABl. S. 1)\n\nÄnderungen: 06.07.2021 (MüABl. S. 524)\n\nAufgrund des Art. 23 der Gemeindeordnung für den Freistaat Bayern (GO) in der Fassung der Bekanntmachung vom 22.08.1998 (GVBl. S. 796) erlässt die Landeshauptstadt München folgende Satzung:\n\n§ 1 Gegenstand\n\n(1) Erster.\n\n(2) Zweiter:\n\n1. eins,\n\n2. zwei.\n\n§ 2 (aufgehoben)\n\n§ 3 Ordnungswidrigkeiten\n\nMit Geldbuße kann belegt werden, wer entgegen § 1 Abs. 2 Nr. 3 etwas tut.\n\n§ 4 Abs. 1 Satz 6 findet entsprechend Anwendung.\n\nAnlage 1 (Katalog)\n\n§ 1 Katalogeintrag\n\nText.\n";

    #[test]
    fn kopf_vorspann_einheiten_und_status() {
        let s = parse_satzung(MINI, "0042", "mini.md").unwrap();
        assert_eq!(s.nr, "42");
        assert_eq!(s.kurztitel, "TestS");
        assert_eq!(s.vom.as_deref(), Some("2006-12-22"));
        assert_eq!(s.mueabl_historie.len(), 2);
        assert_eq!(s.mueabl_historie[1].art, "Änderung");
        assert!(
            s.eingangsformel
                .as_ref()
                .unwrap()
                .text
                .starts_with("Aufgrund des Art. 23")
        );
        let e: Vec<&str> = s.index.einheiten.iter().map(|e| e.enbez.as_str()).collect();
        assert_eq!(e, vec!["§ 1", "§ 2", "§ 3", "Anlage 1"]);
        assert!(s.vollstaendig, "{:?}", s.unvollstaendig_grund);
        assert_eq!(s.index.einheiten[1].status, EinheitStatus::Weggefallen);
        assert_eq!(s.bussgeldvorschriften.len(), 1);
        // Byte-Span des Bußgeldabsatzes zeigt in die Rohdatei.
        let (a, b) = s.bussgeldvorschriften[0].byte_span;
        assert!(MINI[a..b].starts_with("Mit Geldbuße"));
        let p = Pfad {
            absatz: Some("2".into()),
            nummer: Some("3".into()),
            ..Pfad::default()
        };
        assert_eq!(
            pruefe_pfad(&s.index, "§ 1", &p),
            PruefStatus::ZielFehltInVollstaendigemDokument
        );
        assert_eq!(
            pruefe_pfad(&s.index, "§ 2", &Pfad::default()),
            PruefStatus::ZielAufgehoben
        );
        // Katalog-§§ der Anlage sind keine Einheiten der Satzung.
        assert!(s.stellen.iter().any(|st| st.bereich == Bereich::Anlage));
        assert!(
            s.stellen
                .iter()
                .any(|st| st.bereich == Bereich::Eingangsformel)
        );
        assert!(s.stellen.iter().any(|st| st.bussgeld));
    }

    #[test]
    fn ueberschriften_gegen_fliesstext() {
        assert!(ueberschrift("§ 4 Abs. 1 Satz 6 findet entsprechend Anwendung.").is_none());
        assert!(ueberschrift("§ 1 knüpft an die Ziele an, die …").is_none());
        assert!(ueberschrift("Art. 63 BayBO bleibt unberührt.").is_none());
        assert!(ueberschrift("Art. 3, Abs. 2 und 3 Grundgesetz").is_none());
        assert!(ueberschrift("§§ 2 bis 5 bleiben hiervon unberührt.").is_none());
        assert_eq!(ueberschrift("§ 12a Gebühren").unwrap().enbez, "§ 12a");
        assert_eq!(ueberschrift("§ 1").unwrap().enbez, "§ 1");
        assert_eq!(ueberschrift("Art. 2 [1]").unwrap().enbez, "Art. 2");
        assert!(matches!(
            ueberschrift("Art. 2 – 6[1]").unwrap().art,
            Art::Bereich
        ));
        assert_eq!(
            ueberschrift("Anlage 1 (Katalog)").unwrap().enbez,
            "Anlage 1"
        );
        assert_eq!(
            ueberschrift("Anlage: Umsetzungsstrategie").unwrap().enbez,
            "Anlage"
        );
    }

    #[test]
    fn inhaltsverzeichnis_und_zusatzbuchstaben() {
        let roh = "# TestS\n\n- Stadtrecht Nr.: 43\n- Fassung gültig ab: 2020-01-01\n- Quelle: https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/43.html (x)\n\n---\n\nSatzung über Tests\n\nInhaltsübersicht\n\n§ 1 Satzungszweck\n§ 2 Begriffe; Nummerierungssystematik\n§ 3 Gebühren\n\n§ 1 Satzungszweck\n\n(1) Zweck ist die Prüfung, bzw. die Gegenprobe.\n\n§ 2 Begriffe; Nummerierungssystematik\n\n(1) Begriffe nach Art. 1 Abs. 4 GO.\n\n§ 2 a Übergang\n\n(1) Übergangsregel.\n\n§ 3 Gebühren\n\n(1) Die Gebühr beträgt 5 Euro.\n";
        let s = parse_satzung(roh, "0043", "t.md").unwrap();
        let enbez: Vec<&str> = s.einheiten.iter().map(|e| e.enbez.as_str()).collect();
        assert_eq!(enbez, ["§ 1", "§ 2", "§ 2a", "§ 3"], "{:#?}", s.einheiten);
        assert!(s.vollstaendig, "{:?}", s.unvollstaendig_grund);
        // Die Einheit beginnt am Normtext, nicht an der Zeile im Inhaltsverzeichnis.
        let e1 = &s.einheiten[0];
        assert!(roh[e1.byte_span.0..e1.byte_span.1].contains("Zweck ist die Prüfung"));
        assert_eq!(e1.titel.as_deref(), Some("Satzungszweck"));
    }

    #[test]
    fn nummernluecke_macht_unvollstaendig() {
        let roh = "# TestS\n\n- Stadtrecht Nr.: 44\n- Fassung gültig ab: 2020-01-01\n- Quelle: https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/44.html (x)\n\n---\n\nSatzung über Lücken\n\n§ 1 Zweck\n\n(1) Eins.\n\n§ 3 Gebühren\n\n(1) Drei.\n";
        let s = parse_satzung(roh, "0044", "t.md").unwrap();
        assert!(!s.vollstaendig);
        assert!(
            s.unvollstaendig_grund
                .as_deref()
                .unwrap_or("")
                .contains("§ 2")
        );
    }

    #[test]
    fn datumsformen() {
        assert_eq!(
            iso_datum("1", "April", "1960").as_deref(),
            Some("1960-04-01")
        );
        assert_eq!(
            iso_datum("22", "12.", "2006").as_deref(),
            Some("2006-12-22")
        );
        assert_eq!(iso_datum("1", "Foo", "1960"), None);
    }
}
