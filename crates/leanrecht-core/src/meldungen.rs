//! Normfehler-Meldungen and Fix-Tracker.
//!
//! For every verified statutory defect of the audit registry (`urteil: echter_fehler`) this
//! module drafts a one-page report for the competent federal ministry: the exact wording from
//! the raw GII XML with file SHA-256 and byte span, the official evidence, the Lean 4
//! certificate, and a repair command drafted after the *Handbuch der Rechtsförmlichkeit*.
//!
//! The repair is not just prose: it is a complete mini amending act (Artikel 1 amendment,
//! Artikel 2 Inkrafttreten) that `hdr.rs` compiles and `ci-lint` applies against all 6,153
//! laws. A report claims "Gegenprobe bestanden" only if the act removes every broken citation
//! of the finding and introduces none.
//!
//! Nothing is ever sent: every report says so on its first line. The lifecycle status is
//! derived from data (scanner still reports the defect, a bill already repairs it) plus an
//! optional hand-maintained `status.json` for the step only a human can take (sending it).

use crate::audit::{AuditEintrag, AuditRegistry, Urteil};
use crate::cilint::{self, EntwurfInfo};
use crate::gii::{self, sha256_hex};
use crate::hdr;
use crate::model::{NormIndex, Pfad};
use crate::sanctions::Korpus;
use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub const ENTWURF_HINWEIS: &str = "Entwurf zur Prüfung vor Versand — kein automatischer Versand.";

// ---------------------------------------------------------------------------------------------
// Ministries and curated drafting table
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Ministerium {
    pub kurz: &'static str,
    pub name: &'static str,
    /// Designation before the 2025 reorganisation of portfolios, if it changed.
    pub vormals: Option<&'static str>,
}

pub const BMF: Ministerium = Ministerium {
    kurz: "BMF",
    name: "Bundesministerium der Finanzen",
    vormals: None,
};
pub const BMWE: Ministerium = Ministerium {
    kurz: "BMWE",
    name: "Bundesministerium für Wirtschaft und Energie",
    vormals: Some("BMWK"),
};
pub const BMUKN: Ministerium = Ministerium {
    kurz: "BMUKN",
    name: "Bundesministerium für Umwelt, Klimaschutz, Naturschutz und nukleare Sicherheit",
    vormals: Some("BMUV"),
};
pub const BMI: Ministerium = Ministerium {
    kurz: "BMI",
    name: "Bundesministerium des Innern",
    vormals: None,
};
pub const BMV: Ministerium = Ministerium {
    kurz: "BMV",
    name: "Bundesministerium für Verkehr",
    vormals: Some("BMDV"),
};
pub const BMG: Ministerium = Ministerium {
    kurz: "BMG",
    name: "Bundesministerium für Gesundheit",
    vormals: None,
};
pub const BMLEH: Ministerium = Ministerium {
    kurz: "BMLEH",
    name: "Bundesministerium für Landwirtschaft, Ernährung und Heimat",
    vormals: Some("BMEL"),
};

/// Gesetz or Verordnung: decides the subject of the Inkrafttreten sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Rang {
    Gesetz,
    Verordnung,
}

/// Curated drafting data of one report. Everything else (wording, hashes, spans, Eingangssatz
/// with Fundstellen, certificates, evidence) is read from the data.
#[derive(Debug, Clone, Copy)]
pub struct Vorlage {
    pub id: &'static str,
    pub slug: &'static str,
    pub ministerium: Ministerium,
    pub normgeber: &'static str,
    pub rang: Rang,
    /// "Die Allgemeine Waffengesetz-Verordnung" (article included).
    pub nominativ: &'static str,
    /// "der Allgemeinen Waffengesetz-Verordnung".
    pub genitiv: &'static str,
    /// Common location of all commands ("§ 42"); the commands are then relative to it.
    pub ort: Option<&'static str>,
    /// HdR commands. With one command and no `ort` the law designation is embedded in it.
    pub befehle: &'static [&'static str],
    pub erlaeuterung: &'static str,
    pub pruefhinweis: Option<&'static str>,
}

pub const VORLAGEN: &[Vorlage] = &[
    Vorlage {
        id: "ao-31b-3a",
        slug: "ao_1977",
        ministerium: BMF,
        normgeber: "Bundestag (Gesetz); federführend BMF",
        rang: Rang::Gesetz,
        nominativ: "Die Abgabenordnung",
        genitiv: "der Abgabenordnung",
        ort: None,
        befehle: &[],
        erlaeuterung: "Die Reparatur liegt bereits im Gesetzgebungsverfahren: BR-Drs. 692/26 fasst § 31b Absatz 3a neu (Art. 10, S. 68) und fügt GwG § 50a ein (Art. 19 Nr. 30, S. 104). Beide Artikel treten am Tag nach der Verkündung in Kraft und lösen den Verweis nur gemeinsam auf (Stichtags-Atomarität, Lean-Satz im CI-Zertifikat). Eine eigene Meldung ist nicht nötig, solange der Beschluss nicht scheitert oder Art. 10 und Art. 19 getrennt werden.",
        pruefhinweis: Some(
            "Falls Art. 10 oder Art. 19 Nr. 30 im weiteren Verfahren entfällt, bleibt der Verweis auf den nicht existierenden § 50c GwG bestehen; dann Meldung an das BMF.",
        ),
    },
    Vorlage {
        id: "wphg-120-8-122",
        slug: "wphg",
        ministerium: BMF,
        normgeber: "Bundestag (Gesetz); federführend BMF",
        rang: Rang::Gesetz,
        nominativ: "Das Wertpapierhandelsgesetz",
        genitiv: "des Wertpapierhandelsgesetzes",
        ort: None,
        befehle: &[
            "In § 120 Absatz 8 Nummer 122 wird die Angabe „, vorbehaltlich der Regelung zu § 26e des Börsengesetzes,“ gestrichen.",
        ],
        erlaeuterung: "Der Vorbehalt verweist auf § 26e BörsG, der seit 10.02.2026 aufgehoben ist; die Aussetzung nach § 53 BörsG endete am 27.02.2023. Der Vorbehalt ist gegenstandslos und wird ersatzlos gestrichen; der Bußgeldtatbestand selbst bleibt unverändert.",
        pruefhinweis: Some(
            "Gesondert zu klären: Die Pflichtverweisung „§ 82 Absatz 11“ zeigt ins Leere (§ 82 endet mit Absatz 9). Die richtige Zielvorschrift ist nicht belegt; dafür wird bewusst kein Befehl vorgeschlagen.",
        ),
    },
    Vorlage {
        id: "boersg-50-2-22",
        slug: "b_rsg_2007",
        ministerium: BMF,
        normgeber: "Bundestag (Gesetz); federführend BMF",
        rang: Rang::Gesetz,
        nominativ: "Das Börsengesetz",
        genitiv: "des Börsengesetzes",
        ort: None,
        befehle: &["§ 50 Absatz 2 Nummer 22 wird aufgehoben."],
        erlaeuterung: "Nummer 22 ahndet ausschließlich Verstöße gegen § 26e Satz 1, der aufgehoben ist. Ohne Bezugsnorm hat der Tatbestand keinen Anwendungsbereich; die Nummer wird aufgehoben (bleibt als „(weggefallen)“ stehen, keine Umnummerierung).",
        pruefhinweis: None,
    },
    Vorlage {
        id: "awaffv-34-11",
        slug: "awaffv",
        ministerium: BMI,
        normgeber: "Bundesministerium des Innern (Verordnung, Eingangsformel)",
        rang: Rang::Verordnung,
        nominativ: "Die Allgemeine Waffengesetz-Verordnung",
        genitiv: "der Allgemeinen Waffengesetz-Verordnung",
        ort: None,
        befehle: &["§ 34 Nummer 11 wird aufgehoben."],
        erlaeuterung: "§ 12 ist weggefallen; Nummer 11 knüpft allein an § 12 Absatz 2 Satz 2 an und läuft leer. Die Kette zur Ermächtigung (§ 53 Absatz 1 Nummer 23 WaffG) bleibt für die übrigen Nummern intakt.",
        pruefhinweis: Some(
            "Soll das Betreiben oder Benutzen einer Schießstätte weiter bußgeldbewehrt sein, ist statt der Aufhebung die heute einschlägige Pflicht als Bezugsnorm einzusetzen.",
        ),
    },
    Vorlage {
        id: "tierschnutztv-44-1-44b",
        slug: "tierschnutztv",
        ministerium: BMLEH,
        normgeber: "BMLEH (Verordnung)",
        rang: Rang::Verordnung,
        nominativ: "Die Tierschutz-Nutztierhaltungsverordnung",
        genitiv: "der Tierschutz-Nutztierhaltungsverordnung",
        ort: None,
        befehle: &["§ 44 Absatz 1 Nummer 44b wird aufgehoben."],
        erlaeuterung: "§ 35 hat nur die Absätze 1 bis 5; keiner enthält eine Pflicht zur Anweisung und Anleitung von Personen. Der Tatbestand hat keine Bezugsnorm und wird aufgehoben.",
        pruefhinweis: Some(
            "Ist die Anweisungspflicht an anderer Stelle geregelt, ist diese statt der Aufhebung als Bezugsnorm einzusetzen.",
        ),
    },
    Vorlage {
        id: "gewo-144-2-1b",
        slug: "gewo",
        ministerium: BMWE,
        normgeber: "Bundestag (Gesetz); federführend BMWE",
        rang: Rang::Gesetz,
        nominativ: "Die Gewerbeordnung",
        genitiv: "der Gewerbeordnung",
        ort: None,
        befehle: &[
            "In § 144 Absatz 2 Nummer 1b wird die Angabe „§ 34b Abs. 8, § 34e“ durch die Angabe „§ 34b Abs. 8 oder § 34e“ und die Angabe „oder 3 oder § 38 Abs. 3“ durch die Angabe „oder 3“ ersetzt.",
        ],
        erlaeuterung: "§ 38 Absatz 3 (Verordnungsermächtigung) ist weggefallen. Die Alternative wird gestrichen; das „oder“ der Aufzählung rückt vor das letzte verbleibende Glied.",
        pruefhinweis: None,
    },
    Vorlage {
        id: "enefg-19-1-3",
        slug: "enefg",
        ministerium: BMWE,
        normgeber: "Bundestag (Gesetz); federführend BMWE",
        rang: Rang::Gesetz,
        nominativ: "Das Energieeffizienzgesetz",
        genitiv: "des Energieeffizienzgesetzes",
        ort: None,
        befehle: &[
            "In § 19 Absatz 1 Nummer 3 wird die Angabe „§ 9 Absatz 2 Satz 1“ durch die Angabe „§ 9 Satz 5“ ersetzt.",
        ],
        erlaeuterung: "§ 9 hat keine Absatznummern. Die Pflicht, sich die Umsetzungspläne bestätigen zu lassen, steht im fünften Satz („Unternehmen sind verpflichtet, sich die Vollständigkeit und Richtigkeit … bestätigen zu lassen.“).",
        pruefhinweis: Some(
            "Satzzählung vor Versand am amtlichen Wortlaut gegenzählen: Satz 1 (Erstellungspflicht mit Aufzählung Nummer 1 bis 3), Satz 2 (Wirtschaftlichkeit), Satz 3 (Nutzungsdauer), Satz 4 (Fristbeginn), Satz 5 (Bestätigungspflicht).",
        ),
    },
    Vorlage {
        id: "luftvg-58-1-6",
        slug: "luftvg",
        ministerium: BMV,
        normgeber: "Bundestag (Gesetz); federführend BMV",
        rang: Rang::Gesetz,
        nominativ: "Das Luftverkehrsgesetz",
        genitiv: "des Luftverkehrsgesetzes",
        ort: None,
        befehle: &[
            "In § 58 Absatz 1 Nummer 6 wird die Angabe „§ 21 Abs. 1 oder 4 Satz 1“ durch die Angabe „§ 21 Abs. 1“ ersetzt.",
        ],
        erlaeuterung: "§ 21 Absatz 4 ist weggefallen. Die Alternative „4 Satz 1“ wird gestrichen; die übrigen Alternativen der Nummer 6 bleiben unberührt.",
        pruefhinweis: None,
    },
    Vorlage {
        id: "notsang-28-1-2",
        slug: "notsang",
        ministerium: BMG,
        normgeber: "Bundestag (Gesetz); federführend BMG",
        rang: Rang::Gesetz,
        nominativ: "Das Notfallsanitätergesetz",
        genitiv: "des Notfallsanitätergesetzes",
        ort: None,
        befehle: &[
            "In § 28 Absatz 1 Nummer 2 wird die Angabe „§ 30 Absatz 2“ durch die Angabe „§ 30 Satz 2“ ersetzt.",
        ],
        erlaeuterung: "§ 30 besteht aus einem unnummerierten Absatz mit zwei Sätzen; das Verbot, die Berufsbezeichnung zu führen, steht in Satz 2. Der Fehler steht schon in der Verkündungsfassung (BGBl. 2013 I S. 1348).",
        pruefhinweis: None,
    },
    Vorlage {
        id: "battdg-60-1-2",
        slug: "battdg",
        ministerium: BMUKN,
        normgeber: "Bundestag (Gesetz); federführend BMUKN",
        rang: Rang::Gesetz,
        nominativ: "Das Batterierecht-Durchführungsgesetz",
        genitiv: "des Batterierecht-Durchführungsgesetzes",
        ort: None,
        befehle: &[
            "In § 60 Absatz 1 Nummer 2 wird die Angabe „§ 4 Absatz 3 Nummer 3“ durch die Angabe „§ 4 Absatz 3 Nummer 2“ ersetzt.",
        ],
        erlaeuterung: "§ 4 Absatz 3 endet bei Nummer 2; dort steht das Verbot für Fulfilment-Dienstleister, das § 60 Absatz 1 Nummer 2 beschreibt. Im Verfahren entfiel die frühere Nummer 2 (Online-Plattformen), der Bußgeldtatbestand wurde nicht nachgezogen.",
        pruefhinweis: None,
    },
    Vorlage {
        id: "eigv-41-2-5",
        slug: "eigv",
        ministerium: BMV,
        normgeber: "BMV (Verordnung)",
        rang: Rang::Verordnung,
        nominativ: "Die Eisenbahn-Inbetriebnahmegenehmigungsverordnung",
        genitiv: "der Eisenbahn-Inbetriebnahmegenehmigungsverordnung",
        ort: None,
        befehle: &[
            "In § 41 Absatz 2 Nummer 5 wird die Angabe „§ 38 Absatz 3 Satz 1“ durch die Angabe „§ 38a Absatz 2 Satz 2“ und die Angabe „rechtzeitig einträgt“ durch die Angabe „rechtzeitig mitteilt“ ersetzt.",
        ],
        erlaeuterung: "§ 38 ist weggefallen. Die Pflicht des Halters, Änderungen der Registerangaben auf elektronischem Weg mitzuteilen, steht heute in § 38a Absatz 2 Satz 2; das Tatbestandsverb folgt der neuen Pflicht.",
        pruefhinweis: Some(
            "§ 38a Absatz 2 Satz 2 nennt keine Frist; ob die Modalität „nicht rechtzeitig“ trägt, ist vor Versand zu prüfen.",
        ),
    },
    Vorlage {
        id: "energiestv-111-1-1",
        slug: "energiestv",
        ministerium: BMF,
        normgeber: "BMF (Verordnung)",
        rang: Rang::Verordnung,
        nominativ: "Die Energiesteuer-Durchführungsverordnung",
        genitiv: "der Energiesteuer-Durchführungsverordnung",
        ort: None,
        befehle: &[
            "In § 111 Absatz 1 Nummer 1 wird die Angabe „Abs. 8, 9 Satz 1, Abs. 10 oder Abs. 11“ durch die Angabe „Abs. 8, 9 Satz 1 oder Abs. 11“ und die Angabe „§ 19 Abs. 8 oder Abs. 10, jeweils auch“ durch die Angabe „§ 19 Abs. 8, auch“ ersetzt.",
        ],
        erlaeuterung: "§ 15 Absatz 10 und § 19 Absatz 10 sind jeweils „(weggefallen)“. Beide Alternativen werden gestrichen; bei § 19 entfällt mit der zweiten Alternative das „jeweils“.",
        pruefhinweis: None,
    },
    Vorlage {
        id: "pangv-20-1",
        slug: "pangv_2022",
        ministerium: BMWE,
        normgeber: "BMWE (Verordnung; zuletzt durch Gesetz geändert)",
        rang: Rang::Verordnung,
        nominativ: "Die Preisangabenverordnung",
        genitiv: "der Preisangabenverordnung",
        ort: Some("§ 20 Nummer 1"),
        befehle: &[
            "Die Angabe „§ 15 Absatz 1 Satz 1, § 17 Absatz 2 Satz 1“ wird durch die Angabe „§ 15 Absatz 1 Satz 1 oder § 17 Absatz 2 Satz 1“ ersetzt.",
            "Die Angabe „oder entgegen § 18“ wird gestrichen.",
        ],
        erlaeuterung: "§ 18 ist zum 20.11.2026 gestrichen worden. Das Änderungsgesetz passte § 20 Nummer 5 an, in Nummer 1 blieb „oder entgegen § 18“ stehen. Die Alternative wird gestrichen, das „oder“ rückt vor das letzte verbleibende Glied.",
        pruefhinweis: None,
    },
    Vorlage {
        id: "schsihafv-42",
        slug: "schsihafv",
        ministerium: BMV,
        normgeber: "Generaldirektion Wasserstraßen und Schifffahrt (Verordnung, Eingangsformel); Fachaufsicht BMV",
        rang: Rang::Verordnung,
        nominativ: "Die Schutz- und Sicherheitshafenverordnung",
        genitiv: "der Schutz- und Sicherheitshafenverordnung",
        ort: Some("§ 42"),
        befehle: &[
            "In Nummer 13 wird die Angabe „, § 26 Absatz 3 Satz 1, § 28 Absatz 3 Satz 1 oder § 29 Absatz 3 Satz 2“ gestrichen.",
            "In Nummer 21 wird die Angabe „oder § 27 Absatz 5“ gestrichen.",
            "In Nummer 31 wird die Angabe „oder § 27 Absatz 4“ gestrichen.",
            "Die Nummern 33 und 34 werden aufgehoben.",
        ],
        erlaeuterung: "Alle sieben Bezugsnormen (§ 26 Abs. 3, § 27 Abs. 4–6, § 28 Abs. 3, § 29 Abs. 3) sind aufgehoben; die Hafenregelungen änderten sich 2019 (Entwidmung Brunsbüttel und Kiel-Holtenau). Tote Alternativen werden gestrichen; Nummer 33 und 34 knüpfen nur an aufgehobene Pflichten an und werden aufgehoben.",
        pruefhinweis: None,
    },
    Vorlage {
        id: "tier-lmhv-24-3-2",
        slug: "tier-lmhv",
        ministerium: BMLEH,
        normgeber: "BMLEH (Verordnung)",
        rang: Rang::Verordnung,
        nominativ: "Die Tierische Lebensmittel-Hygieneverordnung",
        genitiv: "der Tierischen Lebensmittel-Hygieneverordnung",
        ort: None,
        befehle: &["§ 24 Absatz 3 Nummer 2 wird aufgehoben."],
        erlaeuterung: "Der heutige § 12 regelt den Begleitschein bei der Beförderung und hat keinen Absatz 2. Die in Nummer 2 geahndete Pflicht zum Inverkehrbringen von Fleisch stand in einer früheren Fassung; der Tatbestand läuft leer.",
        pruefhinweis: None,
    },
    Vorlage {
        id: "bmtierssch-41-2-11",
        slug: "tierseuchschbmv",
        ministerium: BMLEH,
        normgeber: "BMLEH (Verordnung)",
        rang: Rang::Verordnung,
        nominativ: "Die Binnenmarkt-Tierseuchenschutzverordnung",
        genitiv: "der Binnenmarkt-Tierseuchenschutzverordnung",
        ort: None,
        befehle: &[
            "In § 41 Absatz 2 Nummer 11 wird die Angabe „§ 13 Absatz 5, auch in Verbindung mit § 23 Absatz 1, § 13a“ durch die Angabe „§ 13a“ ersetzt.",
        ],
        erlaeuterung: "§ 13 Absatz 5 ist „(weggefallen)“. Die Alternative samt ihrer Verbindung mit § 23 Absatz 1 wird gestrichen; die übrigen Alternativen der Nummer 11 bleiben unverändert.",
        pruefhinweis: None,
    },
    Vorlage {
        id: "tspv-24-5-10",
        slug: "tspv_2013",
        ministerium: BMV,
        normgeber: "Wasser- und Schifffahrtsdirektion Mitte (Verordnung, Eingangsformel), heute Generaldirektion Wasserstraßen und Schifffahrt; Fachaufsicht BMV",
        rang: Rang::Verordnung,
        nominativ: "Die Talsperrenverordnung",
        genitiv: "der Talsperrenverordnung",
        ort: None,
        befehle: &[
            "In § 24 Absatz 5 Nummer 10 wird die Angabe „Nummer 1 Buchstabe f“ durch die Angabe „Nummer 1 Buchstabe e“ ersetzt.",
        ],
        erlaeuterung: "§ 23 Absatz 1 Nummer 1 endet bei Buchstabe e; dort steht die Pflicht zum Wasserskilaufen, die Nummer 10 beschreibt. Nummer 6 bis 9 zitieren die Buchstaben a bis d richtig.",
        pruefhinweis: None,
    },
    Vorlage {
        id: "weinv-53-15",
        slug: "weinv_1995",
        ministerium: BMLEH,
        normgeber: "BMLEH (Verordnung)",
        rang: Rang::Verordnung,
        nominativ: "Die Weinverordnung",
        genitiv: "der Weinverordnung",
        ort: None,
        befehle: &[
            "In § 53 Nummer 15 wird die Angabe „§ 34c Absatz 1 oder 3“ durch die Angabe „§ 34c Absatz 1“ ersetzt.",
        ],
        erlaeuterung: "Die Neufassung des § 34c enthält nur die Absätze 1 und 2; die Alternative „3“ wird gestrichen.",
        pruefhinweis: Some(
            "Entspricht der heutige § 34c Absatz 2 inhaltlich dem früheren Absatz 3, ist statt der Streichung „Absatz 1 oder 2“ einzusetzen.",
        ),
    },
];

pub fn vorlage(id: &str) -> Option<&'static Vorlage> {
    VORLAGEN.iter().find(|v| v.id == id)
}

// ---------------------------------------------------------------------------------------------
// Dates and Fundstellen (GII abbreviations → HdR citation form)
// ---------------------------------------------------------------------------------------------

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

/// (day, month, year) → "11. Juli 2025".
pub fn datum_lang(t: u32, m: u32, j: u32) -> Option<String> {
    let monat = MONATE.get(m.checked_sub(1)? as usize)?;
    Some(format!("{t}. {monat} {j}"))
}

/// "2003-10-27" → "27. Oktober 2003".
pub fn iso_lang(iso: &str) -> Option<String> {
    let mut p = iso.split('-');
    let j = p.next()?.parse().ok()?;
    let m = p.next()?.parse().ok()?;
    let t = p.next()?.parse().ok()?;
    datum_lang(t, m, j)
}

/// GII short citation ("I Nr. 162", "I 1298", "BAnz AT 16.10.2019 V1") of the year `jahr` →
/// "BGBl. 2025 I Nr. 162" / "BGBl. I S. 1298" / "BAnz AT 16.10.2019 V1".
pub fn fundstelle_kurz(rest: &str, jahr: u32) -> String {
    static NR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(I{1,2}) Nr\. (\d+)$").unwrap());
    static SEITE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(I{1,2}) (\d+(?:, \d+)*)$").unwrap());
    let rest = rest.trim().trim_end_matches([';', ',']).trim();
    if let Some(c) = NR.captures(rest) {
        return format!("BGBl. {jahr} {} Nr. {}", &c[1], &c[2]);
    }
    if let Some(c) = SEITE.captures(rest) {
        return format!("BGBl. {} S. {}", &c[1], &c[2]);
    }
    rest.to_string()
}

/// Original promulgation from the XML metadata (`<periodikum>`, `<zitstelle>`).
pub fn fundstelle_ausfertigung(periodikum: &str, zitstelle: &str) -> String {
    static JAHR_REST: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d{4}), (.+)$").unwrap());
    static NR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^Nr\. (\d+)$").unwrap());
    static SEITEN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(\d+(?:, \d+)*)(?: \((\d{4}) (I{1,2}) (\d+)\))?").unwrap());
    let p = periodikum.trim();
    let teil = if p.ends_with("II") {
        "II"
    } else if p.ends_with('I') {
        "I"
    } else {
        ""
    };
    let bgbl = p.starts_with("BGBl");
    match (bgbl, JAHR_REST.captures(zitstelle.trim())) {
        (true, Some(c)) => {
            let jahr = &c[1];
            let rest = &c[2];
            if let Some(n) = NR.captures(rest) {
                format!("BGBl. {jahr} {teil} Nr. {}", &n[1])
            } else if let Some(s) = SEITEN.captures(rest) {
                match (s.get(2), s.get(3), s.get(4)) {
                    (Some(j2), Some(t2), Some(s2)) => format!(
                        "BGBl. {teil} S. {}; {} {} S. {}",
                        &s[1],
                        j2.as_str(),
                        t2.as_str(),
                        s2.as_str()
                    ),
                    _ => format!("BGBl. {teil} S. {}", &s[1]),
                }
            } else {
                format!("BGBl. {teil} {rest}")
            }
        }
        _ if p.starts_with("BAnz") => format!("BAnz {}", zitstelle.trim()),
        (_, Some(c)) => format!("{}. {} S. {}", p.trim_end_matches('.'), &c[1], &c[2]),
        _ => format!("{p} {zitstelle}").trim().to_string(),
    }
}

/// One change record of a GII Standangabe ("Zuletzt geändert durch Art. 1 V v. 11.7.2025 I Nr. 162").
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Aenderung {
    /// "Artikel 1 der Verordnung vom 11. Juli 2025 (BGBl. 2025 I Nr. 162)".
    pub zitat: String,
    pub datum: (u32, u32, u32),
    pub zuletzt: bool,
}

pub fn aenderung_lesen(kommentar: &str) -> Option<Aenderung> {
    static R: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)(zuletzt )?(?:geändert|Änderung)(?: durch)? Art\. (\d+[a-z]*)(?: Abs\. (\d+[a-z]*))? (G|V|VO) v\. (\d{1,2})\.(\d{1,2})\.(\d{4}) (.+?)(?:\s+(?:textlich nachgewiesen|ist berücksichtigt).*)?$").unwrap()
    });
    let c = R.captures(kommentar.trim())?;
    let (t, m, j): (u32, u32, u32) = (c[5].parse().ok()?, c[6].parse().ok()?, c[7].parse().ok()?);
    let art = match c.get(3) {
        Some(a) => format!("Artikel {} Absatz {}", &c[2], a.as_str()),
        None => format!("Artikel {}", &c[2]),
    };
    let akt = if &c[4] == "G" {
        "des Gesetzes"
    } else {
        "der Verordnung"
    };
    Some(Aenderung {
        zitat: format!(
            "{art} {akt} vom {} ({})",
            datum_lang(t, m, j)?,
            fundstelle_kurz(&c[8], j)
        ),
        datum: (j, m, t),
        zuletzt: c.get(1).is_some(),
    })
}

/// "Neugefasst durch Bek. v. 10.5.2007 I 698;" → "10. Mai 2007 (BGBl. I S. 698)".
pub fn neufassung_lesen(kommentar: &str) -> Option<String> {
    static R: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"Neugefasst durch Bek\. v\. (\d{1,2})\.(\d{1,2})\.(\d{4}) ([^;]+)").unwrap()
    });
    let c = R.captures(kommentar)?;
    let (t, m, j): (u32, u32, u32) = (c[1].parse().ok()?, c[2].parse().ok()?, c[3].parse().ok()?);
    Some(format!(
        "{} ({})",
        datum_lang(t, m, j)?,
        fundstelle_kurz(&c[4], j)
    ))
}

/// Promulgation data the Eingangssatz needs, read from the raw XML header.
#[derive(Debug, Clone, Serialize)]
pub struct Stammdaten {
    pub ausfertigung: Option<String>,
    pub fundstelle: Option<String>,
    pub neufassung: Option<String>,
    pub letzte_aenderung: Option<Aenderung>,
    /// Number of change records (decides "durch" vs. "zuletzt durch").
    pub aenderungen_nachgewiesen: bool,
}

pub fn stammdaten(idx: &NormIndex, xml: &str) -> Stammdaten {
    static PERIODIKUM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"<periodikum>([^<]*)</periodikum>").unwrap());
    static ZITSTELLE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"<zitstelle>([^<]*)</zitstelle>").unwrap());
    let kopf = &xml[..xml.len().min(8000)];
    let fundstelle = match (PERIODIKUM.captures(kopf), ZITSTELLE.captures(kopf)) {
        (Some(p), Some(z)) => Some(fundstelle_ausfertigung(&p[1], &z[1])),
        _ => None,
    };
    let mut neufassung = None;
    let mut aenderungen: Vec<Aenderung> = Vec::new();
    for (typ, k) in &idx.standangaben {
        match typ.as_str() {
            "Neuf" => neufassung = neufassung.or_else(|| neufassung_lesen(k)),
            "Stand" => aenderungen.extend(aenderung_lesen(k)),
            // "Änderung durch Art. 2 V v. 24.8.2026 I Nr. 243 textlich nachgewiesen, …": a
            // later change GII has not fully processed yet; it is the latest one.
            "Hinweis" if k.contains("textlich nachgewiesen") => {
                aenderungen.extend(aenderung_lesen(k).map(|a| Aenderung { zuletzt: true, ..a }))
            }
            _ => {}
        }
    }
    let nachgewiesen = !aenderungen.is_empty();
    let letzte = aenderungen.into_iter().max_by_key(|a| a.datum);
    Stammdaten {
        ausfertigung: idx.ausfertigung_datum.as_deref().and_then(iso_lang),
        fundstelle,
        neufassung,
        letzte_aenderung: letzte,
        aenderungen_nachgewiesen: nachgewiesen,
    }
}

/// "vom 27. Oktober 2003 (BGBl. I S. 2123), die zuletzt durch … geändert worden ist" — the
/// designation tail of an Eingangssatz, relative pronoun chosen from the article.
pub fn fundstellen_zusatz(v: &Vorlage, s: &Stammdaten) -> String {
    let pron = if v.nominativ.starts_with("Das") {
        "das"
    } else if v.nominativ.starts_with("Der") {
        "der"
    } else {
        "die"
    };
    let basis = match (&s.neufassung, &s.ausfertigung, &s.fundstelle) {
        (Some(n), _, _) => format!("in der Fassung der Bekanntmachung vom {n}"),
        (None, Some(a), Some(f)) => format!("vom {a} ({f})"),
        (None, Some(a), None) => format!("vom {a}"),
        _ => "[Fundstelle einsetzen]".into(),
    };
    match &s.letzte_aenderung {
        Some(a) if a.zuletzt => format!(
            "{basis}, {pron} zuletzt durch {} geändert worden ist",
            a.zitat
        ),
        Some(a) => format!("{basis}, {pron} durch {} geändert worden ist", a.zitat),
        None => basis,
    }
}

// ---------------------------------------------------------------------------------------------
// Repair act (HdR prose that hdr.rs compiles)
// ---------------------------------------------------------------------------------------------

/// Splits "In § 20 Nummer 1 wird …" / "§ 34 Nummer 11 wird aufgehoben." at the verb.
fn ort_und_rest(befehl: &str) -> Option<(&str, &str)> {
    [" wird ", " werden "]
        .iter()
        .filter_map(|w| befehl.find(w))
        .min()
        .map(|i| (&befehl[..i], &befehl[i + 1..]))
}

/// The complete mini amending act: Artikel 1 (amendment) and Artikel 2 (Inkrafttreten).
pub fn reparatur_text(v: &Vorlage, s: &Stammdaten) -> Result<String> {
    let zusatz = fundstellen_zusatz(v, s);
    let genitiv = v.genitiv;
    let kern = match (v.ort, v.befehle) {
        (_, []) => bail!("{}: keine Befehle", v.id),
        (None, [b]) => {
            let (ort, rest) = ort_und_rest(b).with_context(|| format!("{}: kein Verb", v.id))?;
            format!("{ort} {genitiv} {zusatz}, {rest}")
        }
        (Some(o), bs) => {
            let mut t = format!("{o} {genitiv} {zusatz}, wird wie folgt geändert:");
            for (i, b) in bs.iter().enumerate() {
                t.push_str(&format!("\n{}. {b}", i + 1));
            }
            t
        }
        (None, bs) => {
            let mut t = format!("{} {zusatz}, wird wie folgt geändert:", v.nominativ);
            for (i, b) in bs.iter().enumerate() {
                t.push_str(&format!("\n{}. {b}", i + 1));
            }
            t
        }
    };
    let subjekt = match v.rang {
        Rang::Gesetz => "Dieses Gesetz",
        Rang::Verordnung => "Diese Verordnung",
    };
    Ok(format!(
        "Artikel 1\nÄnderung {genitiv}\n{kern}\n\nArtikel 2\nInkrafttreten\n{subjekt} tritt am Tag nach der Verkündung in Kraft.\n"
    ))
}

// ---------------------------------------------------------------------------------------------
// Lifecycle
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Lebenszyklus {
    /// Defect present, no report sent, no bill repairs it.
    Offen,
    /// A bill in the legislative procedure repairs it.
    ImEntwurf,
    /// Report sent (hand-maintained in `status.json`).
    Gemeldet,
    /// The current GII text no longer contains the defect.
    Behoben,
}

/// Hand-maintained tracker entries (`meldungen/status.json`): only a human records a dispatch.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StatusDatei {
    #[serde(default)]
    pub eintraege: BTreeMap<String, StatusEintrag>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusEintrag {
    pub status: Lebenszyklus,
    #[serde(default)]
    pub datum: Option<String>,
    #[serde(default)]
    pub aktenzeichen: Option<String>,
    #[serde(default)]
    pub notiz: Option<String>,
}

/// Status precedence: a fix visible in the data wins over everything; a recorded dispatch wins
/// over a pending bill; without either the defect is open.
pub fn status_bestimmen(
    behoben_in_daten: bool,
    im_entwurf: bool,
    manuell: Option<Lebenszyklus>,
) -> (Lebenszyklus, &'static str) {
    if behoben_in_daten {
        return (
            Lebenszyklus::Behoben,
            "GII-Daten: Befund nicht mehr vorhanden",
        );
    }
    match manuell {
        Some(Lebenszyklus::Gemeldet) => (Lebenszyklus::Gemeldet, "status.json"),
        Some(Lebenszyklus::Behoben) => (
            Lebenszyklus::Behoben,
            "status.json (Behebung manuell erfasst)",
        ),
        _ if im_entwurf => (
            Lebenszyklus::ImEntwurf,
            "Gesetzentwurf repariert den Befund",
        ),
        _ => (Lebenszyklus::Offen, "Scanner meldet den Befund weiterhin"),
    }
}

// ---------------------------------------------------------------------------------------------
// Report data
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct Fundstelle {
    pub befund_id: Option<String>,
    pub quelle_slug: String,
    pub stelle: String,
    /// Cited unit with its path ("§ 12 Abs. 2 Satz 2").
    pub ziel_einheit: String,
    pub ziel: String,
    pub ziel_detail: String,
    pub status: String,
    pub wortlaut: String,
    pub quelldatei: String,
    pub sha256: String,
    pub byte_span: (usize, usize),
    pub fassung: String,
    /// Raw bytes at the span re-read from the file and checked against the wording.
    pub span_geprueft: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct LeanBeleg {
    pub datei: String,
    pub modul: String,
    pub saetze: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Gegenprobe {
    pub entwurf_sha256: String,
    pub befehle: usize,
    pub nicht_unterstuetzt: usize,
    pub behobene_bestandsfehler: usize,
    /// Of the finding's own broken citations, how many the act removes.
    pub befund_verweise_behoben: usize,
    pub befund_verweise: usize,
    pub neu_eingefuehrte_fehler: usize,
    pub unentscheidbar: usize,
    pub ergebnis: String,
    pub hinweise: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Meldung {
    pub id: String,
    pub datei: String,
    pub fall: String,
    pub gesetz: String,
    pub gii_slug: String,
    pub runde: String,
    pub ministerium: Ministerium,
    pub normgeber: String,
    pub status: Lebenszyklus,
    pub status_quelle: String,
    pub status_datum: Option<String>,
    pub befund_ids: Vec<String>,
    pub fundstellen: Vec<Fundstelle>,
    pub begruendung: String,
    pub belege: Vec<crate::audit::Beleg>,
    pub lean: Vec<LeanBeleg>,
    pub reparatur: String,
    pub reparatur_quelle: String,
    pub erlaeuterung: String,
    pub pruefhinweis: Option<String>,
    pub gegenprobe: Option<Gegenprobe>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MeldungsIndex {
    pub schema: &'static str,
    pub werkzeug: String,
    pub stand: String,
    pub hinweis: &'static str,
    pub meldungen: usize,
    pub befunde: usize,
    pub nach_status: BTreeMap<String, usize>,
    pub nach_ministerium: BTreeMap<String, Vec<String>>,
    pub gegenprobe: BTreeMap<String, usize>,
    pub eintraege: Vec<Meldung>,
}

/// Lean module path and theorem names of a certificate file.
pub fn lean_beleg(root: &Path, datei: &str) -> LeanBeleg {
    static NS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^namespace (\S+)").unwrap());
    static TH: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?m)^theorem (\S+)\s*:\s*(.*?)\s*:=").unwrap());
    let text = std::fs::read_to_string(root.join(datei)).unwrap_or_default();
    let modul = NS
        .captures(&text)
        .map(|c| c[1].to_string())
        .unwrap_or_else(|| {
            format!(
                "LeanRecht.Certs.{}",
                Path::new(datei)
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default()
            )
        });
    let saetze = TH
        .captures_iter(&text)
        .map(|c| format!("{}.{} : {}", modul, &c[1], &c[2]))
        .collect();
    LeanBeleg {
        datei: datei.to_string(),
        modul,
        saetze,
    }
}

/// The finding entries of the current sanction report, keyed by id.
pub fn befunde_aus_bericht(bericht: &Value) -> BTreeMap<String, Value> {
    bericht["befunde"]
        .as_array()
        .map(|bs| {
            bs.iter()
                .filter_map(|b| Some((b["id"].as_str()?.to_string(), b.clone())))
                .collect()
        })
        .unwrap_or_default()
}

fn pfad_aus(v: &Value) -> Pfad {
    let s = |k: &str| v[k].as_str().map(str::to_string);
    Pfad {
        absatz: s("absatz"),
        satz_heuristik: s("satz_heuristik"),
        nummer: s("nummer"),
        buchstabe: s("buchstabe"),
    }
}

/// Wording of the smallest structural unit at `einheit`/`pfad` (number, else paragraph, else
/// unit) and its byte span.
pub fn wortlaut_an(
    idx: &NormIndex,
    einheit: &str,
    pfad: &Pfad,
) -> Option<(String, (usize, usize))> {
    let e = idx.einheit(einheit)?;
    let a = match &pfad.absatz {
        Some(l) => e.gliederung.iter().find(|a| &a.label == l)?,
        None => match e.gliederung.as_slice() {
            [a] => a,
            _ => {
                let n = pfad.nummer.as_ref()?;
                e.gliederung
                    .iter()
                    .find(|a| a.nummern.iter().any(|x| &x.label == n))?
            }
        },
    };
    match &pfad.nummer {
        Some(n) => {
            let n = a.nummern.iter().find(|x| &x.label == n)?;
            Some((n.text.clone(), n.byte_span))
        }
        None => Some((a.text.clone(), a.byte_span)),
    }
}

/// Text content of the raw XML bytes at `span` (tags removed, entities decoded, whitespace
/// normalised) — the independent re-read of the quoted wording.
pub fn roh_text(xml: &[u8], span: (usize, usize)) -> Option<String> {
    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
    let s = std::str::from_utf8(xml.get(span.0..span.1)?).ok()?;
    let t = TAG.replace_all(s, " ");
    let t = t
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&");
    Some(gii::clean_ws(&t))
}

fn ohne_ws(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

pub struct Quellen {
    pub audit: AuditRegistry,
    pub bericht: Value,
    pub status: StatusDatei,
    pub repo_root: PathBuf,
    pub fixtures_dir: PathBuf,
}

impl Quellen {
    pub fn laden(results_dir: &Path, fixtures_dir: &Path, status: Option<&Path>) -> Result<Self> {
        let audit = AuditRegistry::laden(&fixtures_dir.join("audit_verifiziert.json"))?;
        let pfad = results_dir.join("sanctions_report.json");
        let bericht: Value = serde_json::from_str(
            &std::fs::read_to_string(&pfad).with_context(|| format!("{}", pfad.display()))?,
        )?;
        let status = match status.filter(|p| p.exists()) {
            Some(p) => serde_json::from_str(&std::fs::read_to_string(p)?)
                .with_context(|| format!("{} parsen", p.display()))?,
            None => StatusDatei::default(),
        };
        let repo_root = fixtures_dir
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        Ok(Self {
            audit,
            bericht,
            status,
            repo_root,
            fixtures_dir: fixtures_dir.to_path_buf(),
        })
    }
}

fn kurzstatus(s: &str) -> &str {
    match s {
        "ZielAufgehoben" => "zielAufgehoben",
        "ZielFehltInVollstaendigemDokument" => "zielFehltInVollstaendigemDokument",
        "ZielVorhanden" => "zielVorhanden",
        _ => "datenlageOffen",
    }
}

/// Locations of the finding: from the scanner report, re-verified against the raw XML.
fn fundstellen(
    k: &Korpus,
    data_dir: &Path,
    e: &AuditEintrag,
    befunde: &BTreeMap<String, Value>,
) -> Result<Vec<Fundstelle>> {
    let mut out = Vec::new();
    for id in &e.befund_ids {
        let Some(b) = befunde.get(id) else {
            continue;
        };
        let q = &b["verweis"]["quelle"];
        let slug = q["gii_slug"].as_str().unwrap_or_default();
        let einheit = q["einheit"].as_str().unwrap_or_default();
        let pfad = pfad_aus(&q["pfad"]);
        let idx = k
            .get(slug)
            .with_context(|| format!("{slug} nicht im Korpus"))?;
        let datei = gii::find_xml(data_dir, slug)?;
        let roh = std::fs::read(&datei)?;
        let sha = sha256_hex(&roh);
        let (wortlaut, span) = wortlaut_an(idx, einheit, &pfad)
            .with_context(|| format!("{id}: Stelle {einheit}{} nicht gefunden", pfad.anzeige()))?;
        let geprueft = roh_text(&roh, span).is_some_and(|t| ohne_ws(&t) == ohne_ws(&wortlaut))
            && q["source_sha256"].as_str() == Some(sha.as_str());
        let v = &b["verweis"];
        let ziel_einheit = format!(
            "{}{}",
            v["ziel_einheit"].as_str().unwrap_or_default(),
            pfad_aus(&v["ziel_pfad"]).anzeige()
        );
        out.push(Fundstelle {
            befund_id: Some(id.clone()),
            quelle_slug: slug.to_string(),
            stelle: format!("{} {einheit}{}", idx.jurabk, pfad.anzeige()),
            ziel_einheit: v["ziel_einheit"].as_str().unwrap_or_default().to_string(),
            ziel: ziel_einheit,
            ziel_detail: b["ziel_detail"].as_str().unwrap_or_default().to_string(),
            status: kurzstatus(b["status"].as_str().unwrap_or_default()).to_string(),
            wortlaut,
            quelldatei: datei.display().to_string(),
            sha256: sha,
            byte_span: span,
            fassung: idx.fassung_stand.clone(),
            span_geprueft: geprueft,
        });
    }
    Ok(out)
}

/// AO § 31b Abs. 3a (anchor case, outside the sanction scan): read directly from the XML.
fn anker_fundstelle(k: &Korpus, data_dir: &Path) -> Result<(Fundstelle, bool)> {
    let idx = k.get("ao_1977").context("ao_1977 nicht im Korpus")?;
    let pfad = Pfad {
        absatz: Some("3a".into()),
        ..Pfad::default()
    };
    let (wortlaut, span) = wortlaut_an(idx, "§ 31b", &pfad).context("AO § 31b Abs. 3a fehlt")?;
    let datei = gii::find_xml(data_dir, "ao_1977")?;
    let roh = std::fs::read(&datei)?;
    let geprueft = roh_text(&roh, span).is_some_and(|t| ohne_ws(&t) == ohne_ws(&wortlaut));
    let gwg_fehlt = k
        .get("gwg_2017")
        .is_some_and(|g| g.vollstaendig && g.einheit("§ 50c").is_none());
    let noch_defekt = wortlaut.contains("§ 50c des Geldwäschegesetzes") && gwg_fehlt;
    Ok((
        Fundstelle {
            befund_id: None,
            quelle_slug: "ao_1977".into(),
            stelle: format!("{} § 31b Abs. 3a", idx.jurabk),
            ziel_einheit: "§ 50c".into(),
            ziel: "§ 50c GwG".into(),
            ziel_detail: "GwG (vollständig importiert) enthält keinen § 50c".into(),
            status: "zielFehltInVollstaendigemDokument".into(),
            wortlaut,
            quelldatei: datei.display().to_string(),
            sha256: sha256_hex(&roh),
            byte_span: span,
            fassung: idx.fassung_stand.clone(),
            span_geprueft: geprueft,
        },
        noch_defekt,
    ))
}

/// Word commands whose old wording does not occur exactly once at their location.
pub fn mehrdeutige_angaben(k: &Korpus, g: &crate::patch::Aenderungsgesetz) -> Vec<String> {
    let mut out = Vec::new();
    for a in &g.artikel {
        let Some(idx) = k.get(&a.ziel_slug) else {
            continue;
        };
        for op in &a.ops {
            let crate::patch::PatchOp::ReplaceWords {
                enbez, absatz, alt, ..
            } = op
            else {
                continue;
            };
            let Some(e) = idx.einheit(enbez) else {
                continue;
            };
            let text = match absatz {
                Some(l) => e
                    .gliederung
                    .iter()
                    .find(|x| &x.label == l)
                    .map_or(String::new(), |x| x.text.clone()),
                None => e.text.clone(),
            };
            let n = text.matches(alt.as_str()).count();
            if n != 1 {
                out.push(format!(
                    "Angabe „{alt}“ kommt in {enbez}{} {n}-mal vor (erwartet: genau einmal)",
                    absatz
                        .as_ref()
                        .map(|l| format!(" Abs. {l}"))
                        .unwrap_or_default()
                ));
            }
        }
    }
    out
}

/// Runs the repair act through hdr.rs and ci-lint against the whole corpus.
pub fn gegenprobe(
    k: &Korpus,
    text: &str,
    drucksache: &str,
    eigene: &[Fundstelle],
) -> Result<Gegenprobe> {
    let e = hdr::kompiliere(text, &k.registry)?;
    let n_nicht = e.nicht_unterstuetzt().count();
    let info = EntwurfInfo {
        pfad: format!("(Reparaturentwurf {drucksache})"),
        sha256: sha256_hex(text.as_bytes()),
        format: "hdr-prosa",
        drucksache: drucksache.to_string(),
        titel: None,
        quelle: None,
        hinweis: e.gesetz.hinweis.clone(),
        artikel: e.gesetz.artikel.len(),
        befehle: e.befehle.len(),
        nicht_unterstuetzt: n_nicht,
    };
    let lauf = cilint::lint(k, e.gesetz.clone(), info, true);
    let b = &lauf.bericht;
    // A finding counts as repaired when some repaired citation leaves its unit and number and
    // points to its target unit.
    let befund_behoben = eigene
        .iter()
        .filter(|f| {
            b.behobene_bestandsfehler.iter().any(|x| {
                x.quelle_slug == f.quelle_slug
                    && (x.quelle == f.stelle || x.quelle.starts_with(&format!("{} ", f.stelle)))
                    && (x.ziel == f.ziel_einheit
                        || x.ziel.starts_with(&format!("{} ", f.ziel_einheit)))
            })
        })
        .count();
    let mut hinweise: Vec<String> = e
        .nicht_unterstuetzt()
        .map(|x| match &x.op {
            crate::patch::PatchOp::NichtUnterstuetzt { grund, .. } => {
                format!("nicht unterstützt: {grund}")
            }
            _ => String::new(),
        })
        .collect();
    hinweise.extend(
        b.neu_eingefuehrte_fehler
            .iter()
            .map(|f| format!("neu: {} → {} ({})", f.quelle, f.ziel, f.hinweis)),
    );
    // A word command replaces every occurrence in its unit or paragraph; a draft whose quoted
    // wording occurs more than once would silently change other numbers too.
    let mehrdeutig = mehrdeutige_angaben(k, &e.gesetz);
    hinweise.extend(mehrdeutig.iter().cloned());
    let ergebnis = if mehrdeutig.is_empty()
        && b.zusammenfassung.neu_eingefuehrte_fehler == 0
        && n_nicht == 0
        && befund_behoben >= eigene.len()
    {
        "bestanden"
    } else {
        "nicht_bestanden"
    };
    Ok(Gegenprobe {
        entwurf_sha256: sha256_hex(text.as_bytes()),
        befehle: e.befehle.len(),
        nicht_unterstuetzt: n_nicht,
        behobene_bestandsfehler: b.zusammenfassung.behobene_bestandsfehler,
        befund_verweise_behoben: befund_behoben,
        befund_verweise: eigene.len(),
        neu_eingefuehrte_fehler: b.zusammenfassung.neu_eingefuehrte_fehler,
        unentscheidbar: b.zusammenfassung.unentscheidbar,
        ergebnis: ergebnis.into(),
        hinweise,
    })
}

/// Builds every report (no files written).
pub fn erstellen(
    k: &Korpus,
    data_dir: &Path,
    q: &Quellen,
    mit_gegenprobe: bool,
) -> Result<Vec<Meldung>> {
    let befunde = befunde_aus_bericht(&q.bericht);
    let mut out = Vec::new();
    for e in q
        .audit
        .eintraege
        .iter()
        .filter(|e| e.urteil == Urteil::EchterFehler)
    {
        let v = vorlage(&e.id).with_context(|| format!("keine Vorlage für {}", e.id))?;
        let idx = k
            .get(v.slug)
            .with_context(|| format!("{} nicht im Korpus", v.slug))?;
        let xml = std::fs::read_to_string(gii::find_xml(data_dir, v.slug)?)?;
        let st = stammdaten(idx, &xml);
        let ist_anker = e.befund_ids.is_empty();
        let (fundstellen, behoben_in_daten, reparatur, reparatur_quelle, im_entwurf) = if ist_anker
        {
            let (f, defekt) = anker_fundstelle(k, data_dir)?;
            let pfad = q.fixtures_dir.join("br_drs_692_26_hdr.txt");
            let text =
                std::fs::read_to_string(&pfad).with_context(|| format!("{}", pfad.display()))?;
            (
                vec![f],
                !defekt,
                text,
                "BR-Drs. 692/26 (Gesetzesbeschluss, amtliche PDF; fixtures/br_drs_692_26_hdr.txt)"
                    .to_string(),
                true,
            )
        } else {
            let f = fundstellen(k, data_dir, e, &befunde)?;
            let behoben = f.is_empty();
            (
                f,
                behoben,
                reparatur_text(v, &st)?,
                "leanrecht-Entwurf nach HdR (4. Aufl.), maschinell gegengeprüft".to_string(),
                false,
            )
        };
        let manuell = q.status.eintraege.get(&e.id);
        let (status, quelle) =
            status_bestimmen(behoben_in_daten, im_entwurf, manuell.map(|m| m.status));
        let gp = if mit_gegenprobe && !behoben_in_daten {
            let ds = if ist_anker {
                "BR-Drs. 692/26".to_string()
            } else {
                format!("Reparatur {}", e.id)
            };
            Some(gegenprobe(k, &reparatur, &ds, &fundstellen)?)
        } else {
            None
        };
        out.push(Meldung {
            id: e.id.clone(),
            datei: format!("{}.md", e.id),
            fall: e.fall.clone(),
            gesetz: e.gesetz.clone(),
            gii_slug: v.slug.to_string(),
            runde: e.runde.clone(),
            ministerium: v.ministerium,
            normgeber: v.normgeber.to_string(),
            status,
            status_quelle: quelle.to_string(),
            status_datum: manuell.and_then(|m| m.datum.clone()),
            befund_ids: e.befund_ids.clone(),
            fundstellen,
            begruendung: e.begruendung.clone(),
            belege: e.belege.clone(),
            lean: e
                .lean_zertifikate
                .iter()
                .map(|z| lean_beleg(&q.repo_root, z))
                .collect(),
            reparatur,
            reparatur_quelle,
            erlaeuterung: v.erlaeuterung.to_string(),
            pruefhinweis: v.pruefhinweis.map(str::to_string),
            gegenprobe: gp,
        });
    }
    Ok(out)
}

fn status_name(s: Lebenszyklus) -> &'static str {
    match s {
        Lebenszyklus::Offen => "Offen",
        Lebenszyklus::ImEntwurf => "ImEntwurf",
        Lebenszyklus::Gemeldet => "Gemeldet",
        Lebenszyklus::Behoben => "Behoben",
    }
}

fn md_zelle(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ")
}

/// The one-page Markdown report.
pub fn markdown(m: &Meldung, stand: &str, werkzeug: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!("# Normfehler-Meldung: {}\n\n", m.fall));
    s.push_str(&format!("> **{ENTWURF_HINWEIS}**\n\n"));
    let min = match m.ministerium.vormals {
        Some(v) => format!(
            "{} ({}; bis 2025 {v})",
            m.ministerium.name, m.ministerium.kurz
        ),
        None => format!("{} ({})", m.ministerium.name, m.ministerium.kurz),
    };
    let status = match &m.status_datum {
        Some(d) => format!("{} ({d}; {})", status_name(m.status), m.status_quelle),
        None => format!("{} ({})", status_name(m.status), m.status_quelle),
    };
    s.push_str("| | |\n|---|---|\n");
    for (k, v) in [
        ("Meldung", format!("`{}`", m.id)),
        ("Status", status),
        ("Zuständig", min),
        ("Normgeber", m.normgeber.clone()),
        ("Prüfrunde", format!("{} (Stand {stand})", m.runde)),
    ] {
        s.push_str(&format!("| {k} | {} |\n", md_zelle(&v)));
    }
    s.push_str("\n## Befund\n\n");
    for f in &m.fundstellen {
        s.push_str(&format!(
            "**{}** verweist auf **{}** – `{}` ({}).\n\n> „{}“\n\n",
            f.stelle, f.ziel, f.status, f.ziel_detail, f.wortlaut
        ));
    }
    s.push_str(&format!("{}\n\n", m.begruendung));
    s.push_str("## Provenienz\n\n");
    let mut dateien: Vec<(&str, &str, &str)> = Vec::new();
    for f in &m.fundstellen {
        if !dateien.iter().any(|(d, _, _)| *d == f.quelldatei) {
            dateien.push((&f.quelldatei, &f.sha256, &f.fassung));
        }
    }
    for (d, sha, fassung) in dateien {
        s.push_str(&format!(
            "- Quelle `{d}`, SHA-256 `{sha}`, Fassung: {fassung}\n"
        ));
    }
    for f in &m.fundstellen {
        s.push_str(&format!(
            "- {}: Bytes [{}, {}){}\n",
            f.stelle,
            f.byte_span.0,
            f.byte_span.1,
            if f.span_geprueft {
                " – Wortlaut gegen Roh-XML gegengelesen"
            } else {
                " – **Span nicht bestätigt**"
            }
        ));
    }
    for b in &m.belege {
        s.push_str(&format!("- Beleg ({}): [{}]({})\n", b.art, b.titel, b.url));
    }
    for l in &m.lean {
        s.push_str(&format!("- Lean 4: `{}` (Modul `{}`)\n", l.datei, l.modul));
        for t in l.saetze.iter().take(3) {
            s.push_str(&format!("  - `theorem {t}` – `by decide`\n"));
        }
    }
    s.push_str("\n## Reparaturvorschlag (HdR)\n\n");
    s.push_str(&format!(
        "Quelle: {}\n\n```text\n{}\n```\n\n",
        m.reparatur_quelle,
        m.reparatur.trim_end()
    ));
    s.push_str(&format!("{}\n\n", m.erlaeuterung));
    if let Some(p) = &m.pruefhinweis {
        s.push_str(&format!("**Prüfhinweis:** {p}\n\n"));
    }
    if let Some(g) = &m.gegenprobe {
        s.push_str(&format!(
            "**Maschinelle Gegenprobe** (`hdr.rs` + `ci-lint` gegen alle Gesetze, Entwurf SHA-256 `{}`): {} Befehle, {} nicht unterstützt; behoben {} (davon {}/{} Verweise dieses Befunds), neu eingeführt {}, unentscheidbar {} → **{}**.\n",
            &g.entwurf_sha256[..16],
            g.befehle,
            g.nicht_unterstuetzt,
            g.behobene_bestandsfehler,
            g.befund_verweise_behoben,
            g.befund_verweise,
            g.neu_eingefuehrte_fehler,
            g.unentscheidbar,
            g.ergebnis
        ));
        for h in g.hinweise.iter().take(5) {
            s.push_str(&format!("- {h}\n"));
        }
        s.push('\n');
    }
    s.push_str(&format!(
        "---\n*Erzeugt von {werkzeug} aus `fixtures/audit_verifiziert.json`, `results/sanctions_report.json` und dem GII-XML. Redaktioneller Hinweis, keine Rechtsberatung. {ENTWURF_HINWEIS}*\n"
    ));
    s
}

pub fn index(meldungen: Vec<Meldung>, stand: &str) -> MeldungsIndex {
    let mut nach_status = BTreeMap::new();
    let mut nach_min: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut gp = BTreeMap::new();
    for m in &meldungen {
        *nach_status
            .entry(status_name(m.status).to_string())
            .or_default() += 1;
        nach_min
            .entry(m.ministerium.kurz.to_string())
            .or_default()
            .push(m.id.clone());
        let e = m
            .gegenprobe
            .as_ref()
            .map_or("ohne", |g| g.ergebnis.as_str());
        *gp.entry(e.to_string()).or_default() += 1;
    }
    MeldungsIndex {
        schema: "leanrecht.meldungen/1",
        werkzeug: format!("leanrecht {}", env!("CARGO_PKG_VERSION")),
        stand: stand.to_string(),
        hinweis: ENTWURF_HINWEIS,
        meldungen: meldungen.len(),
        befunde: meldungen.iter().map(|m| m.befund_ids.len().max(1)).sum(),
        nach_status,
        nach_ministerium: nach_min,
        gegenprobe: gp,
        eintraege: meldungen,
    }
}

/// Writes `<out>/<id>.md` for every report and returns the index.
pub fn schreiben(meldungen: Vec<Meldung>, out: &Path, stand: &str) -> Result<MeldungsIndex> {
    std::fs::create_dir_all(out)?;
    let werkzeug = format!("leanrecht {}", env!("CARGO_PKG_VERSION"));
    for m in &meldungen {
        std::fs::write(out.join(&m.datei), markdown(m, stand, &werkzeug))?;
    }
    Ok(index(meldungen, stand))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_verified_defect_has_a_drafting_template() {
        let pfad =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/audit_verifiziert.json");
        let r = AuditRegistry::laden(&pfad).unwrap();
        let echte: Vec<&AuditEintrag> = r
            .eintraege
            .iter()
            .filter(|e| e.urteil == Urteil::EchterFehler)
            .collect();
        assert_eq!(echte.len(), 18);
        assert_eq!(
            echte
                .iter()
                .map(|e| e.befund_ids.len().max(1))
                .sum::<usize>(),
            25
        );
        for e in echte {
            let v = vorlage(&e.id).unwrap_or_else(|| panic!("{} ohne Vorlage", e.id));
            assert!(v.befehle.is_empty() == e.befund_ids.is_empty(), "{}", e.id);
            for b in v.befehle {
                assert!(b.ends_with('.'), "{}: {b}", e.id);
                assert_eq!(
                    b.matches('„').count(),
                    b.matches('“').count(),
                    "{}: {b}",
                    e.id
                );
            }
        }
        assert_eq!(VORLAGEN.len(), 18);
    }

    #[test]
    fn gii_abbreviations_become_hdr_citations() {
        let a = aenderung_lesen("Zuletzt geändert durch Art. 1 V v. 11.7.2025 I Nr. 162").unwrap();
        assert_eq!(
            a.zitat,
            "Artikel 1 der Verordnung vom 11. Juli 2025 (BGBl. 2025 I Nr. 162)"
        );
        assert!(a.zuletzt);
        let a = aenderung_lesen("Geändert durch Art. 2 V v. 17.6.2020 I 1298").unwrap();
        assert_eq!(
            a.zitat,
            "Artikel 2 der Verordnung vom 17. Juni 2020 (BGBl. I S. 1298)"
        );
        assert!(!a.zuletzt);
        let a = aenderung_lesen("Zuletzt geändert Art. 7c G v. 19.7.2023 I Nr. 197").unwrap();
        assert_eq!(
            a.zitat,
            "Artikel 7c des Gesetzes vom 19. Juli 2023 (BGBl. 2023 I Nr. 197)"
        );
        let a = aenderung_lesen(
            "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197",
        )
        .unwrap();
        assert_eq!(
            a.zitat,
            "Artikel 12 Absatz 4 des Gesetzes vom 29. Juni 2026 (BGBl. 2026 I Nr. 197)"
        );
        let a =
            aenderung_lesen("Zuletzt geändert durch Art. 1 V v. 30.9.2019 BAnz AT 16.10.2019 V1")
                .unwrap();
        assert_eq!(
            a.zitat,
            "Artikel 1 der Verordnung vom 30. September 2019 (BAnz AT 16.10.2019 V1)"
        );
        let a = aenderung_lesen(
            "Änderung durch Art. 2 V v. 24.8.2026 I Nr. 243 textlich nachgewiesen, dokumentarisch noch nicht abschließend bearbeitet",
        )
        .unwrap();
        assert_eq!(
            a.zitat,
            "Artikel 2 der Verordnung vom 24. August 2026 (BGBl. 2026 I Nr. 243)"
        );
        assert_eq!(
            neufassung_lesen("Neugefasst durch Bek. v. 10.5.2007 I 698;").as_deref(),
            Some("10. Mai 2007 (BGBl. I S. 698)")
        );
        assert_eq!(
            neufassung_lesen("Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;").as_deref(),
            Some("23. Januar 2025 (BGBl. 2025 I Nr. 24)")
        );
        assert_eq!(
            fundstelle_ausfertigung("BGBl I", "2003, 2123"),
            "BGBl. I S. 2123"
        );
        assert_eq!(
            fundstelle_ausfertigung("BGBl I", "2023, Nr. 309"),
            "BGBl. 2023 I Nr. 309"
        );
        assert_eq!(
            fundstelle_ausfertigung("BGBl. I", "2025, Nr. 233"),
            "BGBl. 2025 I Nr. 233"
        );
        assert_eq!(
            fundstelle_ausfertigung("BGBl I", "1976, 613 (1977 I 269)"),
            "BGBl. I S. 613; 1977 I S. 269"
        );
        assert_eq!(
            fundstelle_ausfertigung("BAnz", "AT 17.01.2017 V1"),
            "BAnz AT 17.01.2017 V1"
        );
        assert_eq!(
            fundstelle_ausfertigung("VkBl", "2013, 331"),
            "VkBl. 2013 S. 331"
        );
    }

    #[test]
    fn lifecycle_precedence() {
        use Lebenszyklus::*;
        assert_eq!(status_bestimmen(true, true, Some(Gemeldet)).0, Behoben);
        assert_eq!(status_bestimmen(false, true, Some(Gemeldet)).0, Gemeldet);
        assert_eq!(status_bestimmen(false, true, None).0, ImEntwurf);
        assert_eq!(status_bestimmen(false, false, None).0, Offen);
        assert_eq!(status_bestimmen(false, false, Some(Offen)).0, Offen);
    }

    #[test]
    fn repair_act_embeds_the_designation_or_lists_commands() {
        let st = Stammdaten {
            ausfertigung: Some("27. Oktober 2003".into()),
            fundstelle: Some("BGBl. I S. 2123".into()),
            neufassung: None,
            letzte_aenderung: aenderung_lesen(
                "Zuletzt geändert durch Art. 1 V v. 11.7.2025 I Nr. 162",
            ),
            aenderungen_nachgewiesen: true,
        };
        let t = reparatur_text(vorlage("awaffv-34-11").unwrap(), &st).unwrap();
        assert!(t.starts_with("Artikel 1\nÄnderung der Allgemeinen Waffengesetz-Verordnung\n§ 34 Nummer 11 der Allgemeinen Waffengesetz-Verordnung vom 27. Oktober 2003 (BGBl. I S. 2123), die zuletzt durch Artikel 1 der Verordnung vom 11. Juli 2025 (BGBl. 2025 I Nr. 162) geändert worden ist, wird aufgehoben.\n"), "{t}");
        assert!(t.ends_with("Diese Verordnung tritt am Tag nach der Verkündung in Kraft.\n"));
        let t = reparatur_text(vorlage("schsihafv-42").unwrap(), &st).unwrap();
        assert!(
            t.contains("§ 42 der Schutz- und Sicherheitshafenverordnung vom"),
            "{t}"
        );
        assert!(
            t.contains("\n4. Die Nummern 33 und 34 werden aufgehoben.\n"),
            "{t}"
        );
    }
}
