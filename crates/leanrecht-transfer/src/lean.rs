//! Erzeugung der Lean-Gegenstücke: Gittertabellen (`LeanRecht/Transfer/Gitter2026.lean`) und
//! die wörtlichen Theorem-Aussagen, die in `LeanRecht/Transfer.lean` stehen müssen.

use crate::gesetz::{ANNAHMEN, GESETZ, N};
use crate::kurve::{Falle, abschalten, fallen, gitterzeile, kurve, pruefsumme};
use crate::modell::{Ergebnis, HaushaltsAnnahme, Regime, haushalte, rechne};

pub const GITTER_DATEI: &str = "LeanRecht/Transfer/Gitter2026.lean";

fn haushalt_lean(id: &str) -> String {
    format!("haushalt{id}")
}

fn liste(z: &[N]) -> String {
    let teile: Vec<String> = z.iter().map(|v| v.to_string()).collect();
    format!("[{}]", teile.join(", "))
}

/// Inhalt von `Gitter2026.lean`: je Haushalt alle 601 Gitterzeilen und das Kernel-Theorem,
/// dass die Lean-Funktion `gitter` genau diese Tabelle liefert.
pub fn gitter_datei() -> String {
    let mut s = String::new();
    s.push_str("import LeanRecht.Transfer\n\n");
    s.push_str("/-!\n# Gitter 2026 (erzeugt von `transfer-export --lean-gitter`, nicht von Hand ändern)\n\n");
    s.push_str("Je Haushalt 601 Gitterpunkte (Brutto 0 bis 6 000 € in 10-€-Schritten). Spalten (Cent/Monat):\n");
    s.push_str("Brutto, Steuern, Sozialabgaben, Grundsicherungsgeld, Sofortzuschlag, Wohngeld,\n");
    s.push_str("Kinderzuschlag, Kindergeld, Netto. Die Theoreme `gitter_A` bis `gitter_C` rechnen die Tabellen im\n");
    s.push_str("Kernel nach; der Rust-Test `gitter_bitgleich_mit_lean` vergleicht dieselben Zahlen mit Rust.\n-/\n\n");
    s.push_str("namespace LeanRecht.Transfer.Gitter2026\n\nopen LeanRecht.Transfer\n\n");
    s.push_str("-- Lange Listenliterale: nur die Elaborationstiefe wird erhöht, nicht der Vertrauensumfang.\n");
    s.push_str("set_option maxRecDepth 20000\n");
    for h in haushalte() {
        let k = kurve(&GESETZ, &ANNAHMEN, &h);
        s.push_str(&format!(
            "\n/-- Haushalt {}: {}. -/\ndef tabelle{} : List (List Nat) := [\n",
            h.id, h.name, h.id
        ));
        for (i, e) in k.iter().enumerate() {
            s.push_str("  ");
            s.push_str(&liste(&gitterzeile(e)));
            s.push_str(if i + 1 < k.len() { ",\n" } else { "\n" });
        }
        s.push_str("]\n");
        s.push_str(&format!(
            "\ntheorem gitter_{id} : gitter rechtsstand2026 annahmen2026 {hl} = tabelle{id} := by\n  decide +kernel\n\n\
             /-- info: 'LeanRecht.Transfer.Gitter2026.gitter_{id}' depends on axioms: [propext] -/\n\
             #guard_msgs in\n#print axioms gitter_{id}\n",
            id = h.id,
            hl = haushalt_lean(h.id)
        ));
    }
    s.push_str("\nend LeanRecht.Transfer.Gitter2026\n");
    s
}

pub fn alle_fallen() -> Vec<(HaushaltsAnnahme, Vec<Falle>)> {
    haushalte()
        .into_iter()
        .map(|h| {
            let f = fallen(&GESETZ, &ANNAHMEN, &h);
            (h, f)
        })
        .collect()
}

fn rechtsstand_lean(f: &Falle) -> String {
    let mut r = String::from("rechtsstand2026");
    for v in &f.schalter {
        r = format!("({} {})", v.lean(), r);
    }
    r
}

fn befund(h: &HaushaltsAnnahme, i: usize) -> String {
    let e: Ergebnis = rechne(&GESETZ, &ANNAHMEN, h, i as N * 1_000);
    let z = gitterzeile(&e);
    format!(
        "Befund rechtsstand2026 annahmen2026 {} {} {} {} {}",
        haushalt_lean(h.id),
        i,
        if e.regime == Regime::Grundsicherung {
            "true"
        } else {
            "false"
        },
        liste(&z[1..]),
        e.wohngeld_berechnet.gerundet
    )
}

/// Alle Theorem-Aussagen (erste Zeile, wörtlich), die `Transfer.lean` enthalten muss.
pub fn erwartete_aussagen() -> Vec<String> {
    let mut out = Vec::new();
    for h in haushalte() {
        let k = kurve(&GESETZ, &ANNAHMEN, &h);
        out.push(format!(
            "theorem gitter_pruefsumme_{} : pruefsumme (gitter rechtsstand2026 annahmen2026 {}) = {} := by",
            h.id,
            haushalt_lean(h.id),
            pruefsumme(&k)
        ));
        let fs = fallen(&GESETZ, &ANNAHMEN, &h);
        let eps: Vec<String> = fs
            .iter()
            .map(|f| format!("({}, {})", f.episode.von, f.ende()))
            .collect();
        out.push(format!(
            "theorem fallen_vollstaendig_{} : FallenVollstaendig rechtsstand2026 annahmen2026 {} [{}] := by",
            h.id,
            haushalt_lean(h.id),
            eps.join(", ")
        ));
        for f in &fs {
            assert!(
                f.episode.erholung.is_some(),
                "offene Episode {} ohne Erholung im Gitter",
                f.id()
            );
            let e = &f.episode;
            out.push(format!(
                "theorem falle_{} : IstFalle rechtsstand2026 annahmen2026 {} {} {} {} {} := by",
                f.id(),
                haushalt_lean(h.id),
                e.von,
                e.bis,
                f.ende(),
                e.verlust
            ));
            out.push(format!(
                "theorem falle_{}_gegenprobe : MonotonAuf {} annahmen2026 {} {} {} := by",
                f.id(),
                rechtsstand_lean(f),
                haushalt_lean(h.id),
                e.von,
                f.ende()
            ));
            // Ursache: Befund am Gipfel, am letzten Punkt vor dem Minimum und am Minimum.
            let mut punkte = vec![e.von];
            if e.bis - 1 > e.von {
                punkte.push(e.bis - 1);
            }
            punkte.push(e.bis);
            let mut teile: Vec<String> = punkte.iter().map(|i| befund(&h, *i)).collect();
            if k[e.von].regime == Regime::Vorrang && k[e.bis].regime == Regime::Vorrang {
                teile.push(format!(
                    "VorrangAuf rechtsstand2026 annahmen2026 {} {} {}",
                    haushalt_lean(h.id),
                    e.von,
                    f.ende()
                ));
            }
            out.push(format!(
                "theorem falle_{}_ursache :\n    {} := by",
                f.id(),
                teile.join(" ∧\n    ")
            ));
        }
    }
    out
}

/// Kontrollrechnung: abgeschaltete Vorschriften lassen die Episode verschwinden.
pub fn gegenproben_ok() -> bool {
    alle_fallen().iter().all(|(h, fs)| {
        fs.iter().all(|f| {
            let k = kurve(&abschalten(&GESETZ, &f.schalter), &ANNAHMEN, h);
            crate::kurve::monoton(&k, f.episode.von, f.ende())
        })
    })
}
