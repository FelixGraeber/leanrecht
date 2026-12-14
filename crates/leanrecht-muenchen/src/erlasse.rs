//! Aufgehobene Gesetze, die das Münchner Stadtrecht noch nennt, und DM-Altbeträge.
//!
//! Das Register ist **kuratiert und bewusst klein**: nur vollständig aufgehobene Gesetze mit
//! sicherem Aufhebungsdatum und Nachfolgeregelung. Ein Name, der nicht im Register steht, ergibt
//! nie „aufgehoben“, sondern `DatenlageOffen` (Lean: `pruefeErlass_unbekannt_offen`).
//!
//! Historische Nennungen sind keine Befunde: Eingangsformeln (Rechtsgrundlage bei Erlass),
//! ausdrücklich historische Wendungen („ehemals geltenden“, „a. F.“), datierte Fassungen
//! („vom 23.06.1960“) und Übergangsklauseln, die den Nachfolger mitnennen („oder BauGB“).

use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

/// Stichtag der Prüfung (JJJJMMTT), identisch im Lean-Zertifikat.
pub const STICHTAG: u32 = 20261214;

#[derive(Debug, Clone, Serialize)]
pub struct ToterErlass {
    pub id: &'static str,
    pub name: &'static str,
    pub ebene: &'static str,
    /// Regex über den normalisierten Text (Name, Genitiv, Kürzel).
    #[serde(skip)]
    pub muster: &'static str,
    /// Erster Tag ohne Geltung, JJJJMMTT.
    pub aufgehoben_ab: u32,
    pub nachfolger: &'static str,
    /// GII-Slug des Nachfolgers, falls im Bundeskorpus.
    pub nachfolger_slug: Option<&'static str>,
    pub beleg: &'static str,
    /// Allgemeine Fortgeltungsanordnung für auf dem alten Gesetz beruhendes Ortsrecht.
    pub fortgeltung: Option<&'static str>,
    /// Wörter, die in Übergangsklauseln den Nachfolger nennen.
    #[serde(skip)]
    pub nachfolger_muster: &'static str,
}

pub const TOTE_ERLASSE: &[ToterErlass] = &[
    ToterErlass {
        id: "baymeldeg",
        name: "Bayerisches Meldegesetz",
        ebene: "Bayern",
        muster: r"\bBayerischen Meldegesetz(?:es)?\b|\bBayerisches Meldegesetz\b|\bMeldegesetz(?:es)? \(MeldeG\)|\bBayMeldeG\b",
        aufgehoben_ab: 20151101,
        nachfolger: "Bundesmeldegesetz (BMG), in Kraft seit 01.11.2015",
        nachfolger_slug: Some("bmg"),
        beleg: "Melderecht seit 01.11.2015 bundeseinheitlich im BMG (Art. 4 MeldFortG i. d. F. des G v. 20.11.2014, BGBl. I S. 1738); das Bayerische Meldegesetz ist außer Kraft",
        fortgeltung: None,
        nachfolger_muster: r"Bundesmeldegesetz|\bBMG\b",
    },
    ToterErlass {
        id: "bshg",
        name: "Bundessozialhilfegesetz",
        ebene: "Bund",
        muster: r"\bBundessozialhilfegesetz(?:es)?\b|\bBSHG\b",
        aufgehoben_ab: 20050101,
        nachfolger: "Zwölftes Buch Sozialgesetzbuch (SGB XII)",
        nachfolger_slug: Some("sgb_12"),
        beleg: "aufgehoben durch Art. 68 Abs. 1 Nr. 1 des Gesetzes zur Einordnung des Sozialhilferechts in das Sozialgesetzbuch vom 27.12.2003 (BGBl. I S. 3022) mit Wirkung vom 01.01.2005",
        fortgeltung: None,
        nachfolger_muster: r"SGB XII|Zwölften Buch|Zwölftes Buch",
    },
    ToterErlass {
        id: "agbshg",
        name: "Gesetz zur Ausführung des Bundessozialhilfegesetzes (AGBSHG)",
        ebene: "Bayern",
        muster: r"\bAGBSHG\b",
        aufgehoben_ab: 20070101,
        nachfolger: "Gesetz zur Ausführung der Sozialgesetze (AGSG) vom 08.12.2006",
        nachfolger_slug: None,
        beleg: "abgelöst durch das Gesetz zur Ausführung der Sozialgesetze (AGSG) vom 08.12.2006 (GVBl. S. 942), in Kraft seit 01.01.2007",
        fortgeltung: None,
        nachfolger_muster: r"\bAGSG\b",
    },
    ToterErlass {
        id: "bseuchg",
        name: "Bundes-Seuchengesetz",
        ebene: "Bund",
        muster: r"\bBundes-?[Ss]euchengesetz(?:es)?\b|\bBSeuchG\b",
        aufgehoben_ab: 20010101,
        nachfolger: "Infektionsschutzgesetz (IfSG)",
        nachfolger_slug: Some("ifsg"),
        beleg: "aufgehoben durch Art. 5 Abs. 1 Nr. 1 des Seuchenrechtsneuordnungsgesetzes vom 20.07.2000 (BGBl. I S. 1045) mit Wirkung vom 01.01.2001",
        fortgeltung: None,
        nachfolger_muster: r"Infektionsschutzgesetz|\bIfSG\b",
    },
    ToterErlass {
        id: "krw_abfg",
        name: "Kreislaufwirtschafts- und Abfallgesetz",
        ebene: "Bund",
        muster: r"\bKreislaufwirtschafts- und Abfallgesetz(?:es)?\b|\bKrW-/AbfG\b",
        aufgehoben_ab: 20120601,
        nachfolger: "Kreislaufwirtschaftsgesetz (KrWG)",
        nachfolger_slug: Some("krwg"),
        beleg: "aufgehoben durch Art. 6 Abs. 1 Satz 2 des Gesetzes zur Neuordnung des Kreislaufwirtschafts- und Abfallrechts vom 24.02.2012 (BGBl. I S. 212) mit Wirkung vom 01.06.2012",
        fortgeltung: None,
        nachfolger_muster: r"Kreislaufwirtschaftsgesetz|\bKrWG\b",
    },
    ToterErlass {
        id: "ii_wobaug",
        name: "Zweites Wohnungsbaugesetz",
        ebene: "Bund",
        muster: r"\bZweiten Wohnungsbaugesetz(?:es)?\b|\bZweites Wohnungsbaugesetz\b|\bII\. ?WoBauG\b",
        aufgehoben_ab: 20020101,
        nachfolger: "Wohnraumförderungsgesetz (WoFG)",
        nachfolger_slug: Some("wofg"),
        beleg: "aufgehoben durch Art. 2 des Gesetzes zur Reform des Wohnungsbaurechts vom 13.09.2001 (BGBl. I S. 2376) mit Wirkung vom 01.01.2002",
        fortgeltung: None,
        nachfolger_muster: r"Wohnraumförderungsgesetz|\bWoFG\b|BayWoFG",
    },
    ToterErlass {
        id: "bbaug",
        name: "Bundesbaugesetz",
        ebene: "Bund",
        muster: r"\bBundesbaugesetz(?:es)?\b|\bBBauG\b",
        aufgehoben_ab: 19870701,
        nachfolger: "Baugesetzbuch (BauGB)",
        nachfolger_slug: Some("bbaug"),
        beleg: "abgelöst durch das Baugesetzbuch (Gesetz über das Baugesetzbuch vom 08.12.1986, BGBl. I S. 2191), in Kraft seit 01.07.1987",
        fortgeltung: Some(
            "§ 233 Abs. 3 BauGB: auf der Grundlage bisheriger Fassungen wirksame Satzungen gelten fort",
        ),
        nachfolger_muster: r"Baugesetzbuch|\bBauGB\b",
    },
    ToterErlass {
        id: "jwg",
        name: "Jugendwohlfahrtsgesetz",
        ebene: "Bund",
        muster: r"\bJugendwohlfahrtsgesetz(?:es)?\b|\bJWG\b",
        aufgehoben_ab: 19910101,
        nachfolger: "Achtes Buch Sozialgesetzbuch (SGB VIII)",
        nachfolger_slug: Some("sgb_8"),
        beleg: "abgelöst durch das Kinder- und Jugendhilfegesetz vom 26.06.1990 (BGBl. I S. 1163), SGB VIII in Kraft seit 01.01.1991",
        fortgeltung: None,
        nachfolger_muster: r"SGB VIII|Achten Buch",
    },
    ToterErlass {
        id: "schwbg",
        name: "Schwerbehindertengesetz",
        ebene: "Bund",
        muster: r"\bSchwerbehindertengesetz(?:es)?\b|\bSchwbG\b",
        aufgehoben_ab: 20010701,
        nachfolger: "Neuntes Buch Sozialgesetzbuch (SGB IX)",
        nachfolger_slug: Some("sgb_9_2018"),
        beleg: "aufgehoben durch Art. 63 SGB IX vom 19.06.2001 (BGBl. I S. 1046) mit Wirkung vom 01.07.2001",
        fortgeltung: None,
        nachfolger_muster: r"SGB IX|Neunten Buch",
    },
    ToterErlass {
        id: "auslg",
        name: "Ausländergesetz",
        ebene: "Bund",
        muster: r"\bAusländergesetz(?:es)?\b|\bAuslG\b",
        aufgehoben_ab: 20050101,
        nachfolger: "Aufenthaltsgesetz (AufenthG)",
        nachfolger_slug: Some("aufenthg_2004"),
        beleg: "aufgehoben durch Art. 15 Abs. 3 Nr. 1 des Zuwanderungsgesetzes vom 30.07.2004 (BGBl. I S. 1950) mit Wirkung vom 01.01.2005",
        fortgeltung: None,
        nachfolger_muster: r"Aufenthaltsgesetz|\bAufenthG\b",
    },
];

static HISTORISCH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:ehemals|ehemalig\w*|früher\w*|seinerzeit|vormals|alte[rn]? Fassung|a\. ?F\.|außer Kraft|gegenstandslos|aufgehoben\w*|abgelöst\w*|bis zum Inkrafttreten)\b").unwrap()
});
static DATIERT_NACH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:\([^()]{1,30}\)\s*)?,?\s*(?:in der Fassung(?: der Bekanntmachung)? )?vom \d{1,2}\.\s?(?:\d{1,2}\.|[A-Za-zä]+)\s?\d{4}|^\s*(?:\([^()]{1,30}\)\s*)?\d{4}\b|^\s*(?:\([^()]{1,30}\)\s*)?in der (?:am|bis zum) [^,;]{1,40} geltenden Fassung").unwrap()
});

/// Landesrechtliche Fortgeltungsanordnungen für Verweise alter Satzungen auf neu
/// nummerierte Landesgesetze. Kuratiert; der Wortlaut wird im Korpustest gegen die Datei geprüft.
#[derive(Debug, Clone, Copy)]
pub struct LandesFortgeltung {
    pub ziel_slug: &'static str,
    /// Gilt für Satzungen, die vor diesem Tag (ISO) erlassen wurden.
    pub erlassen_vor: &'static str,
    pub beleg: &'static str,
    /// Datei relativ zum Datenverzeichnis (`data/`).
    pub datei: &'static str,
    pub wortlaut: &'static str,
}

pub const LANDES_FORTGELTUNG: &[LandesFortgeltung] = &[LandesFortgeltung {
    ziel_slug: "by_baynatschg",
    erlassen_vor: "2011-03-01",
    beleg: "Art. 57 Abs. 8 Satz 1 BayNatSchG (Fortgeltung des Bußgeldtatbestands für Verordnungen nach dem BayNatSchG a. F.)",
    datei: "bayern/baynatschg/art-057.md",
    wortlaut: "Für Zuwiderhandlungen gegen Vorschriften einer nach Art. 7, 8 Abs. 1 und 4, Art. 9 Abs. 1 bis 4, Art. 10 Abs. 2, Art. 11 Abs. 2, Art. 12 oder 48 Abs. 2 des Bayerischen Naturschutzgesetzes in einer nicht mehr geltenden Fassung erlassenen Rechtsverordnung gilt Art. 52 Abs. 1 Nr. 3 des Bayerischen Naturschutzgesetzes in der bis zum 28. Februar 2011 geltenden Fassung fort.",
}];

/// Wie eine Nennung eines aufgehobenen Gesetzes zu werten ist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, PartialOrd, Ord, Hash)]
pub enum Nennungsart {
    /// Dynamische Nennung im verfügenden Text → `zielAufgehoben`.
    Dynamisch,
    /// Eingangsformel/Vorspann: Rechtsgrundlage bei Erlass.
    Eingangsformel,
    /// „ehemals“, „a. F.“, „gegenstandslos“ in der Umgebung.
    AusdruecklichHistorisch,
    /// Datierte Fassung („vom 23.06.1960“, „Bundesbaugesetz 1960“).
    Datiert,
    /// Nachfolger wird im selben Satz mitgenannt („oder BauGB“).
    Uebergangsklausel,
    /// Begründung, Fußnote.
    NichtNormativ,
}

impl Nennungsart {
    pub fn ist_befund(self) -> bool {
        self == Self::Dynamisch
    }
}

/// Treffer eines aufgehobenen Gesetzes in einem (normalisierten) Satz.
#[derive(Debug, Clone)]
pub struct ErlassTreffer {
    pub erlass: &'static ToterErlass,
    pub start: usize,
    pub ende: usize,
}

static KOMPILIERT: LazyLock<Vec<(Regex, Regex)>> = LazyLock::new(|| {
    TOTE_ERLASSE
        .iter()
        .map(|e| {
            (
                Regex::new(e.muster).unwrap(),
                Regex::new(e.nachfolger_muster).unwrap(),
            )
        })
        .collect()
});

pub fn treffer(text: &str) -> Vec<ErlassTreffer> {
    let mut out = Vec::new();
    for (e, (re, _)) in TOTE_ERLASSE.iter().zip(KOMPILIERT.iter()) {
        for m in re.find_iter(text) {
            out.push(ErlassTreffer {
                erlass: e,
                start: m.start(),
                ende: m.end(),
            });
        }
    }
    out.sort_by_key(|t| t.start);
    out
}

/// Bewertet einen Treffer im Satz `satz` (Treffer-Offsets relativ zum Satz).
pub fn bewerten(t: &ErlassTreffer, satz: &str, normativ: bool, eingang: bool) -> Nennungsart {
    if eingang {
        return Nennungsart::Eingangsformel;
    }
    if !normativ {
        return Nennungsart::NichtNormativ;
    }
    let idx = TOTE_ERLASSE
        .iter()
        .position(|e| e.id == t.erlass.id)
        .unwrap_or(0);
    let (_, nachfolger) = &KOMPILIERT[idx];
    let vor = crate::text::ausschnitt(satz, t.start.saturating_sub(90), t.start);
    let nach = &satz[t.ende.min(satz.len())..];
    if HISTORISCH.is_match(vor) || HISTORISCH.is_match(crate::text::ausschnitt(nach, 0, 60)) {
        return Nennungsart::AusdruecklichHistorisch;
    }
    if DATIERT_NACH.is_match(nach) {
        return Nennungsart::Datiert;
    }
    if nachfolger.is_match(satz) {
        return Nennungsart::Uebergangsklausel;
    }
    Nennungsart::Dynamisch
}

// ---------------------------------------------------------------------------------------------
// DM-Altbeträge
// ---------------------------------------------------------------------------------------------

/// Amtlicher Umrechnungskurs 1 EUR = 1,95583 DM (Art. 1 VO (EG) Nr. 2866/98), als Bruch.
pub const DM_JE_EUR_ZAEHLER: u64 = 195_583;
pub const DM_JE_EUR_NENNER: u64 = 100_000;

/// DM-Cent → Euro-Cent, kaufmännisch gerundet (Art. 5 VO (EG) Nr. 1103/97). Spiegel von
/// `dmZuEuroCent` in `LeanRecht/Muenchen/Kernel.lean`.
pub fn dm_zu_euro_cent(dm_cent: u64) -> u64 {
    (dm_cent * DM_JE_EUR_NENNER * 2 + DM_JE_EUR_ZAEHLER) / (2 * DM_JE_EUR_ZAEHLER)
}

static DM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:(\d{1,3}(?:\.\d{3})*|\d+)(?:,(\d{1,2}|--?|–))?\s*,?-*\s*|(hunderttausend|zehntausend|tausend|fünfhundert|hundert)\s+)(DM|Deutsche Mark|Deutschen Mark)\b").unwrap()
});

#[derive(Debug, Clone, Serialize)]
pub struct DmBetrag {
    pub start: usize,
    pub ende: usize,
    pub text: String,
    pub dm_cent: Option<u64>,
    pub euro_cent: Option<u64>,
}

pub fn dm_betraege(text: &str) -> Vec<DmBetrag> {
    DM.captures_iter(text)
        .map(|c| {
            let m = c.get(0).unwrap();
            let dm_cent = if let Some(z) = c.get(1) {
                let euro: u64 = z.as_str().replace('.', "").parse().unwrap_or(0);
                let cent: u64 = c
                    .get(2)
                    .and_then(|x| x.as_str().parse::<u64>().ok())
                    .map(|x| if c[2].len() == 1 { x * 10 } else { x })
                    .unwrap_or(0);
                Some(euro * 100 + cent)
            } else {
                c.get(3).map(|w| {
                    100 * match w.as_str() {
                        "hunderttausend" => 100_000,
                        "zehntausend" => 10_000,
                        "tausend" => 1_000,
                        "fünfhundert" => 500,
                        _ => 100,
                    }
                })
            };
            DmBetrag {
                start: m.start(),
                ende: m.end(),
                text: m.as_str().to_string(),
                dm_cent,
                euro_cent: dm_cent.map(dm_zu_euro_cent),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn treffer_und_bewertung() {
        let s = "Die Anmeldung oder Abmeldung von Personen nach dem Bayerischen Meldegesetz gilt als Anzeige.";
        let t = treffer(s);
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].erlass.id, "baymeldeg");
        assert_eq!(bewerten(&t[0], s, true, false), Nennungsart::Dynamisch);
        assert_eq!(bewerten(&t[0], s, true, true), Nennungsart::Eingangsformel);
        let s = "im Besitz eines nach dem ehemals geltenden Bundesseuchengesetz (§§ 17, 18 BSeuchG) ausgefertigten Zeugnisses";
        let t = treffer(s);
        assert!(
            t.iter()
                .all(|x| bewerten(x, s, true, false) == Nennungsart::AusdruecklichHistorisch)
        );
        let s = "wenn der Umlegungsplan (nach § 66 des Bundesbaugesetzes oder BauGB) bekanntgemacht worden ist";
        let t = treffer(s);
        assert_eq!(
            bewerten(&t[0], s, true, false),
            Nennungsart::Uebergangsklausel
        );
        let s = "aufgrund von § 25 Abs. 1 des Bundesbaugesetzes vom 23.06.1960 (BGBl. I S. 341)";
        let t = treffer(s);
        assert_eq!(bewerten(&t[0], s, true, false), Nennungsart::Datiert);
        // Generisches „Meldegesetz“ ohne Land ist nicht im Register (bleibt offen).
        assert!(treffer("Hauptwohnung im Sinne des Meldegesetzes").is_empty());
    }

    #[test]
    fn dm_umrechnung() {
        assert_eq!(dm_zu_euro_cent(195_583), 100_000);
        // 100.000 DM = 51.129,19 EUR
        assert_eq!(dm_zu_euro_cent(10_000_000), 5_112_919);
        let b = dm_betraege("Geldbuße bis zu 100.000,-- DM belegt");
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].dm_cent, Some(10_000_000));
        let b = dm_betraege("höchstens 7,50 DM je Meter");
        assert_eq!(b[0].dm_cent, Some(750));
        assert_eq!(b[0].euro_cent, Some(383));
        let b = dm_betraege("bis zu hunderttausend Deutsche Mark belegt");
        assert_eq!(b[0].dm_cent, Some(10_000_000));
        assert!(dm_betraege("90,-- Euro").is_empty());
    }
}
