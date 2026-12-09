//! Statische Prüfung der Lean-Quellen unter `lean/LeanRecht/Fristen*`.
//!
//! * Satzliste je Modul,
//! * Scan auf verbotene Konstrukte (wie `lean/scripts/audit.sh`, ergänzt um Kernel-Umgehungen),
//! * die `#guard`-Prüfsummen aus `Differential.lean`,
//! * der Inhalt von `Faelle.lean` (für den Aktualitätsvergleich mit der Falltabelle).
//!
//! Die eigentliche Achsenprüfung macht Lean selbst (`#pruefe_fristen_achsen` in `Fristen.lean`).

use std::path::Path;

/// Module in Importreihenfolge (relativ zu `lean/LeanRecht`).
pub const MODULE: [&str; 6] = [
    "Fristen/Kalender",
    "Fristen/Feiertage",
    "Fristen/Bgb187",
    "Fristen/Differential",
    "Fristen/Faelle",
    "Fristen",
];

/// Wörter, die in keinem Fristen-Modul vorkommen dürfen (auch nicht in Kommentaren).
pub const VERBOTENE_WOERTER: [&str; 6] = [
    "sorry",
    "admit",
    "native_decide",
    "ofReduceBool",
    "implemented_by",
    "unsafe",
];

/// Ein Lean-Modul mit seinen Sätzen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Modul {
    pub modul: String,
    pub datei: String,
    pub saetze: Vec<String>,
}

/// Ergebnis der statischen Prüfung.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bericht {
    pub toolchain: String,
    pub module: Vec<Modul>,
    pub verstoesse: Vec<String>,
    /// `#guard <name> = <wert>` aus `Differential.lean`.
    pub pruefsummen: Vec<(String, u64)>,
    /// Kernel-Sätze `theorem <name>_kernel : <name> = <wert>` aus `Differential.lean`.
    pub kernel_pruefsummen: Vec<(String, u64)>,
    pub faelle_lean: Option<String>,
}

impl Bericht {
    pub fn anzahl_saetze(&self) -> usize {
        self.module.iter().map(|m| m.saetze.len()).sum()
    }
}

fn ist_wortzeichen(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '\''
}

/// Kommt `wort` als ganzes Wort in `zeile` vor?
pub fn enthaelt_wort(zeile: &str, wort: &str) -> bool {
    zeile.match_indices(wort).any(|(i, _)| {
        let davor = zeile[..i].chars().next_back();
        let danach = zeile[i + wort.len()..].chars().next();
        !davor.is_some_and(ist_wortzeichen) && !danach.is_some_and(ist_wortzeichen)
    })
}

/// Satznamen einer Lean-Datei (`theorem`, auch mit `private`/`protected`).
pub fn saetze(quelle: &str) -> Vec<String> {
    quelle
        .lines()
        .filter_map(|z| {
            let z = z
                .strip_prefix("private ")
                .or_else(|| z.strip_prefix("protected "))
                .unwrap_or(z);
            z.strip_prefix("theorem ")
                .and_then(|r| r.split_whitespace().next())
                .map(str::to_string)
        })
        .collect()
}

/// Verstöße einer Lean-Datei.
pub fn verstoesse(datei: &str, quelle: &str) -> Vec<String> {
    let mut aus = Vec::new();
    for (nr, zeile) in quelle.lines().enumerate() {
        for w in VERBOTENE_WOERTER {
            if enthaelt_wort(zeile, w) {
                aus.push(format!("{datei}:{}: `{w}`", nr + 1));
            }
        }
        let t = zeile.trim_start();
        for kw in ["axiom", "opaque"] {
            if t.strip_prefix(kw)
                .is_some_and(|r| r.is_empty() || r.starts_with(char::is_whitespace))
            {
                aus.push(format!("{datei}:{}: `{kw}`-Deklaration", nr + 1));
            }
        }
    }
    aus
}

/// `#guard name = zahl`-Zeilen.
pub fn guard_konstanten(quelle: &str) -> Vec<(String, u64)> {
    quelle
        .lines()
        .filter_map(|z| {
            let r = z.trim().strip_prefix("#guard ")?;
            let (name, wert) = r.split_once(" = ")?;
            Some((name.trim().to_string(), wert.trim().parse().ok()?))
        })
        .collect()
}

/// Kernel-Sätze der Form `theorem <name>_kernel : <name> = <zahl> := by`.
pub fn kernel_konstanten(quelle: &str) -> Vec<(String, u64)> {
    quelle
        .lines()
        .filter_map(|z| {
            let r = z.strip_prefix("theorem ")?;
            let (satz, rest) = r.split_once(" : ")?;
            let (name, wert) = rest.strip_suffix(" := by")?.split_once(" = ")?;
            (satz == format!("{name}_kernel")).then_some(())?;
            Some((name.to_string(), wert.parse().ok()?))
        })
        .collect()
}

/// Prüft das Lean-Projektverzeichnis (`lean/`).
pub fn pruefe(lean_dir: &Path) -> std::io::Result<Bericht> {
    let toolchain = std::fs::read_to_string(lean_dir.join("lean-toolchain"))
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let mut bericht = Bericht {
        toolchain,
        module: Vec::new(),
        verstoesse: Vec::new(),
        pruefsummen: Vec::new(),
        kernel_pruefsummen: Vec::new(),
        faelle_lean: None,
    };
    for m in MODULE {
        let datei = format!("LeanRecht/{m}.lean");
        let quelle = std::fs::read_to_string(lean_dir.join(&datei))?;
        bericht.verstoesse.extend(verstoesse(&datei, &quelle));
        if m == "Fristen/Differential" {
            bericht.pruefsummen = guard_konstanten(&quelle);
            bericht.kernel_pruefsummen = kernel_konstanten(&quelle);
        }
        if m == "Fristen/Faelle" {
            bericht.faelle_lean = Some(quelle.clone());
        }
        bericht.module.push(Modul {
            modul: format!("LeanRecht.{}", m.replace('/', ".")),
            datei,
            saetze: saetze(&quelle),
        });
    }
    Ok(bericht)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_findet_verstoesse() {
        let q = "theorem a : True := by\n  sorry\n  axiom x : Nat\nopaque y : Nat\n-- native_decide\ntheorem b_sorry' : True := trivial\n";
        let v = verstoesse("X.lean", q);
        assert_eq!(
            v,
            vec![
                "X.lean:2: `sorry`".to_string(),
                "X.lean:3: `axiom`-Deklaration".to_string(),
                "X.lean:4: `opaque`-Deklaration".to_string(),
                "X.lean:5: `native_decide`".to_string(),
            ]
        );
        assert!(verstoesse("Y.lean", "def axiomatisch := 1\n-- opaquer Text\n").is_empty());
    }

    #[test]
    fn saetze_und_guards() {
        let q = "theorem eins : True := trivial\nprivate theorem zwei : True := trivial\n  theorem nicht\n#guard summe = 42\n#guard x = y\n";
        assert_eq!(saetze(q), vec!["eins".to_string(), "zwei".to_string()]);
        assert_eq!(guard_konstanten(q), vec![("summe".to_string(), 42)]);
        let k = "theorem summe_kernel : summe = 42 := by\ntheorem andere : summe = 43 := by\n";
        assert_eq!(kernel_konstanten(k), vec![("summe".to_string(), 42)]);
    }
}
