//! Zweitwohnungsteuer München (ZwStS, Stadtrecht Nr. 997) mit Art. 3 Abs. 3 BayKAG —
//! Rust-Spiegel von `lean/LeanRecht/Muenchen/Zweitwohnungsteuer.lean`.
//!
//! Exakte Ganzzahlarithmetik in Cent (Einkünfte, Mieten, Steuer), vollen Euro
//! (Bemessungsgrundlage) und Viertelcent (Teiljahresbetrag). Der Steuersatz hängt vom Steuerjahr
//! ab (§ 5: 9 % bis 2021, 18 % ab 2022). Jede Rechenregel trägt das wörtliche
//! Zitat aus der Datei auf der Platte; [`belege`] prüft Wortlaut, SHA-256 und Byte-Span.

use leanrecht_core::gii::sha256_hex;
use serde::Serialize;
use std::path::Path;

/// § 4 Abs. 1 und 2 ZwStS: welche Miete vereinbart ist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Mietart {
    /// § 4 Abs. 1: Jahresnettokaltmiete.
    Nettokalt,
    /// § 4 Abs. 2 Satz 1: Bruttokaltmiete, Abzug 10 %.
    Bruttokalt,
    /// § 4 Abs. 2 Satz 2: Bruttowarmmiete, Abzug 20 %.
    Bruttowarm,
}

impl Mietart {
    pub const ALLE: [Mietart; 3] = [Self::Nettokalt, Self::Bruttokalt, Self::Bruttowarm];

    /// Code wie `Mietart.code` in Lean.
    pub const fn code(self) -> u64 {
        match self {
            Self::Nettokalt => 0,
            Self::Bruttokalt => 1,
            Self::Bruttowarm => 2,
        }
    }

    /// Anteil der Miete in Prozent, der als Nettokaltmiete gilt.
    pub fn prozent(self) -> u64 {
        match self {
            Self::Nettokalt => 100,
            Self::Bruttokalt => 90,
            Self::Bruttowarm => 80,
        }
    }
}

/// § 4 Abs. 1, 2 und 4: Bemessungsgrundlage in vollen Euro (abgerundet) aus der Jahresmiete in
/// Cent. Exakt: ⌊Miete · p / 100 / 100⌋ = ⌊Miete · p / 10 000⌋.
pub fn bemessungsgrundlage_euro(art: Mietart, jahresmiete_cent: u64) -> u64 {
    jahresmiete_cent * art.prozent() / 10_000
}

/// § 5 ZwStS: 9 v. H. für die Steuerjahre bis 2021 (Ursprungsfassung vom 22.12.2006), 18 v. H.
/// ab dem Steuerjahr 2022 (Änderungssatzung vom 06.07.2021, MüABl. S. 524, gültig ab 01.01.2022).
pub fn steuersatz_prozent(jahr: u64) -> u64 {
    if jahr < 2022 { 9 } else { 18 }
}

/// § 5: p v. H. der Bemessungsgrundlage; p % von B Euro sind genau p·B Cent.
pub fn jahressteuer_cent(jahr: u64, bemessung_euro: u64) -> u64 {
    steuersatz_prozent(jahr) * bemessung_euro
}

/// § 6 Abs. 2 ZwStS (und § 11 für 2006): erster Monat der Steuerpflicht. Die Folgemonatsregel
/// gilt auch für einen Eintritt am Monatsersten (VG München, M 10 K 21.1982 u. a., Rn. 3 und 40:
/// Mietbeginn 1. Juli, Steuerbeginn 1. August). 2006 frühestens Februar.
pub fn beginn(jahr: u64, eintritt: Option<(u64, u64)>) -> u64 {
    if jahr == 2006 {
        match eintritt {
            None => 2,
            Some((m, t)) if m < 2 || (m == 2 && t == 1) => 2,
            Some((m, _)) => m + 1,
        }
    } else {
        match eintritt {
            None | Some((1, 1)) => 1,
            Some((m, _)) => m + 1,
        }
    }
}

/// § 6 Abs. 2 und 3: Monate der Steuerpflicht im Kalenderjahr `jahr`. `eintritt` = (Monat, Tag)
/// des Eintritts der Zweitwohnungseigenschaft im Jahr (`None` = schon vor dem Jahr),
/// `wegfall_monat` = Monat des Wegfalls (`None` = besteht fort).
pub fn monate(jahr: u64, eintritt: Option<(u64, u64)>, wegfall_monat: Option<u64>) -> u64 {
    let b = beginn(jahr, eintritt);
    let ende = wegfall_monat.unwrap_or(12);
    if b <= ende { ende + 1 - b } else { 0 }
}

/// Teiljahresbetrag (§ 6 Abs. 1 Satz 3, § 11) in **Viertelcent**, exakt:
/// p·B·m/12 Cent = (p/3)·B·m Viertelcent für p ∈ {9, 18}.
pub fn teilsteuer_viertelcent(jahr: u64, bemessung_euro: u64, monate: u64) -> u64 {
    steuersatz_prozent(jahr) / 3 * (bemessung_euro * monate)
}

/// Art. 3 Abs. 3 Satz 2 und 3 BayKAG: 29 000 € bzw. 37 000 € (Ehegatten, Lebenspartner).
pub fn grenze_cent(gemeinsam: bool) -> u64 {
    if gemeinsam { 3_700_000 } else { 2_900_000 }
}

/// Art. 3 Abs. 3 Satz 4 und 5 BayKAG: Einkünfte des vorletzten Jahres (plus nicht
/// steuerpflichtiger Rentenanteil), oder die voraussichtlich niedrigeren des Steuerjahres.
pub fn massgebliche_einkuenfte_cent(
    vorletztes: u64,
    zuschlag_vorletztes: u64,
    steuerjahr: Option<(u64, u64)>,
) -> u64 {
    let e_vor = vorletztes + zuschlag_vorletztes;
    match steuerjahr {
        Some((e, z)) if e + z < e_vor => e + z,
        _ => e_vor,
    }
}

/// Art. 3 Abs. 3 Satz 6 BayKAG: höchster Cent-Betrag, der ein Drittel des Überschusses nicht
/// übersteigt.
pub fn kappung_cent(einkuenfte: u64, grenze: u64) -> u64 {
    einkuenfte.saturating_sub(grenze) / 3
}

/// Festgesetzte Steuer nach Art. 3 Abs. 3 Satz 2–7 BayKAG. `antrag = true` heißt
/// **fristgerechter** Antrag (Satz 7: bis zum Ende des Kalendermonats, der auf das Steuerjahr
/// folgt); ein verspäteter Antrag ist `false`. Der Vorbehalt der Nachforderung (Satz 8) und die
/// Prognose nach Satz 5 werden nicht modelliert.
pub fn festgesetzt_cent(antrag: bool, steuer: u64, einkuenfte: u64, grenze: u64) -> u64 {
    if !antrag {
        steuer
    } else if einkuenfte <= grenze {
        0
    } else {
        steuer.min(kappung_cent(einkuenfte, grenze))
    }
}

/// Dieselbe Festsetzung für einen Teiljahresbetrag in Viertelcent (Lean: `festgesetztViertel`);
/// die Kappung bleibt der größte Cent-Betrag (Satz 6).
pub fn festgesetzt_viertelcent(
    antrag: bool,
    teil_viertel: u64,
    einkuenfte: u64,
    grenze: u64,
) -> u64 {
    if !antrag {
        teil_viertel
    } else if einkuenfte <= grenze {
        0
    } else {
        teil_viertel.min(4 * kappung_cent(einkuenfte, grenze))
    }
}

/// Steuer für ein (Teil-)Jahr in Viertelcent (Lean: `steuerViertel`) — der Rechner auf
/// leanrecht.de/muenchen/ rechnet dieselbe Formel in JavaScript.
#[allow(clippy::too_many_arguments)]
pub fn steuer_viertelcent(
    jahr: u64,
    art: Mietart,
    monatsmiete_cent: u64,
    gemeinsam: bool,
    einkuenfte_cent: u64,
    antrag: bool,
    eintritt: Option<(u64, u64)>,
    wegfall_monat: Option<u64>,
) -> u64 {
    let b = bemessungsgrundlage_euro(art, 12 * monatsmiete_cent);
    let t = teilsteuer_viertelcent(jahr, b, monate(jahr, eintritt, wegfall_monat));
    festgesetzt_viertelcent(antrag, t, einkuenfte_cent, grenze_cent(gemeinsam))
}

/// Ein Fall, dessen festgesetzte Steuer ein benannter Lean-Satz beweist.
#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct LeanBeispiel {
    pub satz: &'static str,
    pub jahr: u64,
    pub art: u64,
    pub miete: u64,
    pub gemeinsam: bool,
    pub einkuenfte: u64,
    pub antrag: bool,
    pub eintritt: Option<(u64, u64)>,
    pub wegfall: Option<u64>,
    pub viertelcent: u64,
}

#[allow(clippy::too_many_arguments)]
const fn beispiel(
    satz: &'static str,
    jahr: u64,
    art: Mietart,
    miete: u64,
    gemeinsam: bool,
    einkuenfte: u64,
    antrag: bool,
    eintritt: Option<(u64, u64)>,
    viertelcent: u64,
) -> LeanBeispiel {
    LeanBeispiel {
        satz,
        jahr,
        art: art.code(),
        miete,
        gemeinsam,
        einkuenfte,
        antrag,
        eintritt,
        wegfall: None,
        viertelcent,
    }
}

/// Die Lean-Beispiele (Zweitwohnungsteuer.lean) als Eingaben des Rechners; Ganzjahresfälle über
/// `steuerViertel_ganzjahr` (4 · `steuerJahr`). Die Seite prüft ihren JavaScript-Kern beim Laden
/// gegen diese Liste.
pub const LEAN_BEISPIELE: [LeanBeispiel; 10] = {
    use Mietart::*;
    [
        beispiel(
            "beispiel_ledig_32000",
            2026,
            Nettokalt,
            100_000,
            false,
            3_200_000,
            true,
            None,
            400_000,
        ),
        beispiel(
            "beispiel_schwelle_35480",
            2026,
            Nettokalt,
            100_000,
            false,
            3_548_000,
            true,
            None,
            864_000,
        ),
        beispiel(
            "beispiel_schwelle_35480",
            2026,
            Nettokalt,
            100_000,
            false,
            3_547_999,
            true,
            None,
            863_996,
        ),
        beispiel(
            "beispiel_schwelle_2021_32240",
            2021,
            Nettokalt,
            100_000,
            false,
            3_224_000,
            true,
            None,
            432_000,
        ),
        beispiel(
            "beispiel_schwelle_2021_32240",
            2021,
            Nettokalt,
            100_000,
            false,
            3_223_999,
            true,
            None,
            431_996,
        ),
        beispiel(
            "beispiel_ehegatten_40000",
            2026,
            Nettokalt,
            100_000,
            true,
            4_000_000,
            true,
            None,
            400_000,
        ),
        beispiel(
            "beispiel_ohne_antrag",
            2026,
            Nettokalt,
            100_000,
            false,
            2_000_000,
            false,
            None,
            864_000,
        ),
        beispiel(
            "beispiel_teiljahr_juli",
            2026,
            Nettokalt,
            100_000,
            false,
            3_300_000,
            true,
            Some((7, 1)),
            360_000,
        ),
        beispiel(
            "paragraph11_beispiel",
            2006,
            Nettokalt,
            100_000,
            false,
            0,
            false,
            None,
            396_000,
        ),
        beispiel(
            "beispiel_bruttokalt_abrundung",
            2026,
            Bruttokalt,
            111_111,
            false,
            0,
            false,
            None,
            863_928,
        ),
    ]
};

/// Gitter für den Bit-für-Bit-Vergleich mit Lean (`gitter` in Zweitwohnungsteuer.lean).
pub const JAHRE: [u64; 3] = [2006, 2021, 2022];
/// Eintritt: schon vor dem Jahr und 1. Juli (VG München).
pub const EINTRITTE: [Option<(u64, u64)>; 2] = [None, Some((7, 1))];
pub const MONATSMIETEN_CENT: [u64; 3] = [83_333, 100_000, 111_111];
pub const EINKUENFTE_EURO: [u64; 7] = [29_000, 29_001, 32_000, 35_480, 37_000, 40_000, 100_000];

/// Code des Eintritts wie `eintrittCode` in Lean: 0 oder 100·Monat + Tag.
pub fn eintritt_code(eintritt: Option<(u64, u64)>) -> u64 {
    eintritt.map_or(0, |(m, t)| 100 * m + t)
}

/// Eine Gitterzeile: `[jahr, art, monatsmiete_cent, gemeinsam, einkuenfte_cent, antrag,
/// eintritt, bemessung_euro, jahressteuer_cent, monate, teil_viertelcent, festgesetzt_viertelcent]`.
pub fn gitterzeile(
    jahr: u64,
    art: Mietart,
    monatsmiete_cent: u64,
    gemeinsam: bool,
    einkuenfte_cent: u64,
    antrag: bool,
    eintritt: Option<(u64, u64)>,
) -> Vec<u64> {
    let b = bemessungsgrundlage_euro(art, 12 * monatsmiete_cent);
    let s = jahressteuer_cent(jahr, b);
    let mo = monate(jahr, eintritt, None);
    let t = teilsteuer_viertelcent(jahr, b, mo);
    let f = festgesetzt_viertelcent(antrag, t, einkuenfte_cent, grenze_cent(gemeinsam));
    vec![
        jahr,
        art.code(),
        monatsmiete_cent,
        gemeinsam as u64,
        einkuenfte_cent,
        antrag as u64,
        eintritt_code(eintritt),
        b,
        s,
        mo,
        t,
        f,
    ]
}

pub fn gitter() -> Vec<Vec<u64>> {
    let mut out = Vec::new();
    for j in JAHRE {
        for art in Mietart::ALLE {
            for m in MONATSMIETEN_CENT {
                for g in [false, true] {
                    for e in EINKUENFTE_EURO {
                        for a in [false, true] {
                            for ein in EINTRITTE {
                                out.push(gitterzeile(j, art, m, g, e * 100, a, ein));
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

/// Lean-Literal der Tabelle (zwischen den Markern in Zweitwohnungsteuer.lean).
pub fn lean_tabelle() -> String {
    let zeilen: Vec<String> = gitter()
        .iter()
        .map(|z| {
            format!(
                "  [{}]",
                z.iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
        .collect();
    format!(
        "def tabelleZwSt : List (List Nat) := [\n{}\n]\n",
        zeilen.join(",\n")
    )
}

// ---------------------------------------------------------------------------------------------
// Wortlautbelege
// ---------------------------------------------------------------------------------------------

/// (Datei relativ zum Datenwurzelverzeichnis, Fundstelle, wörtliches Zitat).
pub const ZITATE: &[(&str, &str, &str)] = &[
    (
        "muenchen/ortsrecht/0997.md",
        "§ 4 Abs. 2 Satz 1 ZwStS",
        "gilt als Nettokaltmiete die um einen Abzug von 10 % verminderte Bruttokaltmiete",
    ),
    (
        "muenchen/ortsrecht/0997.md",
        "§ 4 Abs. 2 Satz 2 ZwStS",
        "gilt als Nettokaltmiete die um einen Abzug von 20 % verminderte Bruttowarmmiete",
    ),
    (
        "muenchen/ortsrecht/0997.md",
        "§ 4 Abs. 4 ZwStS",
        "Die Bemessungsgrundlage ist auf volle Euro abzurunden.",
    ),
    (
        "muenchen/ortsrecht/0997.md",
        "§ 5 ZwStS",
        "Die Steuer beträgt jährlich 18 v.H. der Bemessungsgrundlage.",
    ),
    (
        "muenchen/ortsrecht/0997.md",
        "§ 6 Abs. 1 Satz 3 ZwStS",
        "Besteht die Steuerpflicht nicht während des gesamten Kalenderjahres, ist Besteuerungszeitraum der Teil des Kalenderjahres, in dem die Steuerpflicht besteht.",
    ),
    (
        "muenchen/ortsrecht/0997.md",
        "§ 6 Abs. 2 Satz 2 ZwStS",
        "Tritt die Zweitwohnungseigenschaft erst nach dem 01.01. ein, so entsteht die Steuerpflicht mit dem ersten Tag des auf diesen Zeitpunkt folgenden Monats.",
    ),
    (
        "muenchen/ortsrecht/0997.md",
        "§ 6 Abs. 3 ZwStS",
        "Die Steuerpflicht endet mit Ablauf des Kalendermonats, in dem die Zweitwohnungseigenschaft entfällt.",
    ),
    (
        "muenchen/ortsrecht/0997.md",
        "§ 11 Satz 2 ZwStS",
        "Abweichend von § 5 und § 6 Abs. 1 und 2 gilt für das Jahr 2006:",
    ),
    (
        "muenchen/ortsrecht/0997.md",
        "§ 11 Satz 3 ZwStS",
        "Die Steuerpflicht entsteht am 01. Februar.",
    ),
    (
        "muenchen/ortsrecht/0997.md",
        "§ 11 Satz 4 ZwStS",
        "Der Jahresbetrag beträgt 11/12 der sich aus §§ 4 und 5 ergebenden Beträge.",
    ),
    (
        "bayern/baykag/art-003.md",
        "Art. 3 Abs. 3 Satz 2 BayKAG",
        "Eine Steuer auf das Innehaben einer Wohnung wird nicht erhoben, wenn die Summe der positiven Einkünfte des Steuerpflichtigen nach § 2 Abs. 1, 2 und 5a des Einkommensteuergesetzes (EStG) im vorletzten Jahr vor Entstehen der Steuerpflicht 29 000 € nicht überschritten hat.",
    ),
    (
        "bayern/baykag/art-003.md",
        "Art. 3 Abs. 3 Satz 3 BayKAG",
        "Bei nicht dauernd getrennt lebenden Ehegatten und Lebenspartnern beträgt die Summe der positiven Einkünfte 37 000 €.",
    ),
    (
        "bayern/baykag/art-003.md",
        "Art. 3 Abs. 3 Satz 4 BayKAG",
        "ist den positiven Einkünften der nicht steuerpflichtige Anteil der Leistungen hinzuzurechnen.",
    ),
    (
        "bayern/baykag/art-003.md",
        "Art. 3 Abs. 3 Satz 5 BayKAG",
        "Ist die Summe der positiven Einkünfte im Steuerjahr voraussichtlich niedriger, so ist von den Einkommensverhältnissen dieses Jahres auszugehen.",
    ),
    (
        "bayern/baykag/art-003.md",
        "Art. 3 Abs. 3 Satz 6 BayKAG",
        "Die Steuer wird nicht höher festgesetzt als ein Drittel des Betrags, um den die Summe der positiven Einkünfte 29 000 € bzw. 37 000 € übersteigt.",
    ),
    (
        "bayern/baykag/art-003.md",
        "Art. 3 Abs. 3 Satz 7 BayKAG",
        "Entscheidungen nach den Sätzen 2 bis 6 setzen einen Antrag voraus, der bis zum Ende des Kalendermonats, der auf das Steuerjahr folgt, gestellt sein muss.",
    ),
    (
        "bayern/baykag/art-003.md",
        "Art. 3 Abs. 3 Satz 8 BayKAG",
        "Sie stehen in den Fällen des Satzes 5 unter dem Vorbehalt der Nachforderung.",
    ),
];

#[derive(Debug, Clone, Serialize)]
pub struct Wortlautbeleg {
    pub datei: String,
    pub fundstelle: String,
    pub zitat: String,
    pub datei_sha256: Option<String>,
    pub byte_span: Option<(usize, usize)>,
    pub gefunden: bool,
}

/// Prüft jedes Zitat wörtlich in der Datei unter `daten_dir` (z. B. `data/`).
pub fn belege(daten_dir: &Path) -> Vec<Wortlautbeleg> {
    ZITATE
        .iter()
        .map(|(datei, fundstelle, zitat)| {
            let roh = std::fs::read(daten_dir.join(datei)).ok();
            let sha = roh.as_deref().map(sha256_hex);
            let text = roh.map(|b| String::from_utf8_lossy(&b).into_owned());
            let span = text
                .as_deref()
                .and_then(|t| t.find(zitat).map(|i| (i, i + zitat.len())));
            Wortlautbeleg {
                datei: datei.to_string(),
                fundstelle: fundstelle.to_string(),
                zitat: zitat.to_string(),
                datei_sha256: sha,
                byte_span: span,
                gefunden: span.is_some(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lean_beispiele_im_rechner() {
        for b in LEAN_BEISPIELE {
            let art = Mietart::ALLE[b.art as usize];
            let ist = steuer_viertelcent(
                b.jahr,
                art,
                b.miete,
                b.gemeinsam,
                b.einkuenfte,
                b.antrag,
                b.eintritt,
                b.wegfall,
            );
            assert_eq!(ist, b.viertelcent, "{}", b.satz);
        }
    }

    #[test]
    fn beispiele_wie_in_lean() {
        // § 5: 9 % bis 2021, 18 % ab 2022.
        assert_eq!(
            [2006, 2021, 2022, 2026].map(steuersatz_prozent),
            [9, 9, 18, 18]
        );
        // Satzwechsel: 12.000 € → 1.080 € (2021) und 2.160 € (2022).
        assert_eq!(jahressteuer_cent(2021, 12_000), 108_000);
        assert_eq!(jahressteuer_cent(2022, 12_000), 216_000);
        // 1.000 € Nettokaltmiete im Monat → B = 12.000 €, Steuer 2.160 €.
        let b = bemessungsgrundlage_euro(Mietart::Nettokalt, 1_200_000);
        assert_eq!((b, jahressteuer_cent(2026, b)), (12_000, 216_000));
        // 1.111,11 € Bruttokaltmiete → 13.333,32 € · 0,9 = 11.999,988 € → 11.999 €.
        let b = bemessungsgrundlage_euro(Mietart::Bruttokalt, 1_333_332);
        assert_eq!((b, jahressteuer_cent(2026, b)), (11_999, 215_982));
        // 1.250 € Bruttowarmmiete → 15.000 € · 0,8 = 12.000 €.
        assert_eq!(
            bemessungsgrundlage_euro(Mietart::Bruttowarm, 1_500_000),
            12_000
        );
        // Ledig, 32.000 €: höchstens (32.000 − 29.000) / 3 = 1.000 €.
        assert_eq!(
            festgesetzt_cent(true, 216_000, 3_200_000, grenze_cent(false)),
            100_000
        );
        // Schwelle der vollen Steuer: 29.000 € + 3 · 2.160 € = 35.480 €.
        assert_eq!(
            festgesetzt_cent(true, 216_000, 3_548_000, grenze_cent(false)),
            216_000
        );
        assert_eq!(
            festgesetzt_cent(true, 216_000, 3_547_999, grenze_cent(false)),
            215_999
        );
        // 2021 (9 %): 29.000 € + 3 · 1.080 € = 32.240 €.
        assert_eq!(
            festgesetzt_cent(true, 108_000, 3_224_000, grenze_cent(false)),
            108_000
        );
        // Ehegatten, 40.000 €: (40.000 − 37.000) / 3 = 1.000 €.
        assert_eq!(
            festgesetzt_cent(true, 216_000, 4_000_000, grenze_cent(true)),
            100_000
        );
        // Ohne fristgerechten Antrag keine Milderung.
        assert_eq!(
            festgesetzt_cent(false, 216_000, 2_000_000, grenze_cent(false)),
            216_000
        );
        // Keine Klippe an der Grenze.
        for d in 0..3 {
            assert_eq!(festgesetzt_cent(true, 216_000, 2_900_000 + d, 2_900_000), 0);
        }
        assert_eq!(festgesetzt_cent(true, 216_000, 2_900_003, 2_900_000), 1);
        // § 6: Eintritt 15.03. → April bis Dezember.
        assert_eq!(monate(2026, Some((3, 15)), None), 9);
        assert_eq!(monate(2026, None, None), 12);
        assert_eq!(monate(2026, Some((1, 1)), Some(6)), 6);
        assert_eq!(monate(2026, Some((12, 2)), None), 0);
        // VG München M 10 K 21.1982: Eintritt 1. Juli → Steuer ab 1. August, fünf Monate.
        assert_eq!(
            (beginn(2021, Some((7, 1))), monate(2021, Some((7, 1)), None)),
            (8, 5)
        );
        // § 11: 2006 Februar bis Dezember, 11/12 von 9 % · 12.000 € = 990 €.
        assert_eq!(monate(2006, None, None), 11);
        assert_eq!(monate(2006, Some((2, 1)), None), 11);
        assert_eq!(
            teilsteuer_viertelcent(2006, 12_000, monate(2006, None, None)),
            4 * 99_000
        );
        assert_eq!(
            12 * teilsteuer_viertelcent(2022, 12_000, 11),
            11 * 4 * 216_000
        );
        // Teiljahr: Einzug 1. Juli 2026, 33.000 €, Antrag → 900 €.
        assert_eq!(
            steuer_viertelcent(
                2026,
                Mietart::Nettokalt,
                100_000,
                false,
                3_300_000,
                true,
                Some((7, 1)),
                None
            ),
            4 * 90_000
        );
        assert_eq!(
            massgebliche_einkuenfte_cent(3_000_000, 50_000, Some((2_800_000, 0))),
            2_800_000
        );
        assert_eq!(
            massgebliche_einkuenfte_cent(3_000_000, 0, Some((3_100_000, 0))),
            3_000_000
        );
    }

    #[test]
    fn eigenschaften_auf_dem_gitter() {
        for z in gitter() {
            let (s, mo, t, f) = (z[8], z[9], z[10], z[11]);
            assert!(f <= t);
            assert!(mo <= 12);
            assert_eq!(12 * t, mo * 4 * s, "Teiljahr exakt: {z:?}");
        }
        // Monotonie und Steigung ≤ 1/3 in den Einkünften (Stichprobe über 0 … 40.000 €).
        let g = grenze_cent(false);
        let mut vorher = 0;
        for e in (2_800_000..2_950_000u64).step_by(7) {
            let f = festgesetzt_cent(true, 216_000, e, g);
            assert!(f >= vorher);
            assert!(festgesetzt_cent(true, 216_000, e + 3, g) <= f + 1);
            vorher = f;
        }
        // Ganzjährig (außer 2006) ist die Viertelcent-Rechnung das Vierfache der Cent-Rechnung.
        for j in [2021, 2022, 2026] {
            for e in [2_000_000, 3_000_000, 3_400_000, 4_000_000] {
                for a in [false, true] {
                    let s = jahressteuer_cent(j, 12_000);
                    assert_eq!(
                        steuer_viertelcent(j, Mietart::Nettokalt, 100_000, false, e, a, None, None),
                        4 * festgesetzt_cent(a, s, e, grenze_cent(false))
                    );
                }
            }
        }
    }

    #[test]
    #[ignore = "schreibt die Lean-Tabelle neu; nur bei Modelländerungen"]
    fn tabelle_schreiben() {
        let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../lean/LeanRecht/Muenchen/Zweitwohnungsteuer.lean");
        let text = std::fs::read_to_string(&p).unwrap();
        let a = text.find("-- BEGIN tabelleZwSt\n").unwrap() + "-- BEGIN tabelleZwSt\n".len();
        let b = text.find("-- END tabelleZwSt\n").unwrap();
        let neu = format!("{}{}{}", &text[..a], lean_tabelle(), &text[b..]);
        std::fs::write(&p, neu).unwrap();
    }
}
