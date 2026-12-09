//! Bit-für-Bit-Gleichheit zwischen Rust und Lean.
//!
//! Lean beweist im Kernel `gitter … = tabelleX` (Gitter2026.lean) und die Theoreme in
//! Transfer.lean; diese Tests zeigen, dass Rust dieselben Zahlen und Aussagen erzeugt.

use std::fs;
use std::path::PathBuf;

use leanrecht_transfer::gesetz::{ANNAHMEN, GESETZ, N};
use leanrecht_transfer::kurve::{PUNKTE, SCHRITT, gitterzeile};
use leanrecht_transfer::lean::{GITTER_DATEI, erwartete_aussagen, gitter_datei};
use leanrecht_transfer::modell::{haushalte, rechne};

fn lean_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../lean")
}

fn transfer_lean() -> String {
    fs::read_to_string(lean_dir().join("LeanRecht/Transfer.lean")).expect("Transfer.lean lesbar")
}

fn gitter_lean() -> String {
    fs::read_to_string(lean_dir().join(GITTER_DATEI)).expect("Gitter2026.lean lesbar")
}

/// Liest `def tabelleX : List (List Nat) := [ … ]` aus der Lean-Datei.
fn tabelle(text: &str, id: &str) -> Vec<Vec<N>> {
    let kopf = format!("def tabelle{id} : List (List Nat) := [\n");
    let start = text
        .find(&kopf)
        .unwrap_or_else(|| panic!("tabelle{id} fehlt"))
        + kopf.len();
    let ende = start + text[start..].find("\n]\n").expect("Tabellenende");
    text[start..ende]
        .lines()
        .map(|z| {
            let z = z.trim().trim_end_matches(',');
            let z = z
                .strip_prefix('[')
                .and_then(|z| z.strip_suffix(']'))
                .expect("Zeile [..]");
            z.split(", ")
                .map(|v| v.parse::<N>().expect("Zahl"))
                .collect()
        })
        .collect()
}

fn vergleiche_haushalt(id: &str) {
    let text = gitter_lean();
    let lean = tabelle(&text, id);
    let h = haushalte().into_iter().find(|h| h.id == id).unwrap();
    assert_eq!(lean.len(), PUNKTE, "601 Gitterpunkte 0 … 6 000 €");
    for (i, zeile) in lean.iter().enumerate() {
        let rust = gitterzeile(&rechne(&GESETZ, &ANNAHMEN, &h, i as N * SCHRITT));
        assert_eq!(
            zeile.as_slice(),
            rust.as_slice(),
            "Haushalt {id}, Brutto {} €",
            i * 10
        );
    }
    assert!(
        text.contains(&format!("theorem gitter_{id} : gitter rechtsstand2026 annahmen2026 haushalt{id} = tabelle{id} := by\n  decide +kernel\n")),
        "Kernel-Theorem gitter_{id} fehlt"
    );
}

#[test]
fn gitter_bitgleich_mit_lean_haushalt_a() {
    vergleiche_haushalt("A");
}

#[test]
fn gitter_bitgleich_mit_lean_haushalt_b() {
    vergleiche_haushalt("B");
}

#[test]
fn gitter_bitgleich_mit_lean_haushalt_c() {
    vergleiche_haushalt("C");
}

#[test]
fn gitter_datei_ist_aktuell() {
    assert!(
        gitter_lean() == gitter_datei(),
        "Gitter2026.lean veraltet: transfer-export --lean-gitter lean/{GITTER_DATEI} ausführen"
    );
}

#[test]
fn lean_theoreme_stimmen() {
    let text = transfer_lean();
    let fehlend: Vec<String> = erwartete_aussagen()
        .into_iter()
        .filter(|a| !text.contains(a.as_str()))
        .collect();
    assert!(
        fehlend.is_empty(),
        "Transfer.lean weicht von Rust ab (transfer-export --lean-aussagen):\n{}",
        fehlend.join("\n\n")
    );
}

#[test]
fn jedes_lean_theorem_hat_axiomschutz() {
    let text = transfer_lean();
    let mut anzahl = 0;
    for zeile in text.lines() {
        if let Some(rest) = zeile.strip_prefix("theorem ") {
            let name = rest.split_whitespace().next().unwrap();
            let schutz = format!("#guard_msgs in\n#print axioms {name}\n");
            assert!(text.contains(&schutz), "Axiomprüfung für {name} fehlt");
            anzahl += 1;
        }
    }
    assert_eq!(anzahl, 152, "Theoremzahl in Transfer.lean");
    for verboten in ["sorryAx", "ofReduceBool", "Classical.em"] {
        assert!(
            !text.contains(&format!("depends on axioms: [{verboten}")),
            "{verboten}"
        );
    }
    let erlaubt = ["propext", "Classical.choice", "Quot.sound"];
    for zeile in text.lines().filter(|z| z.contains("depends on axioms: [")) {
        let liste = zeile
            .split("depends on axioms: [")
            .nth(1)
            .unwrap()
            .split(']')
            .next()
            .unwrap();
        for ax in liste.split(", ") {
            assert!(
                erlaubt.contains(&ax),
                "Nicht-Standardaxiom {ax} in: {zeile}"
            );
        }
    }
}

#[test]
fn keine_verbotenen_konstrukte() {
    for text in [transfer_lean(), gitter_lean()] {
        for wort in text.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
            assert!(
                !matches!(wort, "sorry" | "admit" | "native_decide"),
                "verboten: {wort}"
            );
        }
        for zeile in text.lines() {
            let z = zeile.trim_start();
            assert!(
                !z.starts_with("axiom ") && !z.starts_with("opaque "),
                "{zeile}"
            );
        }
    }
}
