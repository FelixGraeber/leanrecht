//! Dreistufiger Scanner München → Freistaat Bayern → Bund.
//!
//! * **A — innerhalb der Satzung:** jeder interne Verweis (`§ X Abs. Y Nr. Z`) gegen den Index
//!   der eigenen Satzung; Bußgeldvorschriften getrennt von allgemeinen Querverweisen.
//! * **B — stufenübergreifend:** Verweise in das bayerische Landesrecht (36 Gesetze) und in das
//!   Bundesrecht (GII-Korpus), Nennungen aufgehobener Gesetze und DM-Altbeträge, dazu der
//!   Blast-Radius-Graph (welche Landes- und Bundesnormen die meisten Satzungen tragen).
//! * **C — Präzisionsfilter:** jeder Befund wird gegen die Rohbytes der Quelldatei geprüft
//!   (Fundtext an der Byte-Stelle, Tabellen, Bereiche, statische Fassungen).
//!
//! Der Prüfstatus ist vierwertig und nie binär: `pruefe_dreistufig` spiegelt
//! `pruefeVerweisDreistufig` aus `LeanRecht/Muenchen/Kernel.lean`.

use crate::bayern::Landesgesetz;
use crate::erlasse::{self, Nennungsart, STICHTAG, ToterErlass};
use crate::register::{ist_bayern, ist_muenchen};
use crate::stadtrecht::{Bereich, Erlassbehoerde, Satzung, Stelle, nummer_von};
use crate::text::{ausschnitt, satz_um};
use leanrecht_core::citations::{Bezeichnung, GesetzRegistry, RohVerweis, extrahiere};
use leanrecht_core::gii::clean_ws;
use leanrecht_core::model::{
    EinheitStatus, Gegenbeleg, NormIndex, Pfad, PruefStatus, Verweis, VerweisFunktion, Zeitbindung,
    ZielEbene, pruefe_pfad,
};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::LazyLock;

/// Struktur zwischen Verweis und nachgestellter Bezeichnung („Buchst. d)“, „ff.“, „Ziffer 2“).
static NACH_STRUKTUR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:\s*(?:\)|[a-z]{1,2}\)|Buchst(?:abe)?\.?\s*[a-z]{1,2}\)?|[a-z] und [a-z]\b|ff?\.|[,\-–]\s*\d{1,3}[a-z]?\b|(?:bis|und|oder)\s+\d{1,3}[a-z]?\b|Ziff(?:er|\.)\s*\d+|Satz\s*\d+|\d\.\s*Halbsatz|Halbsatz\s*\d|(?:i\.\s?V\.\s?m\.|in Verbindung mit)\s+Anlage\s*\d+|mit Abs\.\s*\d+))*\s*").unwrap()
});
static NACH_ARTIKEL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:der|des|dem|die|im|vom)\s+").unwrap());
static KUERZEL_TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([A-ZÄÖÜ][A-Za-zÄÖÜäöüß]*[A-Z][A-Za-zÄÖÜäöüß\-]*)(?:[\s,;.)]|$)").unwrap()
});
static GESETZESWORT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:(?:(?:Bayerische[nrs]?|Deutsche[nrs]?|Allgemeine[nrs]?)\s+)?[A-ZÄÖÜ][\w\-]*?(?:gesetz|gesetzes|gesetztes|gesetzbuch|gesetzbuches|ordnung|verordnung|satzung|richtlinien?|vertrag|vertrages|statut|statuts|abkommen|abkommens)\b|(?:Gesetz|Gesetzes|Verordnung|Satzung|Richtlinie)\s+(?:über|zur|zum|für|vom)\b|[A-ZÄÖÜ]\w*-,?\s+(?:[A-ZÄÖÜ]\w*-,?\s+)*(?:und|oder|sowie)\s+-?[\w\-]*?(?:gesetz|ordnung|satzung)\w*|(?:Erstes|Zweites|Drittes|Viertes|Fünftes|Sechstes|Siebtes|Achtes|Neuntes|Zehntes|Elftes|Zwölftes|Vierzehntes)\s+Buch)").unwrap()
});
static KETTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:,|und|oder|sowie|bzw\.|i\.\s?V\.\s?m\.|in Verbindung mit|iVm|mit)\s*$")
        .unwrap()
});
static NUMMER_MIT_BUCHSTABE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d{1,3})([a-z])$").unwrap());

enum Nachgestellt {
    Aufgeloest(String, String),
    Unaufgeloest(String),
}

/// Bezeichnung direkt hinter einem Verweis ohne Artikel („§ 53 Abs. 1 Nr. 3 Waffengesetz“,
/// „§ 14 Gewerbeordnung (GewO)“, „§ 3 Abs. 12 Satz 1 Gewerbe- und Bauabfallentsorgungs­gebührensatzung“).
fn nachgestellt(nach: &str, reg: &GesetzRegistry, eigen: &str) -> Option<Nachgestellt> {
    let mut rest = &nach[NACH_STRUKTUR.find(nach).map(|m| m.end()).unwrap_or(0)..];
    if let Some(a) = NACH_ARTIKEL.find(rest) {
        rest = &rest[a.end()..];
    }
    if rest.is_empty() {
        return None;
    }
    if let Some((slug, len)) = reg.resolve_name_prefix(rest, eigen) {
        return Some(Nachgestellt::Aufgeloest(slug, rest[..len].to_string()));
    }
    if let Some(c) = KUERZEL_TOKEN.captures(rest) {
        let k = c[1].trim_end_matches('-');
        if let Some(slug) = reg.resolve_kuerzel(k) {
            return Some(Nachgestellt::Aufgeloest(slug, k.to_string()));
        }
        return Some(Nachgestellt::Unaufgeloest(k.to_string()));
    }
    GESETZESWORT
        .find(rest)
        .map(|m| Nachgestellt::Unaufgeloest(m.as_str().to_string()))
}

/// Implizite Verweise weit hinter der letzten Einheit der Satzung („§ 53“ in einer Satzung mit
/// acht Paragrafen) meinen fast immer ein ungenanntes Gesetz und bleiben offen; ebenso „§ 0“.
fn ausserhalb_folge(idx: &NormIndex, einheit: &str) -> Option<String> {
    let (p, n, _) = nummer_von(einheit)?;
    if n == 0 {
        return Some(format!(
            "{einheit}: Einheitennummer 0 kommt im Ortsrecht nicht vor; vermutlich Zahl im Fließtext"
        ));
    }
    let max = idx
        .einheiten
        .iter()
        .filter_map(|e| nummer_von(&e.enbez))
        .filter(|(q, _, _)| *q == p)
        .map(|(_, m, _)| m)
        .max()?;
    (n > max + 2).then(|| {
        format!("{einheit} liegt weit hinter der letzten Einheit ({p} {max}); vermutlich Verweis auf ein ungenanntes Gesetz")
    })
}

/// „Nr. 4b“ meint im Landesrecht oft „Nr. 4 Buchst. b“; nur umdeuten, wenn es „4b“ nicht gibt.
fn pfad_umdeuten(idx: &NormIndex, einheit: &str, p: &Pfad) -> Option<Pfad> {
    let nr = p.nummer.as_deref()?;
    if p.buchstabe.is_some() {
        return None;
    }
    let c = NUMMER_MIT_BUCHSTABE.captures(nr)?;
    let e = idx.einheit(einheit)?;
    let abs = e.gliederung.iter().find(|a| match &p.absatz {
        Some(l) => &a.label == l,
        None => a.label.is_empty() || e.gliederung.len() == 1,
    })?;
    if abs.nummern.iter().any(|n| n.label == nr) {
        return None;
    }
    let basis = abs.nummern.iter().find(|n| n.label == c[1])?;
    basis
        .buchstaben
        .iter()
        .any(|b| b.label == c[2])
        .then(|| Pfad {
            nummer: Some(c[1].to_string()),
            buchstabe: Some(c[2].to_string()),
            ..p.clone()
        })
}

#[derive(Debug, Clone)]
struct Aufloesung {
    ziel_slug: Option<String>,
    ebene: ZielEbene,
    bezeichnung: Option<String>,
    /// Bezeichnung steht am Verweis (Name, Kürzel, „dieser Satzung“, nachgestellt).
    explizit: bool,
    /// Grund, warum der Verweis offen bleibt oder wie er aufgelöst wurde.
    hinweis: Option<String>,
}

impl Aufloesung {
    fn offen(hinweis: String, bezeichnung: Option<String>, explizit: bool) -> Self {
        Self {
            ziel_slug: None,
            ebene: ZielEbene::Unbekannt,
            bezeichnung,
            explizit,
            hinweis: Some(hinweis),
        }
    }
}

fn ebene_von(slug: &str, eigen: &str) -> ZielEbene {
    if slug == eigen || ist_muenchen(slug) {
        ZielEbene::Intern
    } else if ist_bayern(slug) {
        ZielEbene::Land
    } else {
        ZielEbene::ExternBund
    }
}

fn aufloesen(
    s: &Satzung,
    st: &Stelle,
    r: &RohVerweis,
    text: &str,
    reg: &GesetzRegistry,
    eigen: &str,
) -> Aufloesung {
    let bezeichnung = match &r.bezeichnung {
        Bezeichnung::Name(n) | Bezeichnung::Kuerzel(n) => Some(n.clone()),
        Bezeichnung::Land(n) | Bezeichnung::Eu(n) => Some(n.clone()),
        _ => None,
    };
    // „§§ 19 Abs. 3, 20 WHG“: nach „§§“ ist eine Zahl hinter dem Komma Paragraf oder Absatz.
    if r.fundtext.starts_with("§§")
        && let Some(a) = r.pfad.absatz.as_deref()
        && !r.fundtext.contains(&format!("Abs. {a}"))
    {
        return Aufloesung::offen(
            format!("Aufzählung nach „§§“: „{a}“ kann Paragraf oder Absatz sein"),
            bezeichnung,
            true,
        );
    }
    let intern = |explizit: bool| -> Aufloesung {
        let praefix = r.einheit.split(' ').next().unwrap_or("");
        // Implizite Verweise in Anlagen (eigene Katalognummerierung) oder auf ein Präfix, das
        // die Satzung nicht kennt („Art.“ in einer §-Satzung), bleiben offen.
        if !explizit && st.bereich == Bereich::Anlage {
            return Aufloesung::offen("impliziter Verweis in einer Anlage".into(), None, false);
        }
        if !s.index.hat_praefix(&format!("{praefix} ")) {
            return Aufloesung::offen(
                format!("Präfix „{praefix}“ kommt in der Satzung nicht vor"),
                None,
                explizit,
            );
        }
        if !explizit && let Some(h) = ausserhalb_folge(&s.index, &r.einheit) {
            return Aufloesung::offen(h, None, false);
        }
        if r.pfad.nummer.as_deref().is_some_and(|n| n.contains('.')) {
            return Aufloesung::offen(
                "Dezimalnummerierung („Nr. 3.5“) ist nicht modelliert".into(),
                None,
                explizit,
            );
        }
        Aufloesung {
            ziel_slug: Some(eigen.to_string()),
            ebene: ZielEbene::Intern,
            bezeichnung: None,
            explizit,
            hinweis: None,
        }
    };
    match &r.bezeichnung {
        Bezeichnung::Implizit => {
            let nach = &text[r.end.min(text.len())..];
            match nachgestellt(nach, reg, eigen) {
                Some(Nachgestellt::Aufgeloest(sl, name)) => Aufloesung {
                    ebene: ebene_von(&sl, eigen),
                    ziel_slug: Some(sl),
                    bezeichnung: Some(name),
                    explizit: true,
                    hinweis: Some("Bezeichnung nachgestellt (ohne Artikel)".into()),
                },
                Some(Nachgestellt::Unaufgeloest(name)) => Aufloesung::offen(
                    format!("nachgestellte Bezeichnung „{name}“ nicht eindeutig im Register"),
                    Some(name),
                    true,
                ),
                None => intern(false),
            }
        }
        Bezeichnung::Dieses(_) => intern(true),
        _ => match &r.ziel_slug {
            Some(sl) => Aufloesung {
                ebene: ebene_von(sl, eigen),
                ziel_slug: Some(sl.clone()),
                bezeichnung,
                explizit: true,
                hinweis: None,
            },
            None => Aufloesung {
                ziel_slug: None,
                ebene: r.ziel_ebene,
                bezeichnung,
                explizit: true,
                hinweis: None,
            },
        },
    }
}

/// Verweisketten („§ 52 Abs. 3 Nr. 9 i.V.m. § 42 Abs. 1 Waffengesetz“, „Art. 12 Abs. 3 BayNatSchG
/// i.V.m. Art. 9“): ein impliziter Verweis neben einem ausdrücklich externen bleibt offen.
fn ketten_pruefen(rv: &[RohVerweis], aufl: &mut [Aufloesung], text: &str, eigen: &str) {
    let extern_explizit = |a: &Aufloesung| {
        a.explizit && (a.ziel_slug.as_deref() != Some(eigen) || a.ziel_slug.is_none())
    };
    let zwischen = |i: usize, j: usize| {
        let a = rv[i].end.min(text.len());
        let b = rv[j].start.min(text.len()).max(a);
        KETTE.is_match(&text[a..b])
    };
    let implizit_intern = |a: &Aufloesung| !a.explizit && a.ziel_slug.as_deref() == Some(eigen);
    // rückwärts: nachgestellte Bezeichnung gilt für die ganze Kette davor
    let mut kette = vec![false; rv.len()];
    for i in (0..rv.len()).rev() {
        if !implizit_intern(&aufl[i]) || i + 1 >= rv.len() || !zwischen(i, i + 1) {
            continue;
        }
        if extern_explizit(&aufl[i + 1]) || kette[i + 1] {
            let name = aufl[i + 1]
                .bezeichnung
                .clone()
                .unwrap_or_else(|| "?".into());
            aufl[i] = Aufloesung::offen(
                format!(
                    "Verweiskette mit nachgestellter Bezeichnung „{name}“; Ziel nicht eindeutig"
                ),
                None,
                false,
            );
            kette[i] = true;
        }
    }
    // vorwärts: „Art. 12 Abs. 3 BayNatSchG i.V.m. Art. 9“
    for i in 1..rv.len() {
        if implizit_intern(&aufl[i]) && zwischen(i - 1, i) && extern_explizit(&aufl[i - 1]) {
            aufl[i] = Aufloesung::offen(
                "Verweiskette nach ausdrücklich externem Verweis; Ziel nicht eindeutig".into(),
                None,
                false,
            );
        }
    }
}

/// Rust-Spiegel von `pruefeVerweisDreistufig`: wie `pruefe_verweis_in`, zusätzlich mit
/// Landesrecht als prüfbarer Zielebene.
pub fn pruefe_dreistufig(idx: &NormIndex, v: &Verweis) -> PruefStatus {
    if v.zeitbindung != Zeitbindung::Dynamisch {
        return PruefStatus::DatenlageOffen;
    }
    match v.ziel_ebene {
        ZielEbene::Intern | ZielEbene::ExternBund | ZielEbene::Land => {
            if v.ziel_slug.as_deref() == Some(idx.gii_slug.as_str()) {
                pruefe_pfad(idx, &v.ziel_einheit, &v.ziel_pfad)
            } else {
                PruefStatus::DatenlageOffen
            }
        }
        _ => PruefStatus::DatenlageOffen,
    }
}

/// Rust-Spiegel von `pruefeErlass`.
pub fn pruefe_erlass(e: Option<&ToterErlass>, zeit: &Zeitbindung, stichtag: u32) -> PruefStatus {
    if *zeit != Zeitbindung::Dynamisch {
        return PruefStatus::DatenlageOffen;
    }
    match e {
        None => PruefStatus::DatenlageOffen,
        Some(e) if e.aufgehoben_ab <= stichtag => PruefStatus::ZielAufgehoben,
        Some(_) => PruefStatus::ZielVorhanden,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, PartialOrd, Ord)]
pub enum Stufe {
    Muenchen,
    Bayern,
    Bund,
    Unaufgeloest,
    Eu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, PartialOrd, Ord)]
pub enum Kategorie {
    IntraBussgeld,
    IntraVerweis,
    /// München → andere Münchner Satzung (Querverweis im Stadtrecht).
    StadtrechtBussgeld,
    StadtrechtVerweis,
    LandBussgeld,
    LandVerweis,
    BundBussgeld,
    BundVerweis,
    AufgehobenesGesetzBussgeld,
    AufgehobenesGesetz,
}

impl Kategorie {
    fn rang(self) -> u8 {
        match self {
            Self::IntraBussgeld => 0,
            Self::StadtrechtBussgeld => 1,
            Self::AufgehobenesGesetzBussgeld => 2,
            Self::LandBussgeld => 3,
            Self::BundBussgeld => 4,
            Self::AufgehobenesGesetz => 5,
            Self::LandVerweis => 6,
            Self::BundVerweis => 7,
            Self::StadtrechtVerweis => 8,
            Self::IntraVerweis => 9,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, PartialOrd, Ord)]
pub enum Konfidenz {
    Hoch,
    Mittel,
    Niedrig,
}

#[derive(Debug, Clone, Serialize)]
pub struct ZielInfo {
    pub stufe: Stufe,
    pub slug: String,
    pub bezeichnung: String,
    pub einheit: String,
    pub pfad: String,
    pub source_sha256: String,
    pub fassung_stand: String,
    pub vollstaendig: bool,
    pub detail: String,
    /// Für Landesrecht: Datei der Zieleinheit und deren SHA-256.
    pub datei: Option<String>,
    pub datei_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ErlassInfo {
    pub id: String,
    pub name: String,
    pub aufgehoben_ab: u32,
    pub nachfolger: String,
    pub beleg: String,
    pub nennungsart: Nennungsart,
}

/// Ergebnis der Rohbyte-Gegenprobe (Schritt C).
#[derive(Debug, Clone, Serialize)]
pub struct Gegenprobe {
    pub rohtext_an_span: String,
    pub fundtext_an_span: bool,
    pub tabelle: bool,
    pub bereichsangabe: bool,
    pub statische_fassung_in_der_naehe: bool,
    pub plausibel: bool,
    pub grund: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Befund {
    pub id: String,
    pub kategorie: Kategorie,
    pub konfidenz: Konfidenz,
    pub status: PruefStatus,
    pub satzung_nr: String,
    pub satzung_slug: String,
    pub satzung_kurztitel: String,
    pub satzung_titel: String,
    pub quelle_url: String,
    pub source_path: String,
    pub source_sha256: String,
    pub fassung_gueltig_ab: String,
    pub einheit: String,
    pub pfad: Pfad,
    pub stelle: String,
    pub bereich: Bereich,
    pub bussgeld: bool,
    pub byte_span: (usize, usize),
    pub fundtext: String,
    pub zitat: String,
    pub zeitbindung: Zeitbindung,
    pub funktion: VerweisFunktion,
    pub ziel: Option<ZielInfo>,
    pub erlass: Option<ErlassInfo>,
    pub gegenbeleg: Gegenbeleg,
    pub gegenprobe: Option<Gegenprobe>,
    /// Wer die Vorschrift erlassen hat; bei fremder Behörde kein Münchner Satzungsfehler.
    pub erlassbehoerde: Erlassbehoerde,
    /// Urteil aus dem Register live geprüfter Befunde, falls vorhanden.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audit: Option<crate::audit::Vermerk>,
    pub lean_modul: Option<String>,
    #[serde(skip)]
    pub verweis: Option<Verweis>,
}

/// Jeder extrahierte Verweis (auch intakte) für Statistik und Blast-Radius.
#[derive(Debug, Clone)]
pub struct VerweisEintrag {
    pub satzung: String,
    pub bereich: Bereich,
    pub stufe: Stufe,
    pub ziel_slug: Option<String>,
    pub ziel_einheit: String,
    pub bezeichnung: Option<String>,
    pub status: PruefStatus,
    pub statisch: bool,
    pub bussgeld: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Nennung {
    pub satzung_nr: String,
    pub satzung_slug: String,
    pub erlass: String,
    pub art: Nennungsart,
    pub bereich: Bereich,
    pub byte_span: (usize, usize),
    pub zitat: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DmEintrag {
    pub satzung_nr: String,
    pub satzung_slug: String,
    pub quelle_url: String,
    pub einheit: String,
    pub bereich: Bereich,
    pub bussgeld: bool,
    pub byte_span: (usize, usize),
    pub betrag: String,
    pub dm_cent: Option<u64>,
    pub euro_cent: Option<u64>,
    pub zitat: String,
    pub gegenbeleg: Gegenbeleg,
}

pub struct Kontext<'a> {
    pub reg: &'a GesetzRegistry,
    pub bayern: HashMap<String, &'a Landesgesetz>,
    /// Indizes aller Münchner Satzungen (für Querverweise im Stadtrecht).
    pub muenchen: HashMap<String, &'a NormIndex>,
    pub bund: &'a (dyn Fn(&str) -> Option<&'a NormIndex> + Sync),
}

impl<'a> Kontext<'a> {
    fn ziel_index(&self, satzung: &'a Satzung, slug: &str) -> Option<&'a NormIndex> {
        if slug == satzung.index.gii_slug {
            Some(&satzung.index)
        } else if ist_muenchen(slug) {
            self.muenchen.get(slug).copied()
        } else if ist_bayern(slug) {
            self.bayern.get(slug).map(|g| &g.index)
        } else {
            (self.bund)(slug)
        }
    }
}

pub fn stufe_von(slug: Option<&str>, ebene: ZielEbene) -> Stufe {
    match (slug, ebene) {
        (_, ZielEbene::Eu) => Stufe::Eu,
        (Some(s), _) if ist_muenchen(s) => Stufe::Muenchen,
        (Some(s), _) if ist_bayern(s) => Stufe::Bayern,
        (Some(_), _) => Stufe::Bund,
        (None, _) => Stufe::Unaufgeloest,
    }
}

static STATISCH_NACH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:\([^()]{1,40}\)\s*)?,?\s*(?:in der Fassung(?: der Bekanntmachung| des [^,;]{1,60}?)? vom \d{1,2}\.\s?(?:\d{1,2}\.|[A-Za-zä]+)\s?\d{2,4}|vom \d{1,2}\.\s?(?:\d{1,2}\.|[A-Za-zä]+)\s?\d{4}|in der (?:am|bis zum|vor dem|ab dem|seit dem) [^,;]{1,40}? (?:geltenden|gültigen) Fassung|a\.\s?F\.|alter Fassung)").unwrap()
});
static DYNAMISCH_NACH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:\([^()]{1,40}\)\s*)?,?\s*in (?:der|ihrer|seiner) jeweils (?:geltenden|gültigen) Fassung").unwrap()
});
static HISTORISCH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:ehemals|ehemalig\w*|vormals|alte[rn]? Fassung|a\. ?F\.|gegenstandslos|bisherige[rn]?|bis zum Inkrafttreten)\b").unwrap()
});
static FUSSNOTE_MARKER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(\d{1,3})\]").unwrap());
static FUSSNOTE_WEG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)gegenstandslos|außer Kraft|aufgehoben|überholt").unwrap());
static ZIFFERN_SPACE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:§|Art\.)\s?\d{1,3} [a-z]").unwrap());

/// Zeitbindung eines Münchner Verweises: Eingangsformel und Vorspann sind historisch
/// (Rechtsgrundlage bei Erlass); ein Datum oder „a. F.“ hinter der Bezeichnung macht statisch.
fn zeitbindung(st: &Stelle, r: &RohVerweis, text: &str) -> Zeitbindung {
    if matches!(st.bereich, Bereich::Eingangsformel | Bereich::Vorspann) {
        return Zeitbindung::Statisch("Eingangsformel: Rechtsgrundlage bei Erlass".into());
    }
    let nach = &text[r.end.min(text.len())..];
    if let Some(m) = STATISCH_NACH.find(nach) {
        return Zeitbindung::Statisch(clean_ws(m.as_str()));
    }
    if DYNAMISCH_NACH.is_match(nach) {
        return Zeitbindung::Dynamisch;
    }
    r.zeitbindung.clone()
}

fn funktion(st: &Stelle, r: &RohVerweis) -> VerweisFunktion {
    if st.bussgeld && r.kontext.entgegen {
        VerweisFunktion::BlankettBussgeld
    } else if r.kontext.auf_grund || st.bussgeld && r.kontext.nach_satzanfang {
        VerweisFunktion::Rechtsgrund
    } else if r.kontext.entsprechend {
        VerweisFunktion::EntsprechendeAnwendung
    } else if r.kontext.geahndet || st.bussgeld {
        VerweisFunktion::Rechtsgrund
    } else {
        VerweisFunktion::Sonstig
    }
}

/// Beschreibung dessen, was am Ziel tatsächlich vorhanden ist.
pub fn ziel_detail(idx: &NormIndex, einheit: &str, p: &Pfad) -> String {
    match idx.einheit(einheit) {
        None => {
            let nachbarn: Vec<&str> = idx
                .einheiten
                .iter()
                .filter(|e| {
                    e.enbez.split(' ').next() == einheit.split(' ').next()
                        && e.enbez
                            .trim_start_matches(|c: char| !c.is_ascii_digit())
                            .chars()
                            .take_while(|c| c.is_ascii_digit())
                            .collect::<String>()
                            == einheit
                                .trim_start_matches(|c: char| !c.is_ascii_digit())
                                .chars()
                                .take_while(|c| c.is_ascii_digit())
                                .collect::<String>()
                })
                .map(|e| e.enbez.as_str())
                .take(6)
                .collect();
            let letzte = idx
                .einheiten
                .iter()
                .rev()
                .find(|e| e.enbez.starts_with("§ ") || e.enbez.starts_with("Art. "));
            format!(
                "{einheit} existiert nicht ({} Einheiten{}{})",
                idx.einheiten.len(),
                letzte
                    .map(|e| format!(", letzte {}", e.enbez))
                    .unwrap_or_default(),
                if nachbarn.is_empty() {
                    String::new()
                } else {
                    format!(", verwandt: {}", nachbarn.join(", "))
                }
            )
        }
        Some(e) if e.status == EinheitStatus::Weggefallen => {
            format!("{} ist aufgehoben ({})", e.enbez, clean_ws(&e.enbez_roh))
        }
        Some(e) => {
            let abs: Vec<String> = e
                .gliederung
                .iter()
                .map(|a| {
                    let mut s = if a.label.is_empty() {
                        "(ungezählt)".to_string()
                    } else {
                        format!("({})", a.label)
                    };
                    if a.status == EinheitStatus::Weggefallen {
                        s.push_str(" aufgehoben");
                    }
                    if p.absatz.as_deref() == Some(a.label.as_str()) || p.absatz.is_none() {
                        let n: Vec<String> = a
                            .nummern
                            .iter()
                            .map(|n| {
                                if n.status == EinheitStatus::Weggefallen {
                                    format!("{} (aufgehoben)", n.label)
                                } else {
                                    n.label.clone()
                                }
                            })
                            .collect();
                        if !n.is_empty() {
                            s.push_str(&format!(" Nr. {}", n.join(", ")));
                        }
                    }
                    s
                })
                .collect();
            format!("{} hat: {}", e.enbez, abs.join("; "))
        }
    }
}

/// Satzungsweiter Herausgeberhinweis: Titel-Fußnote „gegenstandslos“ (A16, A17).
fn titel_gegenbeleg(satzung: &Satzung) -> Option<Gegenbeleg> {
    satzung
        .titel_hinweis
        .as_ref()
        .map(|h| Gegenbeleg::HerausgeberHinweis(ausschnitt(h, 0, 280).to_string()))
}

/// Fremde Erlassbehörde: höchstens „Mittel“ — der Befund trifft nicht den Münchner
/// Satzungsgeber.
fn fremd_gedeckelt(s: &Satzung, k: Konfidenz) -> Konfidenz {
    if s.erlassbehoerde.fremd && k == Konfidenz::Hoch {
        Konfidenz::Mittel
    } else {
        k
    }
}

fn gegenbeleg_fuer(satzung: &Satzung, st: &Stelle, satz: &str, ziel: &str) -> Gegenbeleg {
    if let Some(g) = titel_gegenbeleg(satzung) {
        return g;
    }
    if let Some(f) = erlasse::LANDES_FORTGELTUNG
        .iter()
        .find(|f| f.ziel_slug == ziel && satzung.vom.as_deref().is_some_and(|v| v < f.erlassen_vor))
    {
        return Gegenbeleg::Fortgeltungsanordnung(format!(
            "{} (Satzung vom {}, vor {}): „{}“",
            f.beleg,
            satzung.vom.as_deref().unwrap_or("?"),
            f.erlassen_vor,
            f.wortlaut
        ));
    }
    if HISTORISCH.is_match(satz) {
        return Gegenbeleg::HerausgeberHinweis(format!(
            "historische Wendung im Satz: „{}“",
            ausschnitt(satz, 0, 200)
        ));
    }
    for m in FUSSNOTE_MARKER.captures_iter(&st.norm.text) {
        let marke = format!("[{}]", &m[1]);
        if let Some(f) = satzung
            .stellen
            .iter()
            .find(|s| s.bereich == Bereich::Fussnote && s.norm.text.starts_with(&marke))
            && FUSSNOTE_WEG.is_match(&f.norm.text)
        {
            return Gegenbeleg::HerausgeberHinweis(format!(
                "Fußnote {marke}: {}",
                ausschnitt(&f.norm.text, 0, 240)
            ));
        }
    }
    Gegenbeleg::Keiner
}

/// Text einer Stelle für die Zitationsanalyse: „Art. 20 a“ → „Art. 20a“ (Münchner Schreibweise),
/// mit Offset-Abbildung zurück auf die Rohbytes.
fn analysetext(st: &Stelle) -> (String, Vec<usize>) {
    let t = &st.norm.text;
    let mut weg: BTreeSet<usize> = BTreeSet::new();
    for m in ZIFFERN_SPACE.find_iter(t) {
        let buchstabe_ende = m.end();
        let naechstes = t[buchstabe_ende..].chars().next();
        if naechstes.is_none_or(|c| !c.is_alphabetic() && c != ')') {
            weg.insert(m.end() - 2);
        }
    }
    let mut out = String::with_capacity(t.len());
    let mut karte = Vec::with_capacity(t.len() + 1);
    for (i, c) in t.char_indices() {
        if weg.contains(&i) {
            continue;
        }
        let vor = out.len();
        out.push(c);
        for _ in vor..out.len() {
            karte.push(i);
        }
    }
    karte.push(t.len());
    (out, karte)
}

struct Lauf<'a> {
    verweise: Vec<VerweisEintrag>,
    befunde: Vec<Befund>,
    nennungen: Vec<Nennung>,
    dm: Vec<DmEintrag>,
    unaufgeloest: Vec<String>,
    _p: std::marker::PhantomData<&'a ()>,
}

#[allow(clippy::too_many_arguments)]
fn befund_basis(
    s: &Satzung,
    st: &Stelle,
    id: String,
    kategorie: Kategorie,
    konfidenz: Konfidenz,
    status: PruefStatus,
    span: (usize, usize),
    fundtext: String,
    zitat: String,
    zeit: Zeitbindung,
    funktion: VerweisFunktion,
    gegenbeleg: Gegenbeleg,
) -> Befund {
    Befund {
        id,
        kategorie,
        konfidenz,
        status,
        satzung_nr: s.nr.clone(),
        satzung_slug: s.slug.clone(),
        satzung_kurztitel: s.kurztitel.clone(),
        satzung_titel: s.titel.clone(),
        quelle_url: s.quelle_url.clone(),
        source_path: s.source_path.clone(),
        source_sha256: s.source_sha256.clone(),
        fassung_gueltig_ab: s.gueltig_ab.clone(),
        einheit: st.einheit.clone(),
        pfad: st.pfad.clone(),
        stelle: format!("{}{}", st.einheit, st.pfad.anzeige())
            .trim()
            .to_string(),
        bereich: st.bereich,
        bussgeld: st.bussgeld,
        byte_span: span,
        fundtext,
        zitat,
        zeitbindung: zeit,
        funktion,
        ziel: None,
        erlass: None,
        gegenbeleg,
        gegenprobe: None,
        erlassbehoerde: s.erlassbehoerde.clone(),
        audit: None,
        lean_modul: None,
        verweis: None,
    }
}

fn scan_satzung<'a>(s: &'a Satzung, kx: &Kontext<'a>) -> Lauf<'a> {
    let mut lauf = Lauf {
        verweise: Vec::new(),
        befunde: Vec::new(),
        nennungen: Vec::new(),
        dm: Vec::new(),
        unaufgeloest: Vec::new(),
        _p: std::marker::PhantomData,
    };
    let eigen = s.index.gii_slug.clone();
    let mut gesehen: BTreeSet<String> = BTreeSet::new();
    for st in &s.stellen {
        let normativ = matches!(st.bereich, Bereich::Normtext | Bereich::Anlage);
        let eingang = matches!(st.bereich, Bereich::Eingangsformel | Bereich::Vorspann);
        // --- Aufgehobene Gesetze (Volltext) ---
        for t in erlasse::treffer(&st.norm.text) {
            let (a, b) = satz_um(&st.norm.text, t.start, t.ende, 400);
            let satz = &st.norm.text[a..b];
            let rel = erlasse::ErlassTreffer {
                erlass: t.erlass,
                start: t.start - a,
                ende: t.ende - a,
            };
            let art = erlasse::bewerten(&rel, satz, normativ, eingang);
            let span = st.norm.roh_span(t.start, t.ende);
            lauf.nennungen.push(Nennung {
                satzung_nr: s.nr.clone(),
                satzung_slug: s.slug.clone(),
                erlass: t.erlass.id.into(),
                art,
                bereich: st.bereich,
                byte_span: span,
                zitat: clean_ws(satz),
            });
            if !art.ist_befund() {
                continue;
            }
            let id = format!("muc_{}:{}#erlass:{}", s.slug, st.einheit, t.erlass.id);
            if !gesehen.insert(id.clone()) {
                continue;
            }
            let zeit = Zeitbindung::Dynamisch;
            let status = pruefe_erlass(Some(t.erlass), &zeit, STICHTAG);
            let gegenbeleg = match (titel_gegenbeleg(s), t.erlass.fortgeltung) {
                (Some(g), _) => g,
                (None, Some(f)) => Gegenbeleg::Fortgeltungsanordnung(f.into()),
                (None, None) => Gegenbeleg::Keiner,
            };
            let konfidenz = if !matches!(gegenbeleg, Gegenbeleg::Keiner) {
                Konfidenz::Niedrig
            } else if st.bereich == Bereich::Normtext {
                Konfidenz::Hoch
            } else {
                Konfidenz::Mittel
            };
            let konfidenz = fremd_gedeckelt(s, konfidenz);
            let kategorie = if st.bussgeld {
                Kategorie::AufgehobenesGesetzBussgeld
            } else {
                Kategorie::AufgehobenesGesetz
            };
            let mut b = befund_basis(
                s,
                st,
                id,
                kategorie,
                konfidenz,
                status,
                span,
                st.norm.text[t.start..t.ende].to_string(),
                clean_ws(satz),
                zeit,
                VerweisFunktion::Sonstig,
                gegenbeleg,
            );
            b.erlass = Some(ErlassInfo {
                id: t.erlass.id.into(),
                name: t.erlass.name.into(),
                aufgehoben_ab: t.erlass.aufgehoben_ab,
                nachfolger: t.erlass.nachfolger.into(),
                beleg: t.erlass.beleg.into(),
                nennungsart: art,
            });
            lauf.befunde.push(b);
        }
        // --- DM-Altbeträge ---
        if normativ {
            for d in erlasse::dm_betraege(&st.norm.text) {
                let (a, b) = satz_um(&st.norm.text, d.start, d.ende, 300);
                lauf.dm.push(DmEintrag {
                    satzung_nr: s.nr.clone(),
                    satzung_slug: s.slug.clone(),
                    quelle_url: s.quelle_url.clone(),
                    einheit: st.einheit.clone(),
                    bereich: st.bereich,
                    bussgeld: st.bussgeld,
                    byte_span: st.norm.roh_span(d.start, d.ende),
                    betrag: d.text.clone(),
                    dm_cent: d.dm_cent,
                    euro_cent: d.euro_cent,
                    zitat: clean_ws(&st.norm.text[a..b]),
                    gegenbeleg: Gegenbeleg::Entsprechungsklausel(
                        "Art. 14 VO (EG) Nr. 974/98: Bezugnahmen auf DM gelten als Bezugnahmen auf Euro zum Kurs 1 EUR = 1,95583 DM (Art. 1 VO (EG) Nr. 2866/98)".into(),
                    ),
                });
            }
        }
        if matches!(st.bereich, Bereich::Begruendung | Bereich::Fussnote) {
            continue;
        }
        // --- Verweise ---
        let (text, karte) = analysetext(st);
        let roh_verweise = extrahiere(&text, Some(kx.reg), &eigen);
        let mut aufl: Vec<Aufloesung> = roh_verweise
            .iter()
            .map(|r| aufloesen(s, st, r, &text, kx.reg, &eigen))
            .collect();
        ketten_pruefen(&roh_verweise, &mut aufl, &text, &eigen);
        for (r, a) in roh_verweise.iter().zip(aufl) {
            let roh_start = karte[r.start.min(karte.len() - 1)];
            let roh_ende = karte[r.end.min(karte.len() - 1)];
            let span = st.norm.roh_span(roh_start, roh_ende);
            let Aufloesung {
                ziel_slug,
                ebene,
                bezeichnung,
                hinweis,
                explizit,
            } = a;
            let zeit = zeitbindung(st, r, &text);
            let funk = funktion(st, r);
            let stufe = stufe_von(ziel_slug.as_deref(), ebene);
            if stufe == Stufe::Unaufgeloest
                && let Some(b) = &bezeichnung
            {
                lauf.unaufgeloest.push(b.clone());
            }
            let (z0, z1) = satz_um(&text, r.start, r.end, 360);
            let zitat = clean_ws(&text[z0..z1]);
            let quelle = s.index.ort(&st.einheit, st.pfad.clone(), span);
            let idx = ziel_slug.as_deref().and_then(|sl| kx.ziel_index(s, sl));
            let roh_pfad = Pfad {
                satz_heuristik: None,
                ..r.pfad.clone()
            };
            let ziel_pfad = idx
                .and_then(|i| pfad_umdeuten(i, &r.einheit, &roh_pfad))
                .unwrap_or(roh_pfad);
            let v = Verweis {
                quelle,
                zitat: zitat.clone(),
                fundtext: r.fundtext.clone(),
                ziel_slug: ziel_slug.clone(),
                ziel_bezeichnung: bezeichnung.clone(),
                ziel_einheit: r.einheit.clone(),
                ziel_pfad,
                ziel_ebene: ebene,
                zeitbindung: zeit.clone(),
                funktion: funk,
                entgegen: r.kontext.entgegen,
                bezeichnung_uebertragen: r.bezeichnung_uebertragen,
            };
            let status = idx
                .map(|i| pruefe_dreistufig(i, &v))
                .unwrap_or(PruefStatus::DatenlageOffen);
            lauf.verweise.push(VerweisEintrag {
                satzung: s.slug.clone(),
                bereich: st.bereich,
                stufe,
                ziel_slug: ziel_slug.clone(),
                ziel_einheit: r.einheit.clone(),
                bezeichnung: bezeichnung.clone(),
                status,
                statisch: matches!(zeit, Zeitbindung::Statisch(_)),
                bussgeld: st.bussgeld,
            });
            if !status.ist_bruch() {
                continue;
            }
            let idx = idx.expect("Bruch nur mit Zielindex");
            let fremd = idx.gii_slug != eigen;
            let kategorie = match (stufe, st.bussgeld) {
                (Stufe::Muenchen, true) if fremd => Kategorie::StadtrechtBussgeld,
                (Stufe::Muenchen, false) if fremd => Kategorie::StadtrechtVerweis,
                (Stufe::Muenchen, true) => Kategorie::IntraBussgeld,
                (Stufe::Muenchen, false) => Kategorie::IntraVerweis,
                (Stufe::Bayern, true) => Kategorie::LandBussgeld,
                (Stufe::Bayern, false) => Kategorie::LandVerweis,
                (_, true) => Kategorie::BundBussgeld,
                (_, false) => Kategorie::BundVerweis,
            };
            let mut gegenbeleg = gegenbeleg_fuer(s, st, &zitat, &idx.gii_slug);
            // Mehrdeutige Aufzählung wie „Art. 2, Abs. 2, 22 und 23 BayStatG“: folgt auf eine
            // Absatzangabe eine hohe Zahl, die im Zielgesetz als eigener Artikel / Paragraf
            // existiert (z. B. Art. 22, Art. 23), ist ein Absatz-Sprung ein Parser-Fehlalarm.
            if matches!(gegenbeleg, Gegenbeleg::Keiner)
                && status == PruefStatus::ZielFehltInVollstaendigemDokument
                && v.ziel_pfad.nummer.is_none()
                && let Some(abs) = v.ziel_pfad.absatz.as_deref()
                && let Some(prefix) = r.einheit.split_whitespace().next()
            {
                let alt = format!("{prefix} {abs}");
                let direkt_genannt = r.fundtext.contains(&format!("Abs. {abs}"))
                    || r.fundtext.contains(&format!("Absatz {abs}"));
                if !direkt_genannt
                    && alt != r.einheit
                    && idx
                        .einheit(&alt)
                        .is_some_and(|e| e.status == EinheitStatus::Aktiv)
                {
                    gegenbeleg = Gegenbeleg::HerausgeberHinweis(format!(
                        "Mehrdeutige Aufzählung im Wortlaut: „{}“ meint mutmaßlich {} (aktiv im Zielgesetz), nicht {} Abs. {}.",
                        r.fundtext, alt, r.einheit, abs
                    ));
                }
            }
            let konfidenz = if !matches!(gegenbeleg, Gegenbeleg::Keiner)
                || st.bereich == Bereich::Anlage
                || r.bezeichnung_uebertragen
            {
                Konfidenz::Niedrig
            } else if st.bussgeld
                && matches!(
                    funk,
                    VerweisFunktion::BlankettBussgeld | VerweisFunktion::Rechtsgrund
                )
            {
                Konfidenz::Hoch
            } else if matches!(stufe, Stufe::Bayern | Stufe::Bund)
                && explizit
                && st.bereich == Bereich::Normtext
                && !matches!(zeit, Zeitbindung::Statisch(_))
                && idx.vollstaendig
            {
                // Ausdrücklich benanntes Landes- oder Bundesgesetz, dynamisch zitiert, Ziel
                // vollständig: die zitierte Stelle gibt es im geltenden Text nicht (mehr).
                Konfidenz::Hoch
            } else {
                Konfidenz::Mittel
            };
            let konfidenz = fremd_gedeckelt(s, konfidenz);
            let ziel_pfad_anz = v.ziel_pfad.anzeige();
            let id = format!(
                "muc_{}:{}{}->{}:{}{}",
                s.slug,
                st.einheit,
                st.pfad.anzeige(),
                ziel_slug.as_deref().unwrap_or("?"),
                r.einheit,
                ziel_pfad_anz
            );
            if !gesehen.insert(id.clone()) {
                continue;
            }
            let datei = ist_bayern(&idx.gii_slug)
                .then(|| kx.bayern.get(&idx.gii_slug))
                .flatten()
                .and_then(|g| g.einheit_dateien.get(&r.einheit));
            let mut b = befund_basis(
                s,
                st,
                id,
                kategorie,
                konfidenz,
                status,
                span,
                r.fundtext.clone(),
                zitat,
                zeit,
                funk,
                gegenbeleg,
            );
            b.ziel = Some(ZielInfo {
                stufe,
                slug: idx.gii_slug.clone(),
                bezeichnung: idx.jurabk.clone(),
                einheit: r.einheit.clone(),
                pfad: ziel_pfad_anz,
                source_sha256: idx.source_sha256.clone(),
                fassung_stand: idx.fassung_stand.clone(),
                vollstaendig: idx.vollstaendig,
                detail: match &hinweis {
                    Some(h) => format!("{} [{h}]", ziel_detail(idx, &r.einheit, &v.ziel_pfad)),
                    None => ziel_detail(idx, &r.einheit, &v.ziel_pfad),
                },
                datei: datei.map(|d| d.datei.clone()),
                datei_sha256: datei.map(|d| d.datei_sha256.clone()),
            });
            b.verweis = Some(v);
            lauf.befunde.push(b);
        }
    }
    lauf
}

/// Schritt C: Gegenprobe jedes Befunds gegen die Rohbytes der Quelldatei.
pub fn gegenprobe(s: &Satzung, b: &Befund) -> Gegenprobe {
    let (a, e) = b.byte_span;
    let roh = s.roh.get(a..e).unwrap_or("");
    let norm = |x: &str| {
        clean_ws(&x.replace(['\u{a0}', '\u{202f}'], " "))
            .replace(' ', "")
            .to_lowercase()
    };
    let fundtext_an_span = !roh.is_empty() && norm(roh).contains(&norm(&b.fundtext));
    let zeile_start = s.roh[..a].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let zeile_ende = s.roh[e..].find('\n').map(|i| e + i).unwrap_or(s.roh.len());
    let zeile = &s.roh[zeile_start..zeile_ende];
    // Word-HTML-Tabellen: Zellen stehen auf eigenen Zeilen zwischen „|“-Zeilen.
    let vorige = s.roh[..zeile_start]
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("");
    let naechste = s.roh[zeile_ende..]
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("");
    let tabelle = crate::gliederung::ist_tabellenzeile(zeile)
        || vorige.trim() == "|"
        || naechste.trim() == "|";
    let bereichsangabe = b.fundtext.contains(" bis ") || b.fundtext.contains(" - ");
    let nach = ausschnitt(&s.roh, e, e + 80);
    let statische_fassung_in_der_naehe = STATISCH_NACH.is_match(nach);
    let mut gruende = Vec::new();
    if !fundtext_an_span {
        gruende.push("Fundtext nicht an der Byte-Stelle");
    }
    if tabelle {
        gruende.push("Tabellenzeile");
    }
    if statische_fassung_in_der_naehe && b.erlass.is_none() {
        gruende.push("statische Fassungsangabe direkt dahinter");
    }
    if bereichsangabe && b.kategorie != Kategorie::AufgehobenesGesetz {
        gruende.push("Bereichsangabe (nur Endpunkte geprüft)");
    }
    let plausibel = gruende.is_empty();
    Gegenprobe {
        rohtext_an_span: roh.to_string(),
        fundtext_an_span,
        tabelle,
        bereichsangabe,
        statische_fassung_in_der_naehe,
        plausibel,
        grund: if plausibel {
            "Rohbytes bestätigen Fundtext; keine Tabelle, kein Bereich, keine statische Fassung"
                .into()
        } else {
            gruende.join("; ")
        },
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct BlastGesetz {
    pub stufe: Stufe,
    pub slug: String,
    pub bezeichnung: String,
    pub satzungen: usize,
    pub satzungen_normtext: usize,
    pub satzungen_eingangsformel: usize,
    pub satzungen_bussgeld: usize,
    pub verweise: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct BlastNorm {
    pub stufe: Stufe,
    pub slug: String,
    pub bezeichnung: String,
    pub einheit: String,
    pub satzungen: usize,
    pub verweise: usize,
    /// Status der Einheit selbst im aktuellen Index (ohne Absatzpfad).
    pub status_heute: PruefStatus,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct BlastRadius {
    pub bayern_gesetze: Vec<BlastGesetz>,
    pub bund_gesetze: Vec<BlastGesetz>,
    /// Gesetzesfamilien als Vereinigungsmenge der Satzungen (SGB: alle Bücher zusammen).
    pub bund_familien: Vec<BlastGesetz>,
    pub bayern_normen: Vec<BlastNorm>,
    pub bund_normen: Vec<BlastNorm>,
}

pub struct ScanErgebnis {
    pub verweise: Vec<VerweisEintrag>,
    pub befunde: Vec<Befund>,
    pub nennungen: Vec<Nennung>,
    pub dm: Vec<DmEintrag>,
    pub unaufgeloest: Vec<(String, usize)>,
    pub blast: BlastRadius,
}

pub fn scannen<'a>(satzungen: &'a [Satzung], kx: &Kontext<'a>) -> ScanErgebnis {
    let laeufe: Vec<Lauf<'_>> = satzungen.par_iter().map(|s| scan_satzung(s, kx)).collect();
    let mut verweise = Vec::new();
    let mut befunde = Vec::new();
    let mut nennungen = Vec::new();
    let mut dm = Vec::new();
    let mut unauf: BTreeMap<String, usize> = BTreeMap::new();
    for l in laeufe {
        verweise.extend(l.verweise);
        befunde.extend(l.befunde);
        nennungen.extend(l.nennungen);
        dm.extend(l.dm);
        for u in l.unaufgeloest {
            *unauf.entry(u).or_default() += 1;
        }
    }
    let nach_slug: HashMap<&str, &Satzung> =
        satzungen.iter().map(|s| (s.slug.as_str(), s)).collect();
    for b in &mut befunde {
        if let Some(s) = nach_slug.get(b.satzung_slug.as_str()) {
            b.gegenprobe = Some(gegenprobe(s, b));
            if !b.gegenprobe.as_ref().unwrap().plausibel {
                b.konfidenz = Konfidenz::Niedrig;
            }
        }
    }
    befunde.sort_by(|a, b| {
        (
            a.konfidenz,
            a.kategorie.rang(),
            &a.satzung_slug,
            a.byte_span,
        )
            .cmp(&(
                b.konfidenz,
                b.kategorie.rang(),
                &b.satzung_slug,
                b.byte_span,
            ))
    });
    let mut unaufgeloest: Vec<(String, usize)> = unauf.into_iter().collect();
    unaufgeloest.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let blast = blast_radius(&verweise, kx);
    ScanErgebnis {
        verweise,
        befunde,
        nennungen,
        dm,
        unaufgeloest,
        blast,
    }
}

/// Bundesgesetzfamilien, deren Bücher im GII-Korpus eigene Kennungen tragen (`sgb_1` … `sgb_12`).
const BUND_FAMILIEN: &[(&str, &str)] = &[("sgb_", "SGB (alle Bücher)")];

fn blast_radius(verweise: &[VerweisEintrag], kx: &Kontext<'_>) -> BlastRadius {
    #[derive(Default)]
    struct G {
        alle: BTreeSet<String>,
        normtext: BTreeSet<String>,
        eingang: BTreeSet<String>,
        bussgeld: BTreeSet<String>,
        verweise: usize,
    }
    let mut gesetze: BTreeMap<(Stufe, String), G> = BTreeMap::new();
    let mut normen: BTreeMap<(Stufe, String, String), (BTreeSet<String>, usize)> = BTreeMap::new();
    for v in verweise {
        let Some(slug) = &v.ziel_slug else { continue };
        if !matches!(v.stufe, Stufe::Bayern | Stufe::Bund) {
            continue;
        }
        let g = gesetze.entry((v.stufe, slug.clone())).or_default();
        g.alle.insert(v.satzung.clone());
        g.verweise += 1;
        match v.bereich {
            Bereich::Eingangsformel | Bereich::Vorspann => {
                g.eingang.insert(v.satzung.clone());
            }
            _ => {
                g.normtext.insert(v.satzung.clone());
            }
        }
        if v.bussgeld {
            g.bussgeld.insert(v.satzung.clone());
        }
        let n = normen
            .entry((v.stufe, slug.clone(), v.ziel_einheit.clone()))
            .or_default();
        n.0.insert(v.satzung.clone());
        n.1 += 1;
    }
    let bez = |slug: &str| -> (String, Option<&NormIndex>) {
        let idx = if ist_bayern(slug) {
            kx.bayern.get(slug).map(|g| &g.index)
        } else {
            (kx.bund)(slug)
        };
        (
            idx.map(|i| i.jurabk.clone())
                .unwrap_or_else(|| slug.to_string()),
            idx,
        )
    };
    let mut out = BlastRadius::default();
    for (praefix, name) in BUND_FAMILIEN {
        let mut f = G::default();
        for (_, g) in gesetze
            .iter()
            .filter(|((st, sl), _)| *st == Stufe::Bund && sl.starts_with(praefix))
        {
            f.alle.extend(g.alle.iter().cloned());
            f.normtext.extend(g.normtext.iter().cloned());
            f.eingang.extend(g.eingang.iter().cloned());
            f.bussgeld.extend(g.bussgeld.iter().cloned());
            f.verweise += g.verweise;
        }
        out.bund_familien.push(BlastGesetz {
            stufe: Stufe::Bund,
            slug: praefix.trim_end_matches('_').to_string(),
            bezeichnung: name.to_string(),
            satzungen: f.alle.len(),
            satzungen_normtext: f.normtext.len(),
            satzungen_eingangsformel: f.eingang.len(),
            satzungen_bussgeld: f.bussgeld.len(),
            verweise: f.verweise,
        });
    }
    for ((stufe, slug), g) in &gesetze {
        let e = BlastGesetz {
            stufe: *stufe,
            slug: slug.clone(),
            bezeichnung: bez(slug).0,
            satzungen: g.alle.len(),
            satzungen_normtext: g.normtext.len(),
            satzungen_eingangsformel: g.eingang.len(),
            satzungen_bussgeld: g.bussgeld.len(),
            verweise: g.verweise,
        };
        if *stufe == Stufe::Bayern {
            out.bayern_gesetze.push(e);
        } else {
            out.bund_gesetze.push(e);
        }
    }
    for ((stufe, slug, einheit), (s, n)) in &normen {
        let (b, idx) = bez(slug);
        let e = BlastNorm {
            stufe: *stufe,
            slug: slug.clone(),
            bezeichnung: b,
            einheit: einheit.clone(),
            satzungen: s.len(),
            verweise: *n,
            status_heute: idx
                .map(|i| pruefe_pfad(i, einheit, &Pfad::default()))
                .unwrap_or(PruefStatus::DatenlageOffen),
        };
        if *stufe == Stufe::Bayern {
            out.bayern_normen.push(e);
        } else {
            out.bund_normen.push(e);
        }
    }
    let sortg = |v: &mut Vec<BlastGesetz>| {
        v.sort_by(|a, b| {
            b.satzungen
                .cmp(&a.satzungen)
                .then(b.verweise.cmp(&a.verweise))
                .then(a.slug.cmp(&b.slug))
        });
    };
    let sortn = |v: &mut Vec<BlastNorm>| {
        v.sort_by(|a, b| {
            b.satzungen
                .cmp(&a.satzungen)
                .then(b.verweise.cmp(&a.verweise))
                .then(a.slug.cmp(&b.slug))
                .then(a.einheit.cmp(&b.einheit))
        });
    };
    sortg(&mut out.bayern_gesetze);
    sortg(&mut out.bund_gesetze);
    sortn(&mut out.bayern_normen);
    sortn(&mut out.bund_normen);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stadtrecht::parse_satzung;

    #[test]
    fn intra_bussgeld_und_aufgehobenes_gesetz() {
        let roh = "# TestS\n\n- Stadtrecht Nr.: 42\n- Fassung gültig ab: 2020-01-01\n- Quelle: https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/42.html (x)\n\n---\n\nSatzung (Testsatzung - TestS)\n\nAufgrund des § 1 Abs. 9 der Testsatzung erlässt die Landeshauptstadt München folgende Satzung:\n\n§ 1 Pflichten\n\n(1) Eins.\n\n(2) Die Anmeldung nach dem Bayerischen Meldegesetz gilt als Anzeige.\n\n§ 2 Ordnungswidrigkeiten\n\nMit Geldbuße kann belegt werden, wer vorsätzlich entgegen § 1 Abs. 3 handelt oder entgegen § 1 Abs. 2 etwas unterlässt.\n";
        let s = parse_satzung(roh, "0042", "t.md").unwrap();
        let reg = GesetzRegistry::default();
        let leer = |_: &str| -> Option<&NormIndex> { None };
        let kx = Kontext {
            reg: &reg,
            bayern: HashMap::new(),
            muenchen: HashMap::new(),
            bund: &leer,
        };
        let e = scannen(std::slice::from_ref(&s), &kx);
        let intra: Vec<&Befund> = e
            .befunde
            .iter()
            .filter(|b| b.kategorie == Kategorie::IntraBussgeld)
            .collect();
        assert_eq!(intra.len(), 1, "{:#?}", e.befunde);
        let b = intra[0];
        assert_eq!(b.status, PruefStatus::ZielFehltInVollstaendigemDokument);
        assert_eq!(b.konfidenz, Konfidenz::Hoch);
        assert_eq!(&roh[b.byte_span.0..b.byte_span.1], "§ 1 Abs. 3");
        assert!(b.gegenprobe.as_ref().unwrap().plausibel);
        // Eingangsformel ist historisch: § 1 Abs. 9 wird nie als Bruch gewertet.
        assert!(!e.befunde.iter().any(|b| b.fundtext.contains("Abs. 9")));
        let erl: Vec<&Befund> = e
            .befunde
            .iter()
            .filter(|b| b.kategorie == Kategorie::AufgehobenesGesetz)
            .collect();
        assert_eq!(erl.len(), 1);
        assert_eq!(erl[0].status, PruefStatus::ZielAufgehoben);
        assert_eq!(
            &roh[erl[0].byte_span.0..erl[0].byte_span.1],
            "Bayerischen Meldegesetz"
        );
    }

    #[test]
    fn nachgestellte_gesetze_und_folgegrenze() {
        let roh = "# TestS\n\n- Stadtrecht Nr.: 45\n- Fassung gültig ab: 2020-01-01\n- Quelle: https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/45.html (x)\n\n---\n\nSatzung (Testsatzung - TestS)\n\n§ 1 Pflichten\n\n(1) Eins.\n\n(2) Der Satz beträgt § 0,35 je Quadratmeter.\n\n§ 2 Ordnungswidrigkeiten\n\n(1) Mit Geldbuße kann belegt werden, wer entgegen § 53 Abs. 1 Nr. 3 Waffengesetz handelt.\n\n(2) § 30 Abs. 2 Satz 3 Gesetz über Ordnungswidrigkeiten (OWiG) bleibt unberührt.\n\n(3) Ordnungswidrig handelt auch, wer entgegen §§ 19 Abs. 3, 20 WHG handelt.\n\n(4) Mit Geldbuße kann belegt werden, wer entgegen § 1 Abs. 2 handelt.\n";
        let s = parse_satzung(roh, "0045", "t.md").unwrap();
        let reg = GesetzRegistry::default();
        let leer = |_: &str| -> Option<&NormIndex> { None };
        let kx = Kontext {
            reg: &reg,
            bayern: HashMap::new(),
            muenchen: HashMap::new(),
            bund: &leer,
        };
        let e = scannen(std::slice::from_ref(&s), &kx);
        // Weder „§ 53 … Waffengesetz“ noch „§ 30 … OWiG“ noch „§ 0,35“ noch die mehrdeutige
        // Aufzählung „§§ 19 Abs. 3, 20 WHG“ ist ein interner Verweis auf diese Satzung.
        assert!(e.befunde.is_empty(), "{:#?}", e.befunde);
    }

    #[test]
    fn spiegel_der_lean_funktionen() {
        assert_eq!(
            pruefe_erlass(None, &Zeitbindung::Dynamisch, STICHTAG),
            PruefStatus::DatenlageOffen
        );
        let e = &erlasse::TOTE_ERLASSE[0];
        assert_eq!(
            pruefe_erlass(Some(e), &Zeitbindung::Statisch("x".into()), STICHTAG),
            PruefStatus::DatenlageOffen
        );
        assert_eq!(
            pruefe_erlass(Some(e), &Zeitbindung::Dynamisch, STICHTAG),
            PruefStatus::ZielAufgehoben
        );
        assert_eq!(
            pruefe_erlass(Some(e), &Zeitbindung::Dynamisch, 20150101),
            PruefStatus::ZielVorhanden
        );
    }

    #[test]
    fn analysetext_zieht_buchstaben_heran() {
        let st = Stelle {
            einheit: "§ 1".into(),
            pfad: Pfad::default(),
            bereich: Bereich::Normtext,
            bussgeld: false,
            norm: crate::text::Normalisiert::neu("nach Art. 20 a Abs. 2 GO und § 2 a) bleibt", 10),
            zeile: (10, 50),
        };
        let (t, karte) = analysetext(&st);
        assert_eq!(t, "nach Art. 20a Abs. 2 GO und § 2 a) bleibt");
        let p = t.find("Abs.").unwrap();
        assert_eq!(&st.norm.text[karte[p]..karte[p] + 4], "Abs.");
    }
}
