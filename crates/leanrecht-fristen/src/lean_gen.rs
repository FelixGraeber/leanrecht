//! Erzeugt `lean/LeanRecht/Fristen/Faelle.lean` aus [`crate::faelle::FAELLE`].
//!
//! Jeder Fall wird zu einem Satz, den der Lean-Kern per `decide +kernel` beweist. Der Test
//! `faelle_lean_ist_aktuell` stellt sicher, dass die eingecheckte Datei dieser Tabelle entspricht.

use crate::faelle::{FAELLE, Fall, Pruefung};
use crate::feiertage::Ort;
use crate::kalender::Datum;

/// Relativer Pfad der erzeugten Datei unterhalb des Lean-Projekts.
pub const FAELLE_PFAD: &str = "LeanRecht/Fristen/Faelle.lean";

fn datum(d: Datum) -> String {
    format!("⟨{}, {}, {}⟩", d.jahr, d.monat, d.tag)
}

fn ort(o: Ort) -> String {
    format!("({})", o.lean())
}

fn kommentar(f: &Fall) -> String {
    let text = format!("{} · {}: {} ({})", f.id, f.gruppe, f.titel, f.normen);
    assert!(
        !text.contains("-/") && !text.contains("/-"),
        "Kommentar darf keine Lean-Kommentarbegrenzer enthalten: {text}"
    );
    text
}

/// Lean-Satzname eines Falls.
pub fn satzname(f: &Fall) -> String {
    format!("fall_{}", f.id)
}

/// Inhalt von `Faelle.lean`.
pub fn faelle_lean() -> String {
    let mut s = String::new();
    s.push_str("import LeanRecht.Fristen.Bgb187\n\n");
    s.push_str("/-!\n# LeanRecht.Fristen.Faelle\n\n");
    s.push_str("Automatisch erzeugt aus `crates/leanrecht-fristen/src/faelle.rs`\n");
    s.push_str("(`fristen-verify --emit-lean`). Nicht von Hand bearbeiten.\n\n");
    s.push_str(&format!(
        "{} Grenzfälle mit von Hand hergeleiteten Sollwerten. Jeder Satz wird vom Lean-Kern per\n",
        FAELLE.len()
    ));
    s.push_str("`decide +kernel` bewiesen; der Rust-Spiegel prüft dieselben Sollwerte in\n");
    s.push_str(
        "`tests/differential.rs`. Damit stimmen Lean, Rust und Normanwendung fallweise überein.\n",
    );
    s.push_str("-/\n\n");
    s.push_str("namespace LeanRecht.Fristen.Faelle\n\nopen LeanRecht.Fristen\n\n");
    s.push_str(
        "/-- Einspruchsfrist § 355 Abs. 1 AO: ein Monat ab Bekanntgabe (Ereignisfrist). -/\n",
    );
    s.push_str("def einspruchAO (o : Ort) (bekanntgabe : Datum) : Anfrage :=\n");
    s.push_str("  ⟨.AO, .ereignisfrist, bekanntgabe, .monate 1, o, true, false, false⟩\n");
    for f in FAELLE {
        s.push('\n');
        s.push_str(&format!("/-- {} -/\n", kommentar(f)));
        match f.pruefung {
            Pruefung::Frist { anfrage, roh, ende } => {
                let def = format!("fall{}", f.id);
                s.push_str(&format!("def {def} : Anfrage :=\n  {}\n\n", anfrage.lean()));
                s.push_str(&format!(
                    "theorem {} :\n    vonTagen {def}.roh = {} ∧ fristendeDatum {def} = {} := by\n  decide +kernel\n",
                    satzname(f),
                    datum(roh),
                    datum(ende)
                ));
            }
            Pruefung::Bekanntgabe {
                ort: o,
                aufgabe,
                bekanntgabe,
                einspruch_ende,
            } => {
                let o = ort(o);
                s.push_str(&format!(
                    "theorem {} :\n    bekanntgabeAO {o} {} = {} ∧\n      fristendeDatum (einspruchAO {o} (bekanntgabeAO {o} {})) = {} := by\n  decide +kernel\n",
                    satzname(f),
                    datum(aufgabe),
                    datum(bekanntgabe),
                    datum(aufgabe),
                    datum(einspruch_ende)
                ));
            }
        }
    }
    s.push_str("\nend LeanRecht.Fristen.Faelle\n");
    s
}
