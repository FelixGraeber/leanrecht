//! Zeilen mit Byte-Offsets im Rohtext und Normalisierung mit Offset-Abbildung.
//!
//! Alle Byte-Spans im Bericht und in den Zertifikaten zeigen in die **unveränderte** Datei, über
//! deren Bytes auch der SHA-256 gebildet wird. Die Normalisierung (geschütztes Leerzeichen →
//! Leerzeichen) ändert Längen, deshalb trägt jede normalisierte Zeile eine Abbildung zurück.

/// Eine Zeile der Rohdatei ohne Zeilenende; `start..ende` sind Byte-Offsets in der Datei.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Zeile<'a> {
    pub text: &'a str,
    pub start: usize,
    pub ende: usize,
}

impl Zeile<'_> {
    pub fn leer(&self) -> bool {
        self.text.trim().is_empty()
    }
}

/// Zerlegt den Rohtext in Zeilen (LF oder CRLF) mit exakten Byte-Offsets.
pub fn zeilen(roh: &str) -> Vec<Zeile<'_>> {
    let mut out = Vec::new();
    let mut start = 0;
    for teil in roh.split_inclusive('\n') {
        let ohne_lf = teil.strip_suffix('\n').unwrap_or(teil);
        let ohne_cr = ohne_lf.strip_suffix('\r').unwrap_or(ohne_lf);
        out.push(Zeile {
            text: ohne_cr,
            start,
            ende: start + ohne_cr.len(),
        });
        start += teil.len();
    }
    out
}

/// Normalisierter Text mit Abbildung jedes Bytes auf den Rohtext.
#[derive(Debug, Clone)]
pub struct Normalisiert {
    pub text: String,
    /// `abbildung[i]` = Roh-Offset des normalisierten Bytes `i`; `abbildung[text.len()]` = Ende.
    abbildung: Vec<usize>,
}

impl Normalisiert {
    /// Ersetzt NBSP, schmale NBSP und Tabulatoren durch ein Leerzeichen, geschützte Bindestriche
    /// durch „-“ und entfernt weiche Trennzeichen; sonst unverändert.
    pub fn neu(roh: &str, basis: usize) -> Self {
        let mut text = String::with_capacity(roh.len());
        let mut abbildung = Vec::with_capacity(roh.len() + 1);
        for (i, c) in roh.char_indices() {
            let ersatz = match c {
                '\u{a0}' | '\u{202f}' | '\u{2007}' | '\t' => ' ',
                // geschützter Bindestrich (Word) → Bindestrich; weiches Trennzeichen entfällt
                '\u{2011}' | '\u{2010}' => '-',
                '\u{ad}' | '\u{200b}' => continue,
                c => c,
            };
            let vorher = text.len();
            text.push(ersatz);
            for _ in vorher..text.len() {
                abbildung.push(basis + i);
            }
        }
        abbildung.push(basis + roh.len());
        Self { text, abbildung }
    }

    /// Roh-Span eines normalisierten Bereichs.
    pub fn roh_span(&self, start: usize, ende: usize) -> (usize, usize) {
        let s = self.abbildung[start.min(self.text.len())];
        let e = if ende >= self.text.len() {
            self.abbildung[self.text.len()]
        } else {
            self.abbildung[ende]
        };
        (s, e.max(s))
    }
}

/// Sicherer Ausschnitt an Zeichengrenzen.
pub fn ausschnitt(s: &str, start: usize, ende: usize) -> &str {
    let mut a = start.min(s.len());
    while !s.is_char_boundary(a) {
        a -= 1;
    }
    let mut b = ende.min(s.len()).max(a);
    while !s.is_char_boundary(b) {
        b += 1;
    }
    &s[a..b]
}

/// Der Satz um eine Fundstelle (zwischen Satzgrenzen „. “, „; “ oder Zeilenrändern), höchstens
/// `max` Bytes. Für Zitate im Bericht.
pub fn satz_um(text: &str, start: usize, ende: usize, max: usize) -> (usize, usize) {
    let grenze = |i: usize| -> bool {
        let b = text.as_bytes();
        i >= 2 && (b[i - 2] == b'.' || b[i - 2] == b';' || b[i - 2] == b':') && b[i - 1] == b' '
    };
    let mut a = start.min(text.len());
    while a > 0 && !grenze(a) && start - a < max / 2 {
        a -= 1;
    }
    while !text.is_char_boundary(a) {
        a += 1;
    }
    let mut b = ende.min(text.len());
    while b < text.len() && b - ende < max / 2 {
        let c = text.as_bytes()[b];
        b += 1;
        if (c == b'.' || c == b';') && (b == text.len() || text.as_bytes()[b] == b' ') {
            break;
        }
    }
    while !text.is_char_boundary(b) {
        b += 1;
    }
    (a, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeilen_offsets_lf_und_crlf() {
        let roh = "eins\r\nzwei\n\ndrei";
        let z = zeilen(roh);
        assert_eq!(z.len(), 4);
        assert_eq!(&roh[z[1].start..z[1].ende], "zwei");
        assert!(z[2].leer());
        assert_eq!(&roh[z[3].start..z[3].ende], "drei");
    }

    #[test]
    fn normalisierung_bildet_auf_rohbytes_ab() {
        let roh = "§\u{a0}4 Abs.\u{a0}2";
        let n = Normalisiert::neu(roh, 100);
        assert_eq!(n.text, "§ 4 Abs. 2");
        let p = n.text.find("4 Abs").unwrap();
        let (s, e) = n.roh_span(p, n.text.len());
        assert_eq!(&roh[s - 100..e - 100], "4 Abs.\u{a0}2");
    }

    #[test]
    fn satzgrenzen() {
        let t = "Erster Satz. Nach § 3 gilt das. Dritter.";
        let p = t.find("§ 3").unwrap();
        let (a, b) = satz_um(t, p, p + 4, 200);
        assert_eq!(&t[a..b], "Nach § 3 gilt das.");
    }
}
