//! Bit-für-Bit-Gleichheit zwischen Rust und Lean für die Münchner Zweitwohnungsteuer.
//!
//! Lean beweist im Kernel `gitter = tabelleZwSt` (Zweitwohnungsteuer.lean); dieser Test zeigt,
//! dass Rust auf denselben 1 512 Gitterpunkten (Steuerjahr × Mietart × Miete × Familienstand ×
//! Einkünfte × Antrag × Eintritt) dieselben Zahlen erzeugt. Zusätzlich prüft er die
//! Lean-Spiegel der Rust-Entscheidungsfunktionen (Kernel.lean) gegen die Rust-Seite.

use std::fs;
use std::path::PathBuf;

use leanrecht_muenchen::erlasse::dm_zu_euro_cent;
use leanrecht_muenchen::zweitwohnungsteuer::{
    EINKUENFTE_EURO, EINTRITTE, JAHRE, MONATSMIETEN_CENT, Mietart, festgesetzt_cent, gitter,
    grenze_cent, kappung_cent, lean_tabelle,
};

fn lean_datei(name: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../lean/LeanRecht/Muenchen")
        .join(name);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("{} lesbar: {e}", p.display()))
}

/// Liest `def tabelleZwSt : List (List Nat) := [ … ]` aus der Lean-Datei.
fn tabelle(text: &str) -> Vec<Vec<u64>> {
    let kopf = "def tabelleZwSt : List (List Nat) := [\n";
    let start = text.find(kopf).expect("tabelleZwSt fehlt") + kopf.len();
    let ende = start + text[start..].find("\n]\n").expect("Tabellenende");
    text[start..ende]
        .lines()
        .map(|z| {
            let z = z.trim().trim_end_matches(',');
            z.strip_prefix('[')
                .and_then(|z| z.strip_suffix(']'))
                .expect("Zeile [..]")
                .split(", ")
                .map(|v| v.parse::<u64>().expect("Zahl"))
                .collect()
        })
        .collect()
}

#[test]
fn lean_tabelle_ist_rust_gitter() {
    let text = lean_datei("Zweitwohnungsteuer.lean");
    let lean = tabelle(&text);
    let rust = gitter();
    assert_eq!(
        lean.len(),
        JAHRE.len()
            * Mietart::ALLE.len()
            * MONATSMIETEN_CENT.len()
            * 2
            * EINKUENFTE_EURO.len()
            * 2
            * EINTRITTE.len()
    );
    assert_eq!(lean.len(), 1512);
    assert!(lean.iter().all(|z| z.len() == 12));
    for (i, (l, r)) in lean.iter().zip(&rust).enumerate() {
        assert_eq!(l, r, "Gitterzeile {i}");
    }
    // Die Datei enthält genau die Tabelle, die Rust heute erzeugen würde.
    assert!(text.contains(&lean_tabelle()));
}

#[test]
fn lean_beweist_die_bitgleichheit_im_kernel() {
    let text = lean_datei("Zweitwohnungsteuer.lean");
    assert!(text.contains("theorem gitter_bitgleich : gitter = tabelleZwSt := by decide +kernel"));
    // § 11: 990 € (9 % · 12.000 € · 11/12), nicht 1.980 €.
    assert!(text.contains("teilsteuerViertelcent 2006 12000 (monate 2006 none none) = 4 * 99000"));
    assert!(
        text.contains("def steuersatzProzent (jahr : Nat) : Nat := if jahr < 2022 then 9 else 18")
    );
    assert!(text.contains("M 10 K 21.1982"));
    assert!(text.contains("**`antrag = true` bedeutet einen fristgerechten Antrag**"));
    for satz in [
        "bemessung_abgerundet",
        "bemessung_maximal",
        "abzug_reihenfolge",
        "jahressteuer_exakt",
        "teilsteuer_exakt",
        "paragraph11_elf_zwoelftel",
        "monate_hoechstens_zwoelf",
        "keine_steuer_bis_grenze",
        "festgesetzt_hoechstens_steuer",
        "festgesetzt_hoechstens_drittel",
        "festgesetzt_monoton",
        "gleitender_einstieg",
        "stetig_an_grenze",
        "volle_steuer_ab",
        "unter_schwelle_gemindert",
        "ohne_antrag_volle_steuer",
        "steuersatz_werte",
        "steuersatz_vor_2022",
        "steuersatz_ab_2022",
        "satzwechsel_verdoppelt",
        "beispiel_satzwechsel_2021_2022",
        "vg_muenchen_folgemonat",
        "monate_2006",
        "paragraph11_beispiel",
        "festgesetztViertel_ganzjahr",
        "steuerViertel_ganzjahr",
        "beispiel_schwelle_2021_32240",
        "beispiel_teiljahr_juli",
    ] {
        assert!(
            text.contains(&format!("theorem {satz} ")),
            "Satz {satz} fehlt in Zweitwohnungsteuer.lean"
        );
    }
}

/// Rust erfüllt dieselben Eigenschaften, die Lean für alle Eingaben beweist, auf einem dichten
/// Gitter um die Grenze (Lean: `gleitender_einstieg`, `volle_steuer_ab`, `festgesetzt_monoton`).
#[test]
fn rust_erfuellt_die_lean_saetze_um_die_grenze() {
    for gemeinsam in [false, true] {
        let g = grenze_cent(gemeinsam);
        for s in [0u64, 1, 2, 99, 100_000, 216_000] {
            let mut vorher = 0;
            for e in g.saturating_sub(10)..g + 3 * s + 10 {
                let f = festgesetzt_cent(true, s, e, g);
                assert!(f <= s);
                assert!(3 * f <= e.saturating_sub(g));
                assert!(f >= vorher, "monoton bei e = {e}");
                assert!(3 * f <= 3 * vorher + 1 + 2, "gleitend bei e = {e}");
                if s > 0 && e >= g + 3 * s {
                    assert_eq!(f, s);
                }
                if s > 0 && e < g + 3 * s {
                    assert!(f < s);
                }
                assert_eq!(kappung_cent(e, g), e.saturating_sub(g) / 3);
                vorher = f;
            }
        }
    }
}

#[test]
fn dm_umrechnung_wie_in_lean() {
    let kern = lean_datei("Kernel.lean");
    assert!(kern.contains("theorem dm_100000 : dmZuEuroCent 10000000 = 5112919"));
    assert_eq!(dm_zu_euro_cent(10_000_000), 5_112_919);
    assert_eq!(dm_zu_euro_cent(100_000), 51_129);
    assert_eq!(dm_zu_euro_cent(500), 256);
    for c in [0u64, 1, 2, 3, 97, 195_583, 1_000_000, 10_000_000] {
        let e = dm_zu_euro_cent(c);
        assert!(391_166 * e <= 200_000 * c + 195_583);
        assert!(200_000 * c + 195_583 < 391_166 * (e + 1));
    }
}
