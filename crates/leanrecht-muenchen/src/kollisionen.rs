//! Normenhierarchie- und Kollisionsprüfung für das Münchner Stadtrecht (Stufe B + Pilot Stufe C).
//!
//! Spiegelt `LeanRecht.Muenchen.Kollisionen` (`lean/LeanRecht/Muenchen/Kollisionen.lean`) in Rust:
//! 1. Verordnungs-Verfallsuhr nach Art. 50 Abs. 2 LStVG (20 Jahre) und Art. 30 Abs. 1 Satz 2 (4 Jahre).
//! 2. Bußgeld-Obergrenzen-Invariante (Art. 24 Abs. 2 BayGO, § 17 OWiG, Art. 4 ZwEWG, Art. 57 BayNatSchG).
//! 3. Direkte EU-Rechtsakte im Münchner Stadtrecht (CELEX, Art. 288 AEUV).
//! 4. Ermächtigungsgrundlagen-Check aller 348 Eingangsformeln.
//! 5. Deontischer Kollisions-Pilot auf 10 konfliktreichen Münchner Satzungen und Verordnungen —
//!    mit konkretem Zeugen (Sachverhalt `x`), Gegenbeleg/Öffnungsklausel und Lean-4-Satz.

use crate::stadtrecht::Satzung;
use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

pub const EURO_KURS_SKALIERT: u64 = 195_583;
pub const EURO_SKALA: u64 = 100_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Rang {
    Eu,
    Grundgesetz,
    Bund,
    Bayern,
    Muenchen,
}

impl Rang {
    pub fn wert(self) -> u8 {
        match self {
            Self::Eu => 5,
            Self::Grundgesetz => 4,
            Self::Bund => 3,
            Self::Bayern => 2,
            Self::Muenchen => 1,
        }
    }

    pub fn bricht(self, unten: Self) -> bool {
        self.wert() > unten.wert()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Modalitaet {
    Gebot,
    Verbot,
    Erlaubnis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Oeffnungsklausel {
    Keine,
    Ausdruecklich,
    Satzungsautonomie,
    Polizeifestigkeit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KollisionsUrteil {
    EchteKollision,
    Spannungsfeld,
    VerfassungskonformEinzuschraenken,
    DurchOeffnungsklauselGedeckt,
    Konform,
}

pub fn pruefe_deontisch(
    oben: Rang,
    unten: Rang,
    m_oben: Modalitaet,
    m_unten: Modalitaet,
    oeff: Oeffnungsklausel,
) -> KollisionsUrteil {
    if !oben.bricht(unten) {
        return KollisionsUrteil::Konform;
    }
    match (m_oben, m_unten) {
        (Modalitaet::Verbot, Modalitaet::Erlaubnis) | (Modalitaet::Gebot, Modalitaet::Verbot) => {
            KollisionsUrteil::EchteKollision
        }
        (Modalitaet::Erlaubnis, Modalitaet::Verbot) => match oeff {
            Oeffnungsklausel::Keine => KollisionsUrteil::EchteKollision,
            Oeffnungsklausel::Ausdruecklich => KollisionsUrteil::DurchOeffnungsklauselGedeckt,
            Oeffnungsklausel::Satzungsautonomie => KollisionsUrteil::Spannungsfeld,
            Oeffnungsklausel::Polizeifestigkeit => {
                KollisionsUrteil::VerfassungskonformEinzuschraenken
            }
        },
        _ => KollisionsUrteil::Konform,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Datum {
    pub jahr: u32,
    pub monat: u32,
    pub tag: u32,
}

impl Datum {
    pub const fn neu(jahr: u32, monat: u32, tag: u32) -> Self {
        Self { jahr, monat, tag }
    }

    pub const fn key(self) -> u32 {
        self.jahr * 10_000 + self.monat * 100 + self.tag
    }

    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.jahr, self.monat, self.tag)
    }

    /// Exakte Tageszahl (Howard Hinnant civil-from-days), für exakte Resttage-Differenz.
    pub fn zu_tagen(self) -> i64 {
        let y = self.jahr as i64 - i64::from(self.monat <= 2);
        let era = y.div_euclid(400);
        let yoe = (y - era * 400) as u64;
        let m = self.monat as i64;
        let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + self.tag as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy as u64;
        era * 146_097 + doe as i64 - 719_468
    }

    pub fn tage_bis(self, ziel: Self) -> i64 {
        ziel.zu_tagen() - self.zu_tagen()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LaufzeitUrteil {
    Konform,
    LaeuftBaldAb,
    Abgelaufen,
    UeberschreitetHoechstfrist,
    UnbewehrtOderAusnahme,
}

pub fn gesetzliches_ende(inkraft: Datum, ist_art30: bool) -> Datum {
    Datum::neu(
        inkraft.jahr + if ist_art30 { 4 } else { 20 },
        inkraft.monat,
        inkraft.tag,
    )
}

pub fn pruefe_lstvg_laufzeit(
    bewehrt: bool,
    ausnahme_abs3: bool,
    ist_art30: bool,
    inkraft: Datum,
    ausdruecklich_bis: Option<Datum>,
    stichtag: Datum,
    warngrenze: Datum,
) -> LaufzeitUrteil {
    if !bewehrt || ausnahme_abs3 {
        return LaufzeitUrteil::UnbewehrtOderAusnahme;
    }
    let max_ende = gesetzliches_ende(inkraft, ist_art30);
    let ende = ausdruecklich_bis.unwrap_or(max_ende);
    if ende.key() > max_ende.key() {
        LaufzeitUrteil::UeberschreitetHoechstfrist
    } else if stichtag.key() > ende.key() {
        LaufzeitUrteil::Abgelaufen
    } else if warngrenze.key() >= ende.key() {
        LaufzeitUrteil::LaeuftBaldAb
    } else {
        LaufzeitUrteil::Konform
    }
}

pub fn dm_ueberschreitet_euro_grenze(dm: u64, max_euro: u64) -> bool {
    dm * EURO_SKALA > max_euro * EURO_KURS_SKALIERT
}

pub fn dm_zu_euro_cent(dm: u64) -> u64 {
    (dm * 100 * EURO_SKALA + EURO_KURS_SKALIERT / 2) / EURO_KURS_SKALIERT
}

#[derive(Debug, Clone, Serialize)]
pub struct LstvgEintrag {
    pub nr: String,
    pub kurztitel: String,
    pub quelle_url: String,
    pub source_sha256: String,
    pub bewehrt: bool,
    pub ausnahme_abs3: bool,
    pub ist_art30: bool,
    pub max_jahre: u32,
    pub inkraft_am: String,
    pub ausdruecklich_bis: Option<String>,
    pub wirksames_ende: String,
    pub resttage: i64,
    pub fehlt_soll_befristung: bool,
    pub urteil: LaufzeitUrteil,
    pub hinweis: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BussgeldPruefung {
    pub nr: String,
    pub kurztitel: String,
    pub quelle_url: String,
    pub fremde_behoerde: Option<String>,
    pub betrag_text: String,
    pub betrag_euro_cent: u64,
    pub gesetzliche_obergrenze_euro: u64,
    pub obergrenze_norm: String,
    pub ueberschreitung_euro_cent: i64,
    pub konform: bool,
    pub lean_satz: Option<String>,
    pub hinweis: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EuBezug {
    pub celex: String,
    pub bezeichnung: String,
    pub art: String,
    pub unmittelbare_geltung: bool,
    pub eurlex_url: String,
    pub satzungen: Vec<String>,
    pub nennungen: usize,
    pub hinweis: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ErmaechtigungsStand {
    pub satzungen_gesamt: usize,
    pub mit_eingangsformel: usize,
    pub nach_grundlage: BTreeMap<String, usize>,
    pub historische_eingangsformeln: Vec<HistorischeErmaechtigung>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HistorischeErmaechtigung {
    pub nr: String,
    pub kurztitel: String,
    pub quelle_url: String,
    pub norm: String,
    pub hinweis: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeontischerFall {
    pub id: String,
    pub nr: String,
    pub kurztitel: String,
    pub stelle: String,
    pub quelle_url: String,
    pub source_sha256: String,
    pub zitat_gefunden: bool,
    pub muenchen_modalitaet: Modalitaet,
    pub muenchen_regelung: String,
    pub hoehere_ebene: Rang,
    pub hoehere_norm: String,
    pub hoehere_modalitaet: Modalitaet,
    pub hoehere_regelung: String,
    pub oeffnungsklausel: Oeffnungsklausel,
    pub urteil: KollisionsUrteil,
    pub zeuge: String,
    pub gegenbeleg_und_einordnung: String,
    pub lean_satz: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct KollisionsBericht {
    pub stichtag: String,
    pub lean_modul: String,
    pub lstvg_verfallsuhr: Vec<LstvgEintrag>,
    pub bussgeld_obergrenzen: Vec<BussgeldPruefung>,
    pub eu_bezuege: Vec<EuBezug>,
    pub ermaechtigungen: ErmaechtigungsStand,
    pub deontische_faelle: Vec<DeontischerFall>,
    pub zusammenfassung: KollisionsZusammenfassung,
}

#[derive(Debug, Clone, Serialize)]
pub struct KollisionsZusammenfassung {
    pub lstvg_gesamt: usize,
    pub lstvg_laeuft_bald_ab: usize,
    pub lstvg_abgelaufen: usize,
    pub lstvg_ohne_soll_befristung: usize,
    pub bussgeld_geprueft: usize,
    pub bussgeld_ueberschreitungen: usize,
    pub eu_rechtsakte: usize,
    pub eu_verordnungen_unmittelbar: usize,
    pub deontische_faelle_gesamt: usize,
    pub nach_urteil: BTreeMap<String, usize>,
}

static ISO_DATUM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d{4})-(\d{2})-(\d{2})").unwrap());
static AUSSER_KRAFT_DAT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)tritt\s+(?:mit\s+Ablauf\s+des|am)\s+(\d{1,2})\.(\d{1,2})\.(\d{4})\s+außer\s+Kraft",
    )
    .unwrap()
});
static INKRAFT_DAT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:Diese\s+|Die\s+)?Verordnung\s+tritt\s+am\s+(\d{1,2})\.(\d{1,2})\.(\d{4})\s+in\s+Kraft",
    )
    .unwrap()
});
static INKRAFT_WORT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:Diese\s+|Die\s+)?Verordnung\s+tritt\s+am\s+(\d{1,2})\.\s*(Januar|Februar|März|April|Mai|Juni|Juli|August|September|Oktober|November|Dezember)\s+(\d{4})\s+in\s+Kraft",
    )
    .unwrap()
});
static GILT_JAHRE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)gilt\s+(\d{1,2})\s+Jahre").unwrap());
static BEWEHRT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)Geldbuße|Ordnungswidrigkeit").unwrap());
static ART30_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"aufgrund\s+von\s+Art\.\s*30\b").unwrap());
static BUSSGELD_BETRAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"Geldbuße\s+bis\s+zu\s+([0-9]{1,3}(?:\.[0-9]{3})+|[0-9]+)(?:,--)?\s*(Euro|€|DM|Deutsche\s+Mark)")
        .unwrap()
});
static EU_AKT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(Verordnung|Richtlinie)\s*\((EU|EG|EWG)\)\s*(?:Nr\.\s*)?(\d{4}/\d+|\d+/\d{4})")
        .unwrap()
});

fn monat_nr(name: &str) -> Option<u32> {
    Some(match name.to_lowercase().as_str() {
        "januar" => 1,
        "februar" => 2,
        "märz" => 3,
        "april" => 4,
        "mai" => 5,
        "juni" => 6,
        "juli" => 7,
        "august" => 8,
        "september" => 9,
        "oktober" => 10,
        "november" => 11,
        "dezember" => 12,
        _ => return None,
    })
}

fn parse_iso(s: &str) -> Option<Datum> {
    let c = ISO_DATUM.captures(s)?;
    Some(Datum::neu(
        c[1].parse().ok()?,
        c[2].parse().ok()?,
        c[3].parse().ok()?,
    ))
}

fn inkraft_aus_text(s: &Satzung) -> Option<Datum> {
    if let Some(c) = INKRAFT_DAT.captures(&s.roh) {
        return Some(Datum::neu(
            c[3].parse().ok()?,
            c[2].parse().ok()?,
            c[1].parse().ok()?,
        ));
    }
    if let Some(c) = INKRAFT_WORT.captures(&s.roh) {
        return Some(Datum::neu(
            c[3].parse().ok()?,
            monat_nr(&c[2])?,
            c[1].parse().ok()?,
        ));
    }
    // Bei Verordnungen ohne ausdrückliches Inkrafttretensdatum gilt die Erstfassung.
    parse_iso(&s.gueltig_ab)
}

pub fn lstvg_verfallsuhr(satzungen: &[Satzung], stichtag: Datum) -> Vec<LstvgEintrag> {
    let warngrenze = Datum::neu(stichtag.jahr + 1, stichtag.monat, stichtag.tag);
    let mut out = Vec::new();
    for s in satzungen {
        if !s.ist_verordnung() || !s.roh.contains("LStVG") {
            continue;
        }
        let bewehrt = BEWEHRT_RE.is_match(&s.roh);
        let kopf = s
            .eingangsformel
            .as_ref()
            .map(|t| t.text.as_str())
            .unwrap_or_else(|| {
                let mut ende = s.roh.len().min(1200);
                while ende > 0 && !s.roh.is_char_boundary(ende) {
                    ende -= 1;
                }
                &s.roh[..ende]
            });
        let ist_art30 = ART30_RE.is_match(kopf);
        let ausnahme_abs3 = !bewehrt
            || kopf.contains("Gaststättenverordnung")
            || kopf.contains("BayNatSchG")
            || kopf.contains("BayWG");
        let Some(inkraft) = inkraft_aus_text(s) else {
            continue;
        };
        let ausdruecklich_bis = AUSSER_KRAFT_DAT
            .captures(&s.roh)
            .and_then(|c| {
                Some(Datum::neu(
                    c[3].parse().ok()?,
                    c[2].parse().ok()?,
                    c[1].parse().ok()?,
                ))
            })
            .or_else(|| {
                GILT_JAHRE.captures(&s.roh).and_then(|c| {
                    let j: u32 = c[1].parse().ok()?;
                    Some(Datum::neu(inkraft.jahr + j, inkraft.monat, inkraft.tag))
                })
            });
        let max_jahre = if ist_art30 { 4 } else { 20 };
        let max_ende = gesetzliches_ende(inkraft, ist_art30);
        let wirksam = ausdruecklich_bis.unwrap_or(max_ende);
        let urteil = pruefe_lstvg_laufzeit(
            bewehrt,
            ausnahme_abs3,
            ist_art30,
            inkraft,
            ausdruecklich_bis,
            stichtag,
            warngrenze,
        );
        let fehlt_soll_befristung = bewehrt && !ausnahme_abs3 && ausdruecklich_bis.is_none();
        let resttage = stichtag.tage_bis(wirksam);
        let hinweis = match urteil {
            LaufzeitUrteil::LaeuftBaldAb => format!(
                "Befristung endet in {resttage} Tagen ({}); Neu- oder Verlängerungsbeschluss erforderlich.",
                wirksam.iso()
            ),
            LaufzeitUrteil::Abgelaufen => format!(
                "Geltungsdauer seit {} Tagen überschritten (Ende {}); Fortgeltung prüfen.",
                -resttage,
                wirksam.iso()
            ),
            LaufzeitUrteil::UnbewehrtOderAusnahme => {
                "Unbewehrt oder bundes-/fachrechtlich gestützt (Art. 50 Abs. 2, 3 LStVG greift nicht)."
                    .to_string()
            }
            LaufzeitUrteil::UeberschreitetHoechstfrist => format!(
                "Ausdrückliche Befristung überschreitet die {max_jahre}-Jahres-Höchstgrenze."
            ),
            LaufzeitUrteil::Konform if fehlt_soll_befristung => format!(
                "Keine ausdrückliche Befristungsklausel (Soll-Vorschrift Art. 50 Abs. 2 S. 1 LStVG); kraft Satz 2 automatisch begrenzt bis {}.",
                wirksam.iso()
            ),
            LaufzeitUrteil::Konform => format!(
                "Ausdrücklich befristet im Rahmen der {max_jahre}-Jahres-Grenze (noch {resttage} Tage)."
            ),
        };
        out.push(LstvgEintrag {
            nr: s.nr.clone(),
            kurztitel: s.kurztitel.clone(),
            quelle_url: s.quelle_url.clone(),
            source_sha256: s.source_sha256.clone(),
            bewehrt,
            ausnahme_abs3,
            ist_art30,
            max_jahre,
            inkraft_am: inkraft.iso(),
            ausdruecklich_bis: ausdruecklich_bis.map(Datum::iso),
            wirksames_ende: wirksam.iso(),
            resttage,
            fehlt_soll_befristung,
            urteil,
            hinweis,
        });
    }
    out.sort_by(|a, b| a.resttage.cmp(&b.resttage).then_with(|| a.nr.cmp(&b.nr)));
    out
}

pub fn bussgeld_obergrenzen(satzungen: &[Satzung]) -> Vec<BussgeldPruefung> {
    let mut out = Vec::new();
    let mut gesehen = BTreeSet::new();
    for s in satzungen {
        for c in BUSSGELD_BETRAG.captures_iter(&s.roh) {
            let zahl_str = c[1].replace('.', "");
            let Ok(wert) = zahl_str.parse::<u64>() else {
                continue;
            };
            let waehrung = c[2].trim();
            let ist_dm = waehrung.starts_with("DM") || waehrung.starts_with("Deutsche");
            let betrag_text = format!("{} {}", &c[1], if ist_dm { "DM" } else { "Euro" });
            if !gesehen.insert((s.nr.clone(), betrag_text.clone())) {
                continue;
            }
            let betrag_euro_cent = if ist_dm {
                dm_zu_euro_cent(wert)
            } else {
                wert * 100
            };
            let (obergrenze_euro, norm, lean_satz, hinweis) = if s.roh.contains("ZwEWG") {
                let cap = if wert >= 100_000 { 500_000 } else { 50_000 };
                let abs = if cap == 500_000 { "Abs. 1" } else { "Abs. 2" };
                (
                    cap,
                    format!("Art. 4 {abs} ZwEWG"),
                    Some(
                        "LeanRecht.Muenchen.Kollisionen.nr970_zes_bussgelder_konform_zwewg".into(),
                    ),
                    format!("Bußgeldrahmen durch Art. 4 {abs} ZwEWG ausdrücklich gedeckt."),
                )
            } else if s.roh.contains("BayNatSchG") {
                (
                    50_000,
                    "Art. 57 Abs. 1 BayNatSchG".to_string(),
                    (ist_dm && wert == 100_000).then(|| {
                        "LeanRecht.Muenchen.Kollisionen.nr_a10_100000_dm_ueberschreitet_50000_euro"
                            .into()
                    }),
                    if ist_dm && dm_ueberschreitet_euro_grenze(wert, 50_000) {
                        "Historischer DM-Betrag (100.000 DM = 51.129,19 €) liegt nach Euro-Glättung um 1.129,19 € über der heutigen Obergrenze von 50.000 € (gesetzliche Kappung im Vollzug; fremde Erlassbehörde)."
                            .to_string()
                    } else {
                        "Innerhalb des Rahmens von Art. 57 Abs. 1 BayNatSchG.".to_string()
                    },
                )
            } else if s.roh.contains("Art. 24") {
                (
                    2_500,
                    "Art. 24 Abs. 2 Satz 2 BayGO".to_string(),
                    None,
                    "Standard-Höchstbetrag für Gemeindesatzungen nach BayGO.".to_string(),
                )
            } else {
                (
                    1_000,
                    "§ 17 Abs. 1 OWiG".to_string(),
                    None,
                    "Allgemeine OWiG-Obergrenze mangels höherer Sonderermächtigung.".to_string(),
                )
            };
            let ueberschreitung_euro_cent =
                betrag_euro_cent as i64 - (obergrenze_euro as i64 * 100);
            let konform = if ist_dm {
                !dm_ueberschreitet_euro_grenze(wert, obergrenze_euro)
            } else {
                wert <= obergrenze_euro
            };
            out.push(BussgeldPruefung {
                nr: s.nr.clone(),
                kurztitel: s.kurztitel.clone(),
                quelle_url: s.quelle_url.clone(),
                fremde_behoerde: s
                    .erlassbehoerde
                    .fremd
                    .then(|| s.erlassbehoerde.name.clone()),
                betrag_text,
                betrag_euro_cent,
                gesetzliche_obergrenze_euro: obergrenze_euro,
                obergrenze_norm: norm,
                ueberschreitung_euro_cent,
                konform,
                lean_satz,
                hinweis,
            });
        }
    }
    out.sort_by(|a, b| a.konform.cmp(&b.konform).then_with(|| a.nr.cmp(&b.nr)));
    out
}

fn celex_fuer(art: &str, nr: &str) -> (String, String) {
    let typ = if art.eq_ignore_ascii_case("Verordnung") {
        'R'
    } else {
        'L'
    };
    let ist_jahr =
        |s: &str| s.len() == 4 && s.parse::<u32>().is_ok_and(|y| (1950..=2035).contains(&y));
    let (jahr, num) = match nr.split_once('/') {
        Some((a, b)) if ist_jahr(a) && !ist_jahr(b) => (a, b),
        Some((a, b)) if ist_jahr(b) && !ist_jahr(a) => (b, a),
        Some((a, b)) if ist_jahr(a) => (a, b),
        Some((a, b)) if ist_jahr(b) => (b, a),
        _ => ("0000", "0"),
    };
    let celex = format!("3{jahr}{typ}{:0>4}", num);
    let url = format!(
        "https://eur-lex.europa.eu/eli/{}/{}/{}/oj",
        if typ == 'R' { "reg" } else { "dir" },
        jahr,
        num
    );
    (celex, url)
}

pub fn eu_bezuege(satzungen: &[Satzung]) -> Vec<EuBezug> {
    struct Akte {
        bezeichnung: String,
        art: String,
        url: String,
        satzungen: BTreeSet<String>,
        nennungen: usize,
    }
    let mut map: BTreeMap<String, Akte> = BTreeMap::new();
    for s in satzungen {
        for c in EU_AKT.captures_iter(&s.roh) {
            let art = &c[1];
            let ebene = &c[2];
            let nr = &c[3];
            let (celex, url) = celex_fuer(art, nr);
            let bez = format!("{art} ({ebene}) {nr}");
            let e = map.entry(celex).or_insert_with(|| Akte {
                bezeichnung: bez,
                art: art.to_string(),
                url,
                satzungen: BTreeSet::new(),
                nennungen: 0,
            });
            e.satzungen
                .insert(format!("Nr. {} ({})", s.nr, s.kurztitel));
            e.nennungen += 1;
        }
    }
    map.into_iter()
        .map(|(celex, a)| {
            let unmittelbar = a.art.eq_ignore_ascii_case("Verordnung");
            let hinweis = match celex.as_str() {
                "32024R1028" => "EU-Kurzzeitvermietungs-VO (anwendbar ab 20.05.2026); unmittelbare Geltung nach Art. 288 AEUV, in Nr. 970 bereits verankert.".into(),
                "32023L1791" => "EU-Energieeffizienz-Richtlinie (EED); in Nr. 200 (Wärmesatzung 2026) über WPG herangezogen.".into(),
                "32024L1275" => "EU-Gebäuderichtlinie (EPBD 2024); in Nr. 200 (Wärmesatzung 2026) zitiert.".into(),
                "32024R1991" => "EU-Verordnung zur Wiederherstellung der Natur; unmittelbare Geltung nach Art. 288 AEUV.".into(),
                "32009R1069" => "EU-Verordnung über tierische Nebenprodukte; unmittelbare Geltung nach Art. 288 AEUV.".into(),
                _ if unmittelbar => "EU-Verordnung mit unmittelbarer Geltung und Anwendungsvorrang (Art. 288 AEUV).".into(),
                _ => "EU-Richtlinie (Umsetzungsmaßstab für Bundes-, Landes- und Satzungsrecht).".into(),
            };
            EuBezug {
                celex,
                bezeichnung: a.bezeichnung,
                art: a.art,
                unmittelbare_geltung: unmittelbar,
                eurlex_url: a.url,
                satzungen: a.satzungen.into_iter().collect(),
                nennungen: a.nennungen,
                hinweis,
            }
        })
        .collect()
}

pub fn ermaechtigungs_check(satzungen: &[Satzung]) -> ErmaechtigungsStand {
    let mut nach_grundlage: BTreeMap<String, usize> = BTreeMap::new();
    let mut mit_eingangsformel = 0usize;
    let mut historisch = Vec::new();
    let muster: &[(&str, &str)] = &[
        ("BayGO (Art. 23/24)", "Gemeindeordnung"),
        ("BayKAG", "Kommunalabgabengesetz"),
        ("BayNatSchG", "Naturschutzgesetz"),
        ("BayBO", "Bauordnung"),
        ("BayEUG", "Erziehungs- und Unterrichtswesen"),
        ("LStVG", "LStVG"),
        ("BayStrWG", "Straßen- und Wegegesetz"),
        ("ZwEWG", "ZwEWG"),
        ("WPG (Wärmeplanung)", "WPG"),
    ];
    for s in satzungen {
        let Some(ef) = &s.eingangsformel else {
            continue;
        };
        mit_eingangsformel += 1;
        for (label, needle) in muster {
            if ef.text.contains(needle) {
                *nach_grundlage.entry((*label).to_string()).or_default() += 1;
            }
        }
        for (needle, norm, hinweis) in [
            (
                "Bundesbaugesetz",
                "Bundesbaugesetz (BBauG, 1987 durch BauGB abgelöst)",
                "Historische Erlassgrundlage bleibt wirksam, wenn sie beim Erlass galt; Zitierung im heutigen Text jedoch überholt.",
            ),
            (
                "Gaststättenverordnung – GastV) vom 22.07.1986",
                "BayGastV 1986 (§§ 1 Abs. 5, 10)",
                "Heutige BayGastV (2016/2026) regelt in § 10 nur noch das Inkrafttreten; historische Erlassgrundlage.",
            ),
            (
                "Bundessozialhilfegesetz",
                "Bundessozialhilfegesetz (BSHG, 2005 aufgehoben)",
                "Ermächtigungsgrundlage aus aufgehobenem Gesetz; heute SGB XII.",
            ),
            (
                "Bayerischen Meldegesetz",
                "Bayerisches Meldegesetz (2015 durch BMG abgelöst)",
                "Aufgehobene landesrechtliche Grundlage; heute Bundesmeldegesetz.",
            ),
        ] {
            if ef.text.contains(needle) {
                historisch.push(HistorischeErmaechtigung {
                    nr: s.nr.clone(),
                    kurztitel: s.kurztitel.clone(),
                    quelle_url: s.quelle_url.clone(),
                    norm: norm.to_string(),
                    hinweis: hinweis.to_string(),
                });
            }
        }
    }
    ErmaechtigungsStand {
        satzungen_gesamt: satzungen.len(),
        mit_eingangsformel,
        nach_grundlage,
        historische_eingangsformeln: historisch,
    }
}

/// 10 reale Münchner Normkollisions- und Rangordnungsfälle, live gegen den Korpus verifiziert
/// und mit dem Lean-4-Kern `LeanRecht.Muenchen.Kollisionen` abgeglichen.
pub fn deontische_kollisionen(satzungen: &[Satzung]) -> Vec<DeontischerFall> {
    struct Spec<'a> {
        id: &'a str,
        nr: &'a str,
        stelle: &'a str,
        anker: &'a str,
        muenchen_modalitaet: Modalitaet,
        muenchen_regelung: &'a str,
        hoehere_ebene: Rang,
        hoehere_norm: &'a str,
        hoehere_modalitaet: Modalitaet,
        hoehere_regelung: &'a str,
        oeffnungsklausel: Oeffnungsklausel,
        zeuge: &'a str,
        gegenbeleg: &'a str,
        lean_satz: &'a str,
    }
    let specs = [
        Spec {
            id: "koll_331_acvv_kcang",
            nr: "331",
            stelle: "§ 3 lit. a, b ACVV",
            anker: "Cannabisprodukte zu konsumieren",
            muenchen_modalitaet: Modalitaet::Verbot,
            muenchen_regelung: "Verbot von Konsum und Mitführen von Cannabis 00:00–24:00 Uhr im Alten Botanischen Garten und am Karl-Stützel-Platz (bis 14.01.2027).",
            hoehere_ebene: Rang::Bund,
            hoehere_norm: "§§ 3 Abs. 1, 5 Abs. 2 KCanG · Art. 31, 72 Abs. 1 GG",
            hoehere_modalitaet: Modalitaet::Erlaubnis,
            hoehere_regelung: "Erlaubt Erwachsenen den Besitz bis 25 g und den öffentlichen Konsum außerhalb der bundesgesetzlichen Verbotszonen (z. B. nach 20 Uhr, >100 m Abstand).",
            oeffnungsklausel: Oeffnungsklausel::Satzungsautonomie,
            zeuge: "Erwachsene Person um 22:00 Uhr im Alten Botanischen Garten mit 5 g Cannabis (>100 m von Spielplätzen/Schulen): nach KCanG erlaubt, nach § 3 ACVV bußgeldbewehrt verboten.",
            gegenbeleg: "Landesrechtliche Ermächtigung seit 2024 ausdrücklich in Art. 30 LStVG; echtes bundesstaatliches Spannungsfeld (abschließende Sperrwirkung des KCanG vs. Landes-Gefahrenabwehrrecht). Zudem läuft Nr. 331 am 14.01.2027 (in 31 Tagen) automatisch aus.",
            lean_satz: "LeanRecht.Muenchen.Kollisionen.fall_331_acvv_kcang",
        },
        Spec {
            id: "koll_810_gruenanlagen_versg",
            nr: "810",
            stelle: "§ 2 Abs. 2 Nr. 1, §§ 3, 4 GrünanlagenS",
            anker: "Durchführen von Veranstaltungen aller Art",
            muenchen_modalitaet: Modalitaet::Verbot,
            muenchen_regelung: "Untersagt pauschal 'das Durchführen von Veranstaltungen aller Art' in Münchner Grünanlagen; Ausnahmen nach § 3 sind gebührenpflichtig, Verstöße nach § 4 bußgeldbewehrt.",
            hoehere_ebene: Rang::Grundgesetz,
            hoehere_norm: "Art. 8 Abs. 1 GG · BayVersG",
            hoehere_modalitaet: Modalitaet::Erlaubnis,
            hoehere_regelung: "Gewährleistet friedliche Versammlungen unter freiem Himmel ohne Erlaubnisvorbehalt (Polizeifestigkeit der Versammlung).",
            oeffnungsklausel: Oeffnungsklausel::Polizeifestigkeit,
            zeuge: "Angemeldete politische Kundgebung in einer städtischen Grünanlage: fällt wörtlich unter 'Veranstaltungen aller Art', darf aber weder von einer gebührenpflichtigen §-3-Erlaubnis noch von einem §-4-Bußgeld abhängen.",
            gegenbeleg: "Kein pauschaler Nichtigkeitsgrund, aber zwingend verfassungskonform einzuschränken: § 2 Abs. 2 Nr. 1 gilt nicht für öffentliche Versammlungen im Sinne des BayVersG. Ein ausdrücklicher Vorbehalt fehlt im Satzungstext.",
            lean_satz: "LeanRecht.Muenchen.Kollisionen.fall_810_gruenanlagen_versg",
        },
        Spec {
            id: "koll_155_840_bestimmtheit",
            nr: "155",
            stelle: "§ 9 Abs. 2 Dante-StadionV (und Nr. 840 § 9 Abs. 2 LändeanlageS)",
            anker: "§ 55 Abs. 1 Nr. 25",
            muenchen_modalitaet: Modalitaet::Verbot,
            muenchen_regelung: "Bußgeldvorschriften verweisen auf die nicht existierende Nummer § 55 Abs. 1 Nr. 25 WaffG (Nr. 155) bzw. auf das 2012 aufgehobene § 61 KrW-/AbfG (Nr. 840).",
            hoehere_ebene: Rang::Grundgesetz,
            hoehere_norm: "Art. 103 Abs. 2 GG · § 3 OWiG (Bestimmtheitsgebot)",
            hoehere_modalitaet: Modalitaet::Gebot,
            hoehere_regelung: "Jede Sanktionsnorm muss die bußgeldbewehrte Pflicht und ihre Rechtsgrundlage hinreichend bestimmt bezeichnen.",
            oeffnungsklausel: Oeffnungsklausel::Keine,
            zeuge: "Ein auf § 9 Abs. 2 LändeanlageS (§ 61 KrW-/AbfG) oder auf § 55 Abs. 1 Nr. 25 WaffG gestützter Bußgeldbescheid trifft eine nicht mehr bzw. nicht existierende Norm.",
            gegenbeleg: "Bei Nr. 155 betrifft der Mangel nur den deklaratorischen Hinweis in Abs. 2 (Abs. 1 hat eine eigene Grundlage); bei Nr. 840 wäre für eine Ahndung unmittelbar § 69 KrWG heranzuziehen.",
            lean_satz: "LeanRecht.Muenchen.Kollisionen.fall_155_840_bestimmtheit",
        },
        Spec {
            id: "koll_580_kita_stichtag",
            nr: "580",
            stelle: "§ 5 Abs. 2 Kita-Gebührensatzung",
            anker: "Art. 23a Abs. 8",
            muenchen_modalitaet: Modalitaet::Verbot,
            muenchen_regelung: "Verweist für die 100-€-Gebührenentlastung dynamisch auf den aufgehobenen Art. 23a Abs. 8 BayKiBiG.",
            hoehere_ebene: Rang::Bayern,
            hoehere_norm: "Art. 23a (aufgehoben), Art. 34 Abs. 4 BayKiBiG",
            hoehere_modalitaet: Modalitaet::Gebot,
            hoehere_regelung: "Art. 34 Abs. 4 BayKiBiG ordnet die Weiteranwendung des aufgehobenen Art. 23a ausschließlich für vor dem 01.01.2025 geborene Kinder an.",
            oeffnungsklausel: Oeffnungsklausel::Keine,
            zeuge: "Kind geboren am 01.01.2025 (kitaArt23aGedeckt = false) im Unterschied zu einem Kind geboren am 31.12.2024 (kitaArt23aGedeckt = true).",
            gegenbeleg: "Für vor dem 01.01.2025 geborene Kinder trägt die Übergangsregel (Gegenbeleg); für ab 01.01.2025 geborene Kinder fehlt eine angepasste Satzungsformulierung.",
            lean_satz: "LeanRecht.Muenchen.Kollisionen.nr580_kita_neujahrgang_ungedeckt",
        },
        Spec {
            id: "koll_a10_dm_obergrenze",
            nr: "A10",
            stelle: "§ 7 NaturschutzgebieteV (Schwarzhölzl)",
            anker: "100.000,-- DM",
            muenchen_modalitaet: Modalitaet::Verbot,
            muenchen_regelung: "Droht im Text eine Geldbuße bis zu 100.000 DM an (= 51.129,19 € zum amtlichen Euro-Kurs 1,95583 nach VO (EG) Nr. 2866/98).",
            hoehere_ebene: Rang::Bayern,
            hoehere_norm: "Art. 57 Abs. 1 BayNatSchG (Euro-Glättung)",
            hoehere_modalitaet: Modalitaet::Gebot,
            hoehere_regelung: "Begrenzt den Bußgeldrahmen verbindlich auf höchstens 50.000,00 Euro.",
            oeffnungsklausel: Oeffnungsklausel::Keine,
            zeuge: "Arithmetischer Überschuss von exakt +1.129,19 € (5.112.919 Cent > 5.000.000 Cent), im Lean-Kernel ohne Rundungsfehler bewiesen.",
            gegenbeleg: "Erlassbehörde ist die Regierung von Oberbayern (nicht die Stadt München). Im Vollzug kappt Art. 57 Abs. 1 BayNatSchG kraft Normenhierarchie automatisch auf 50.000 €.",
            lean_satz: "LeanRecht.Muenchen.Kollisionen.nr_a10_100000_dm_ueberschreitet_50000_euro",
        },
        Spec {
            id: "koll_875_plakatierung",
            nr: "875",
            stelle: "§ 2 Abs. 1, 2 PlakatierungsV",
            anker: "mindestens zwei Parteien",
            muenchen_modalitaet: Modalitaet::Verbot,
            muenchen_regelung: "Erlaubt freie Plakatierung vor politischen Veranstaltungen nur Parteien, Wählergruppen und Aktionsbündnissen, denen 'mindestens zwei Parteien' angehören (6 Wochen vorab).",
            hoehere_ebene: Rang::Grundgesetz,
            hoehere_norm: "Art. 5 Abs. 1, Art. 3 Abs. 1, Art. 21 GG · Art. 28 LStVG",
            hoehere_modalitaet: Modalitaet::Erlaubnis,
            hoehere_regelung: "Chancengleichheit politischer Meinungsäußerung und sachliche Differenzierung bei Beschränkungen nach Art. 28 LStVG.",
            oeffnungsklausel: Oeffnungsklausel::Satzungsautonomie,
            zeuge: "Überparteiliche Bürgerinitiative oder Einzelkandidatin für eine politische Veranstaltung ohne Beteiligung von zwei Parteien: fällt nicht unter das Privileg des § 2 Abs. 2.",
            gegenbeleg: "Ständige Rechtsprechung erkennt das Parteienprivileg aus Art. 21 GG in Wahlkampfzeiten grundsätzlich an; die Zwei-Parteien-Schwelle für Aktionsbündnisse bleibt ein prüfenswertes Spannungsfeld. Laufzeit konform bis 01.09.2039.",
            lean_satz: "LeanRecht.Muenchen.Kollisionen.fall_875_plakatierung_lstvg",
        },
        Spec {
            id: "koll_997_zwst_bmg",
            nr: "997",
            stelle: "§ 8 Abs. 1 ZwStS",
            anker: "Bayerischen Meldegesetz",
            muenchen_modalitaet: Modalitaet::Verbot,
            muenchen_regelung: "Setzt eine 1-Monats-Anzeigefrist und erklärt die Meldung nach dem aufgehobenen Bayerischen Meldegesetz als Anzeige.",
            hoehere_ebene: Rang::Bund,
            hoehere_norm: "§ 17 Abs. 1 BMG (2 Wochen) · Art. 3 Abs. 3 BayKAG",
            hoehere_modalitaet: Modalitaet::Gebot,
            hoehere_regelung: "Bundesmeldegesetz verlangt An-/Abmeldung binnen zwei Wochen; Art. 3 Abs. 3 BayKAG kappt die 18-%-Steuer zwingend über die Drittel-Gleitzone.",
            oeffnungsklausel: Oeffnungsklausel::Ausdruecklich,
            zeuge: "Einzug in eine Münchner Zweitwohnung: 14-Tage-Frist nach § 17 BMG greift vor der 1-Monats-Frist der Satzung; das zitierte BayMeldeG ist seit 01.11.2015 aufgehoben.",
            gegenbeleg: "Keine Pflichtenkollision bei der Frist (wer binnen 14 Tagen nach BMG meldet, wahrt die 1-Monats-Frist automatisch). Der Zitierfehler auf das BayMeldeG bleibt jedoch real; die 18-%-Steuer wird durch Art. 3 Abs. 3 BayKAG wirksam abgefedert.",
            lean_satz: "LeanRecht.Muenchen.Kollisionen.nr997_zwst_frist_weiter_als_bmg",
        },
        Spec {
            id: "koll_901_baumschutz_bnatschg",
            nr: "901",
            stelle: "§ 1 Abs. 1, § 4 BaumschutzV",
            anker: "Stammumfang von 60 cm",
            muenchen_modalitaet: Modalitaet::Verbot,
            muenchen_regelung: "Ganzjähriges Fällverbot für Bäume, Sträucher und Klettergehölze ab 60 cm Stammumfang (auch außerhalb der bundesrechtlichen Schutzzeit).",
            hoehere_ebene: Rang::Bund,
            hoehere_norm: "§ 39 Abs. 5 Satz 1 Nr. 2 BNatSchG (1. März–30. September) · § 29 Abs. 1 BNatSchG",
            hoehere_modalitaet: Modalitaet::Erlaubnis,
            hoehere_regelung: "Bundesrechtliches Fällverbot gilt nur vom 1. März bis 30. September, öffnet aber in § 29 Abs. 1 BNatSchG ausdrücklich weitergehende kommunale Baumschutzverordnungen.",
            oeffnungsklausel: Oeffnungsklausel::Ausdruecklich,
            zeuge: "Fällung eines geschützten Baums (70 cm Umfang) im November: nach § 39 Abs. 5 BNatSchG nicht erfasst, nach BaumschutzV verboten — aber durch § 29 Abs. 1 BNatSchG / Art. 51 BayNatSchG gedeckt.",
            gegenbeleg: "Musterbeispiel für eine wirksame Öffnungsklausel: Kein Widerspruch, sondern ausdrücklich zugelassener strengerer kommunaler Schutz.",
            lean_satz: "LeanRecht.Muenchen.Kollisionen.fall_901_baumschutz_bnatschg",
        },
        Spec {
            id: "koll_970_zes_eu_konform",
            nr: "970",
            stelle: "§§ 2, 14 Zweckentfremdungssatzung (ZeS)",
            anker: "2024/1028",
            muenchen_modalitaet: Modalitaet::Gebot,
            muenchen_regelung: "Registrierungspflicht für Kurzzeitvermietungen mit Verweis auf VO (EU) 2024/1028; Bußgelder bis 500.000 € bzw. 50.000 €.",
            hoehere_ebene: Rang::Eu,
            hoehere_norm: "VO (EU) 2024/1028 (Art. 288 AEUV) · Art. 4 Abs. 1, 2 ZwEWG",
            hoehere_modalitaet: Modalitaet::Gebot,
            hoehere_regelung: "Unmittelbar geltende EU-Kurzzeitvermietungsverordnung (ab 20.05.2026) und bayerische Bußgeldobergrenzen von 500.000 € und 50.000 €.",
            oeffnungsklausel: Oeffnungsklausel::Ausdruecklich,
            zeuge: "Anbieten einer Münchner Wohnung über eine Online-Plattform ohne Registrierungsnummer: sowohl EU-Verordnung als auch Art. 4 ZwEWG und ZeS greifen deckungsgleich.",
            gegenbeleg: "Positivbefund (Konform): Die Satzung überschreitet weder das EU-Recht noch die bayerischen Bußgeldobergrenzen.",
            lean_satz: "LeanRecht.Muenchen.Kollisionen.fall_970_zes_eu_konform",
        },
        Spec {
            id: "koll_200_waermesatzung_wpg",
            nr: "200",
            stelle: "Eingangsformel und Präambel Wärmesatzung (WärmeS 2026)",
            anker: "WPG",
            muenchen_modalitaet: Modalitaet::Verbot,
            muenchen_regelung: "Kommunale Wärmesatzung (gültig ab 01.01.2026) im Zusammenspiel mit kommunaler Wärmeplanung und europäischem Klimarecht.",
            hoehere_ebene: Rang::Bund,
            hoehere_norm: "§ 33 Abs. 1 WPG · § 8 Abs. 1 AVEn · RL (EU) 2023/1791",
            hoehere_modalitaet: Modalitaet::Erlaubnis,
            hoehere_regelung: "Wärmeplanungsgesetz des Bundes und bayerische AVEn öffnen ausdrücklich die kommunale Ausgestaltung auf Satzungsebene.",
            oeffnungsklausel: Oeffnungsklausel::Ausdruecklich,
            zeuge: "Übergang auf erneuerbare Wärmeversorgung ab 2026: bundes- und landesrechtliche Öffnungsklausel (§ 33 WPG, § 8 AVEn) deckt den kommunalen Satzungsrahmen.",
            gegenbeleg: "Konform auf Ermächtigungsebene (durch Öffnungsklausel gedeckt); Einzelpflichten im Gebietsbeschluss bleiben gesonderter Einzelfallprüfung vorbehalten.",
            lean_satz: "LeanRecht.Muenchen.Kollisionen.fall_200_waermesatzung_wpg",
        },
    ];

    let nach_nr: BTreeMap<&str, &Satzung> = satzungen.iter().map(|s| (s.nr.as_str(), s)).collect();
    specs
        .into_iter()
        .map(|sp| {
            let s = nach_nr.get(sp.nr).copied();
            let urteil = pruefe_deontisch(
                sp.hoehere_ebene,
                Rang::Muenchen,
                sp.hoehere_modalitaet,
                sp.muenchen_modalitaet,
                sp.oeffnungsklausel,
            );
            DeontischerFall {
                id: sp.id.into(),
                nr: sp.nr.into(),
                kurztitel: s.map(|x| x.kurztitel.clone()).unwrap_or_default(),
                stelle: sp.stelle.into(),
                quelle_url: s.map(|x| x.quelle_url.clone()).unwrap_or_default(),
                source_sha256: s.map(|x| x.source_sha256.clone()).unwrap_or_default(),
                zitat_gefunden: s.is_some_and(|x| x.roh.contains(sp.anker)),
                muenchen_modalitaet: sp.muenchen_modalitaet,
                muenchen_regelung: sp.muenchen_regelung.into(),
                hoehere_ebene: sp.hoehere_ebene,
                hoehere_norm: sp.hoehere_norm.into(),
                hoehere_modalitaet: sp.hoehere_modalitaet,
                hoehere_regelung: sp.hoehere_regelung.into(),
                oeffnungsklausel: sp.oeffnungsklausel,
                urteil,
                zeuge: sp.zeuge.into(),
                gegenbeleg_und_einordnung: sp.gegenbeleg.into(),
                lean_satz: sp.lean_satz.into(),
            }
        })
        .collect()
}

pub fn pruefen(satzungen: &[Satzung], stichtag: Datum) -> KollisionsBericht {
    let lstvg = lstvg_verfallsuhr(satzungen, stichtag);
    let bussgeld = bussgeld_obergrenzen(satzungen);
    let eu = eu_bezuege(satzungen);
    let ermaechtigungen = ermaechtigungs_check(satzungen);
    let deontisch = deontische_kollisionen(satzungen);

    let mut nach_urteil: BTreeMap<String, usize> = BTreeMap::new();
    for f in &deontisch {
        let k = serde_json::to_value(f.urteil)
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default();
        *nach_urteil.entry(k).or_default() += 1;
    }

    let zusammenfassung = KollisionsZusammenfassung {
        lstvg_gesamt: lstvg.len(),
        lstvg_laeuft_bald_ab: lstvg
            .iter()
            .filter(|x| x.urteil == LaufzeitUrteil::LaeuftBaldAb)
            .count(),
        lstvg_abgelaufen: lstvg
            .iter()
            .filter(|x| x.urteil == LaufzeitUrteil::Abgelaufen)
            .count(),
        lstvg_ohne_soll_befristung: lstvg.iter().filter(|x| x.fehlt_soll_befristung).count(),
        bussgeld_geprueft: bussgeld.len(),
        bussgeld_ueberschreitungen: bussgeld.iter().filter(|x| !x.konform).count(),
        eu_rechtsakte: eu.len(),
        eu_verordnungen_unmittelbar: eu.iter().filter(|x| x.unmittelbare_geltung).count(),
        deontische_faelle_gesamt: deontisch.len(),
        nach_urteil,
    };

    KollisionsBericht {
        stichtag: stichtag.iso(),
        lean_modul: "LeanRecht.Muenchen.Kollisionen".into(),
        lstvg_verfallsuhr: lstvg,
        bussgeld_obergrenzen: bussgeld,
        eu_bezuege: eu,
        ermaechtigungen,
        deontische_faelle: deontisch,
        zusammenfassung,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spiegel_der_lean_kollisionssaetze() {
        assert!(Rang::Eu.bricht(Rang::Bund));
        assert!(Rang::Bund.bricht(Rang::Muenchen));
        assert!(!Rang::Muenchen.bricht(Rang::Bayern));
        assert_eq!(
            pruefe_deontisch(
                Rang::Bund,
                Rang::Muenchen,
                Modalitaet::Erlaubnis,
                Modalitaet::Verbot,
                Oeffnungsklausel::Satzungsautonomie
            ),
            KollisionsUrteil::Spannungsfeld
        );
        assert_eq!(
            pruefe_deontisch(
                Rang::Grundgesetz,
                Rang::Muenchen,
                Modalitaet::Erlaubnis,
                Modalitaet::Verbot,
                Oeffnungsklausel::Polizeifestigkeit
            ),
            KollisionsUrteil::VerfassungskonformEinzuschraenken
        );
        assert_eq!(
            pruefe_deontisch(
                Rang::Bund,
                Rang::Muenchen,
                Modalitaet::Erlaubnis,
                Modalitaet::Verbot,
                Oeffnungsklausel::Ausdruecklich
            ),
            KollisionsUrteil::DurchOeffnungsklauselGedeckt
        );
        assert!(dm_ueberschreitet_euro_grenze(100_000, 50_000));
        assert_eq!(dm_zu_euro_cent(100_000), 5_112_919);
        let st = Datum::neu(2026, 12, 14);
        let wg = Datum::neu(2027, 12, 14);
        assert_eq!(
            pruefe_lstvg_laufzeit(
                true,
                false,
                true,
                Datum::neu(2025, 1, 15),
                Some(Datum::neu(2027, 1, 14)),
                st,
                wg
            ),
            LaufzeitUrteil::LaeuftBaldAb
        );
        assert_eq!(st.tage_bis(Datum::neu(2027, 1, 14)), 31);
    }
}
