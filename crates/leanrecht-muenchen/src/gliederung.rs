//! Gliederung einer Einheit aus Markdown-Zeilen: Absätze `(1)`, Nummern `1.`, Buchstaben `a)`.
//!
//! Gemeinsam für das Münchner Stadtrecht (eine Datei je Satzung) und das bayerische Landesrecht
//! (eine Datei je Artikel). Erzeugt die Kernstrukturen aus `leanrecht_core::model`, damit die
//! vierwertige Entscheidung `pruefe_pfad` (Spiegel von `pruefePfad` in `Kernel.lean`)
//! unverändert gilt. Byte-Spans zeigen in die Rohdatei.

use crate::text::Zeile;
use leanrecht_core::gii::clean_ws;
use leanrecht_core::model::{Absatz, Buchstabe, EinheitStatus, Nummer};
use regex::Regex;
use std::sync::LazyLock;

/// Absatz `(2) …`; ein vorangestelltes Listenartefakt aus Word („7. (2) …“) wird toleriert.
static ABSATZ: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?:\d{1,2}\.\s+)?\((\d{1,3}[a-z]?)\)\s*(.*)$").unwrap());
static NUMMER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(\d{1,3}[a-z]?)\.(?:\s+(\S.*))?$").unwrap());
static BUCHSTABE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*([a-z]{1,2})\)\s+(\S.*)$").unwrap());
static DATUM_AM_ANFANG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\s*\d{1,2}\.\s+(?:Januar|Februar|März|April|Mai|Juni|Juli|August|September|Oktober|November|Dezember)\b",
    )
    .unwrap()
});
static MARKER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^\(?\s*(?:aufgehoben|weggefallen|entfallen|gestrichen)\s*\)?\s*[.;,]?$")
        .unwrap()
});
static MARKER_IM_TITEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\(\s*(?:aufgehoben|weggefallen|entfallen|gestrichen)\s*\)").unwrap()
});

/// `(aufgehoben)`, `(weggefallen)`, `(entfallen)` oder ein Gedankenstrich als ganzer Text.
pub fn ist_wegfall_marker(s: &str) -> bool {
    let t = s.trim();
    MARKER.is_match(t) || matches!(t, "-" | "–" | "—")
}

/// Wegfallvermerk in einer Überschrift („§ 5 (aufgehoben)“, „Art. 46 (aufgehoben)“).
pub fn titel_mit_wegfall(titel: &str) -> bool {
    MARKER_IM_TITEL.is_match(titel) || ist_wegfall_marker(titel)
}

fn status_aus(text: &str) -> EinheitStatus {
    if ist_wegfall_marker(text) {
        EinheitStatus::Weggefallen
    } else {
        EinheitStatus::Aktiv
    }
}

/// Ob eine Zeile zu einer Word-HTML-Tabelle gehört (Zellen werden durch `|` getrennt).
pub fn ist_tabellenzeile(z: &str) -> bool {
    let t = z.trim();
    t == "|" || t.starts_with("| ") || t.contains("  |  ")
}

/// Ergebnis der Gliederung einer Einheit.
#[derive(Debug, Clone, Default)]
pub struct Gliederung {
    pub absaetze: Vec<Absatz>,
    /// Struktur verlässlich erkannt (keine Tabelle, keine Doppellabels, keine Waisen).
    pub bekannt: bool,
    pub tabelle: bool,
    /// Eigene Titelzeile unter einer nackten Überschrift („§ 1“ / „Geltungsbereich“).
    pub titel_zeile: Option<String>,
    /// Inhalt besteht nur aus einem Wegfallvermerk.
    pub nur_wegfall: bool,
    /// Normalisierter Gesamttext.
    pub text: String,
    /// Je Inhaltszeile (Roh-Offset des Zeilenanfangs) ihr Ort: Absatz, Nummer, Buchstabe.
    pub zeilenorte: Vec<ZeilenOrt>,
}

/// Ort einer Inhaltszeile innerhalb der Einheit (`None` = ungezählt bzw. nicht vorhanden).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ZeilenOrt {
    pub zeile_start: usize,
    pub absatz: Option<String>,
    pub nummer: Option<String>,
    pub buchstabe: Option<String>,
}

#[derive(Default)]
struct AbsAcc {
    label: String,
    start: usize,
    ende: usize,
    erste: String,
    texte: Vec<String>,
    eigen: Vec<String>,
    nummern: Vec<NumAcc>,
    einleitungen: Vec<String>,
    liste: usize,
}

#[derive(Default)]
struct NumAcc {
    label: String,
    start: usize,
    ende: usize,
    erste: String,
    texte: Vec<String>,
    eigen: Vec<String>,
    buchstaben: Vec<BuAcc>,
    liste: usize,
}

#[derive(Default)]
struct BuAcc {
    label: String,
    start: usize,
    ende: usize,
    erste: String,
    texte: Vec<String>,
}

fn abschliessen(a: AbsAcc) -> Absatz {
    let nummern = a
        .nummern
        .into_iter()
        .map(|n| Nummer {
            label: n.label,
            status: status_aus(&n.erste),
            text: clean_ws(&n.texte.join(" ")),
            eigentext: clean_ws(&n.eigen.join(" ")),
            byte_span: (n.start, n.ende),
            buchstaben: n
                .buchstaben
                .into_iter()
                .map(|b| Buchstabe {
                    label: b.label,
                    status: status_aus(&b.erste),
                    text: clean_ws(&b.texte.join(" ")),
                    byte_span: (b.start, b.ende),
                })
                .collect(),
            rueckverweisungsklausel: None,
            liste: n.liste,
        })
        .collect();
    Absatz {
        label: a.label,
        status: status_aus(&a.erste),
        text: clean_ws(&a.texte.join(" ")),
        eigentext: clean_ws(&a.eigen.join(" ")),
        byte_span: (a.start, a.ende),
        nummern,
        rueckverweisungsklausel: None,
        listen_einleitungen: a.einleitungen,
    }
}

/// Gliedert die Inhaltszeilen einer Einheit (ohne Überschrift).
pub fn gliedern(zeilen: &[Zeile<'_>]) -> Gliederung {
    let inhalt: Vec<&Zeile<'_>> = zeilen.iter().filter(|z| !z.leer()).collect();
    let mut g = Gliederung {
        bekannt: true,
        ..Gliederung::default()
    };
    g.text = clean_ws(&inhalt.iter().map(|z| z.text).collect::<Vec<_>>().join(" "));
    if inhalt.is_empty() {
        g.bekannt = false;
        return g;
    }
    g.nur_wegfall = inhalt.len() == 1 && ist_wegfall_marker(inhalt[0].text);
    let mut start_idx = 0;
    // Titel auf eigener Zeile: kurz, ohne Satzzeichen am Ende, danach folgt „(1)“.
    if inhalt.len() >= 2 {
        let t = inhalt[0].text.trim();
        if !ABSATZ.is_match(t)
            && !NUMMER.is_match(t)
            && t.chars().count() <= 90
            && !t.ends_with(['.', ':', ';', ','])
            && ABSATZ.is_match(inhalt[1].text)
        {
            g.titel_zeile = Some(clean_ws(t));
            start_idx = 1;
        }
    }
    let mut absaetze: Vec<AbsAcc> = Vec::new();
    let mut in_tabelle = false;
    let mut nummern_gesehen_in_abs = false;
    for z in &inhalt[start_idx..] {
        let t = z.text;
        if ist_tabellenzeile(t) {
            g.tabelle = true;
            in_tabelle = true;
        }
        if let Some(m) = ABSATZ.captures(t) {
            in_tabelle = false;
            nummern_gesehen_in_abs = false;
            let rest = m.get(2).map(|x| x.as_str()).unwrap_or("");
            absaetze.push(AbsAcc {
                label: m[1].to_string(),
                start: z.start,
                ende: z.ende,
                erste: rest.to_string(),
                texte: vec![t.to_string()],
                eigen: vec![t.to_string()],
                ..AbsAcc::default()
            });
            g.zeilenorte.push(ZeilenOrt {
                zeile_start: z.start,
                absatz: Some(m[1].to_string()),
                ..ZeilenOrt::default()
            });
            continue;
        }
        if absaetze.is_empty() {
            absaetze.push(AbsAcc {
                label: String::new(),
                start: z.start,
                ende: z.ende,
                erste: t.to_string(),
                ..AbsAcc::default()
            });
            // Fällt unten in die Fortsetzung, damit der Text nur einmal zählt.
        }
        let a = absaetze.last_mut().unwrap();
        a.ende = z.ende;
        let abs_label = (!a.label.is_empty()).then(|| a.label.clone());
        if !in_tabelle
            && let Some(m) = NUMMER.captures(t)
            && !DATUM_AM_ANFANG.is_match(t)
        {
            let label = m[1].to_string();
            if !nummern_gesehen_in_abs {
                a.einleitungen
                    .push(a.eigen.last().cloned().unwrap_or_default());
            } else if label == "1" {
                a.liste += 1;
                a.einleitungen
                    .push(a.eigen.last().cloned().unwrap_or_default());
            }
            nummern_gesehen_in_abs = true;
            let rest = m.get(2).map(|x| x.as_str()).unwrap_or("");
            a.texte.push(t.to_string());
            a.nummern.push(NumAcc {
                label,
                start: z.start,
                ende: z.ende,
                erste: rest.to_string(),
                texte: vec![t.to_string()],
                eigen: vec![t.to_string()],
                liste: a.liste,
                ..NumAcc::default()
            });
            g.zeilenorte.push(ZeilenOrt {
                zeile_start: z.start,
                absatz: abs_label,
                nummer: Some(m[1].to_string()),
                buchstabe: None,
            });
            continue;
        }
        if !in_tabelle && let Some(m) = BUCHSTABE.captures(t) {
            a.texte.push(t.to_string());
            g.zeilenorte.push(ZeilenOrt {
                zeile_start: z.start,
                absatz: abs_label,
                nummer: a.nummern.last().map(|n| n.label.clone()),
                buchstabe: a.nummern.last().map(|_| m[1].to_string()),
            });
            match a.nummern.last_mut() {
                Some(n) => {
                    n.ende = z.ende;
                    n.texte.push(t.to_string());
                    n.buchstaben.push(BuAcc {
                        label: m[1].to_string(),
                        start: z.start,
                        ende: z.ende,
                        erste: m[2].to_string(),
                        texte: vec![t.to_string()],
                    });
                }
                // Buchstabe ohne Nummer: im Kernmodell nicht abbildbar.
                None => {
                    g.bekannt = false;
                    a.eigen.push(t.to_string());
                }
            }
            continue;
        }
        // Fortsetzung des tiefsten offenen Elements.
        a.texte.push(t.to_string());
        let mut ort = ZeilenOrt {
            zeile_start: z.start,
            absatz: abs_label,
            ..ZeilenOrt::default()
        };
        match a.nummern.last_mut() {
            Some(n) if nummern_gesehen_in_abs => {
                ort.nummer = Some(n.label.clone());
                ort.buchstabe = n.buchstaben.last().map(|b| b.label.clone());
                n.ende = z.ende;
                n.texte.push(t.to_string());
                match n.buchstaben.last_mut() {
                    Some(b) => {
                        b.ende = z.ende;
                        b.texte.push(t.to_string());
                    }
                    None => n.eigen.push(t.to_string()),
                }
            }
            _ => a.eigen.push(t.to_string()),
        }
        g.zeilenorte.push(ort);
    }
    // Erster Absatz ohne „(1)“, danach „(2)“: der ungezählte Einleitungsabsatz ist Absatz 1.
    if absaetze.len() >= 2 && absaetze[0].label.is_empty() && absaetze[1].label == "2" {
        absaetze[0].label = "1".into();
        for o in g.zeilenorte.iter_mut().filter(|o| o.absatz.is_none()) {
            o.absatz = Some("1".into());
        }
    }
    // Doppelte Absatzlabels deuten auf eingebettete Fremdtexte (Muster, Anlagen) hin.
    let mut labels: Vec<&str> = absaetze.iter().map(|a| a.label.as_str()).collect();
    labels.sort();
    let vorher = labels.len();
    labels.dedup();
    if labels.len() != vorher || g.tabelle {
        g.bekannt = false;
    }
    g.absaetze = absaetze.into_iter().map(abschliessen).collect();
    g
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::zeilen;

    #[test]
    fn absaetze_nummern_buchstaben_und_wegfall() {
        let roh = "(1) Erster Absatz.\n\n(2) Folgende Fälle:\n\n1. eins\n\na) alpha\n\nb) (aufgehoben)\n\n2. (weggefallen)\n\n(3) (aufgehoben)\n";
        let z = zeilen(roh);
        let g = gliedern(&z);
        assert!(g.bekannt);
        assert_eq!(g.absaetze.len(), 3);
        assert_eq!(g.absaetze[1].nummern.len(), 2);
        let n1 = &g.absaetze[1].nummern[0];
        assert_eq!(n1.buchstaben.len(), 2);
        assert_eq!(n1.buchstaben[1].status, EinheitStatus::Weggefallen);
        assert_eq!(g.absaetze[1].nummern[1].status, EinheitStatus::Weggefallen);
        assert_eq!(g.absaetze[2].status, EinheitStatus::Weggefallen);
        let (s, e) = g.absaetze[2].byte_span;
        assert_eq!(&roh[s..e], "(3) (aufgehoben)");
        let (s, e) = n1.byte_span;
        assert!(roh[s..e].starts_with("1. eins") && roh[s..e].ends_with("b) (aufgehoben)"));
    }

    #[test]
    fn ungezaehlter_absatz_mit_titelzeile_und_tabelle() {
        let z = zeilen("Geltungsbereich\n\n(1) Text.\n\n(2) Mehr.\n");
        let g = gliedern(&z);
        assert_eq!(g.titel_zeile.as_deref(), Some("Geltungsbereich"));
        assert_eq!(g.absaetze.len(), 2);
        let z = zeilen("Die Gebühr beträgt:\n\n|\n\n1.\n\n|\n\n10 Euro\n");
        let g = gliedern(&z);
        assert!(g.tabelle && !g.bekannt);
        assert!(g.absaetze[0].nummern.is_empty());
        let z = zeilen("1. Januar 2020 tritt sie in Kraft.\n");
        assert!(gliedern(&z).absaetze[0].nummern.is_empty());
    }

    #[test]
    fn marker() {
        for s in [
            "(aufgehoben)",
            "(weggefallen)",
            "Entfallen",
            "–",
            "(aufgehoben).",
        ] {
            assert!(ist_wegfall_marker(s), "{s}");
        }
        assert!(!ist_wegfall_marker("Die Regel ist aufgehoben worden."));
        assert!(titel_mit_wegfall("Art. 46 (aufgehoben)"));
    }
}
