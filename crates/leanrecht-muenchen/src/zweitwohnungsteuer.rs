//! Zweitwohnungsteuer München (ZwStS, Stadtrecht Nr. 997) mit Art. 3 Abs. 3 BayKAG —
//! Rust-Spiegel von `lean/LeanRecht/Muenchen/Zweitwohnungsteuer.lean`.
//!
//! Exakte Ganzzahlarithmetik in Cent (Einkünfte, Mieten, Steuer), vollen Euro
//! (Bemessungsgrundlage) und halben Cent (Teiljahresbetrag). Jede Rechenregel trägt das wörtliche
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
    pub fn code(self) -> u64 {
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

/// § 5: 18 v. H. der Bemessungsgrundlage; 18 % von B Euro sind genau 18·B Cent.
pub fn jahressteuer_cent(bemessung_euro: u64) -> u64 {
    18 * bemessung_euro
}

/// § 6 Abs. 2 und 3: Monate der Steuerpflicht im Kalenderjahr. `eintritt` = (Monat, Tag) des
/// Eintritts der Zweitwohnungseigenschaft im Jahr (`None` = schon vor dem Jahr),
/// `wegfall_monat` = Monat des Wegfalls (`None` = besteht fort).
pub fn monate(eintritt: Option<(u64, u64)>, wegfall_monat: Option<u64>) -> u64 {
    let beginn = match eintritt {
        None | Some((1, 1)) => 1,
        Some((m, _)) => m + 1,
    };
    let ende = wegfall_monat.unwrap_or(12);
    if beginn <= ende { ende + 1 - beginn } else { 0 }
}

/// Teiljahresbetrag (§ 6 Abs. 1 i. V. m. der 11/12-Regel des § 11) in **halben Cent**, exakt:
/// 18·B·m/12 Cent = 3·B·m halbe Cent.
pub fn teilsteuer_halbcent(bemessung_euro: u64, monate: u64) -> u64 {
    3 * bemessung_euro * monate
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

/// Festgesetzte Steuer nach Art. 3 Abs. 3 Satz 2–7 BayKAG (Antrag nach Satz 7).
pub fn festgesetzt_cent(antrag: bool, steuer: u64, einkuenfte: u64, grenze: u64) -> u64 {
    if !antrag {
        steuer
    } else if einkuenfte <= grenze {
        0
    } else {
        steuer.min(kappung_cent(einkuenfte, grenze))
    }
}

/// Gitter für den Bit-für-Bit-Vergleich mit Lean (`gitter` in Zweitwohnungsteuer.lean).
pub const MONATSMIETEN_CENT: [u64; 6] = [50_000, 83_333, 100_000, 111_111, 125_000, 250_000];
pub const EINKUENFTE_EURO: [u64; 9] = [
    20_000, 29_000, 29_001, 30_000, 32_000, 35_480, 37_000, 40_000, 100_000,
];

/// Eine Gitterzeile: `[art, monatsmiete_cent, gemeinsam, einkuenfte_cent, antrag,
/// bemessung_euro, jahressteuer_cent, festgesetzt_cent]`.
pub fn gitterzeile(
    art: Mietart,
    monatsmiete_cent: u64,
    gemeinsam: bool,
    einkuenfte_cent: u64,
    antrag: bool,
) -> Vec<u64> {
    let b = bemessungsgrundlage_euro(art, 12 * monatsmiete_cent);
    let s = jahressteuer_cent(b);
    let f = festgesetzt_cent(antrag, s, einkuenfte_cent, grenze_cent(gemeinsam));
    vec![
        art.code(),
        monatsmiete_cent,
        gemeinsam as u64,
        einkuenfte_cent,
        antrag as u64,
        b,
        s,
        f,
    ]
}

pub fn gitter() -> Vec<Vec<u64>> {
    let mut out = Vec::new();
    for art in Mietart::ALLE {
        for m in MONATSMIETEN_CENT {
            for g in [false, true] {
                for e in EINKUENFTE_EURO {
                    for a in [false, true] {
                        out.push(gitterzeile(art, m, g, e * 100, a));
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
    fn beispiele_wie_in_lean() {
        // 1.000 € Nettokaltmiete im Monat → B = 12.000 €, Steuer 2.160 €.
        let b = bemessungsgrundlage_euro(Mietart::Nettokalt, 1_200_000);
        assert_eq!((b, jahressteuer_cent(b)), (12_000, 216_000));
        // 1.111,11 € Bruttokaltmiete → 13.333,32 € · 0,9 = 11.999,988 € → 11.999 €.
        let b = bemessungsgrundlage_euro(Mietart::Bruttokalt, 1_333_332);
        assert_eq!((b, jahressteuer_cent(b)), (11_999, 215_982));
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
        // Ehegatten, 40.000 €: (40.000 − 37.000) / 3 = 1.000 €.
        assert_eq!(
            festgesetzt_cent(true, 216_000, 4_000_000, grenze_cent(true)),
            100_000
        );
        // Ohne Antrag keine Milderung.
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
        assert_eq!(monate(Some((3, 15)), None), 9);
        assert_eq!(monate(None, None), 12);
        assert_eq!(monate(Some((1, 1)), Some(6)), 6);
        assert_eq!(monate(Some((12, 2)), None), 0);
        // § 11: 11/12 exakt in halben Cent.
        assert_eq!(12 * teilsteuer_halbcent(12_000, 11), 11 * 2 * 216_000);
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
            let (s, f) = (z[6], z[7]);
            assert!(f <= s);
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
