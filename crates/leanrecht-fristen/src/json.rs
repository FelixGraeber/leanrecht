//! Minimaler JSON-Schreiber (keine Abhängigkeiten, stabile Schlüsselreihenfolge).

/// JSON-Wert mit geordneten Objekten.
#[derive(Clone, Debug, PartialEq)]
pub enum Wert {
    Null,
    Bool(bool),
    Zahl(u64),
    Text(String),
    Liste(Vec<Wert>),
    Objekt(Vec<(String, Wert)>),
}

impl Wert {
    /// Objekt aus Schlüssel-Wert-Paaren.
    pub fn objekt<K: Into<String>>(paare: impl IntoIterator<Item = (K, Wert)>) -> Wert {
        Wert::Objekt(paare.into_iter().map(|(k, v)| (k.into(), v)).collect())
    }

    /// Text-Wert.
    pub fn text(s: impl Into<String>) -> Wert {
        Wert::Text(s.into())
    }

    /// Eingerückte Darstellung (zwei Leerzeichen), mit abschließendem Zeilenumbruch.
    pub fn schoen(&self) -> String {
        let mut aus = String::new();
        self.schreibe(&mut aus, 0);
        aus.push('\n');
        aus
    }

    fn schreibe(&self, aus: &mut String, tiefe: usize) {
        match self {
            Wert::Null => aus.push_str("null"),
            Wert::Bool(b) => aus.push_str(if *b { "true" } else { "false" }),
            Wert::Zahl(n) => aus.push_str(&n.to_string()),
            Wert::Text(s) => schreibe_text(aus, s),
            Wert::Liste(l) if l.is_empty() => aus.push_str("[]"),
            Wert::Liste(l) => {
                let flach = l
                    .iter()
                    .all(|w| matches!(w, Wert::Zahl(_) | Wert::Bool(_) | Wert::Null));
                if flach {
                    aus.push('[');
                    for (i, w) in l.iter().enumerate() {
                        if i > 0 {
                            aus.push_str(", ");
                        }
                        w.schreibe(aus, tiefe);
                    }
                    aus.push(']');
                    return;
                }
                aus.push_str("[\n");
                for (i, w) in l.iter().enumerate() {
                    einruecken(aus, tiefe + 1);
                    w.schreibe(aus, tiefe + 1);
                    if i + 1 < l.len() {
                        aus.push(',');
                    }
                    aus.push('\n');
                }
                einruecken(aus, tiefe);
                aus.push(']');
            }
            Wert::Objekt(o) if o.is_empty() => aus.push_str("{}"),
            Wert::Objekt(o) => {
                aus.push_str("{\n");
                for (i, (k, w)) in o.iter().enumerate() {
                    einruecken(aus, tiefe + 1);
                    schreibe_text(aus, k);
                    aus.push_str(": ");
                    w.schreibe(aus, tiefe + 1);
                    if i + 1 < o.len() {
                        aus.push(',');
                    }
                    aus.push('\n');
                }
                einruecken(aus, tiefe);
                aus.push('}');
            }
        }
    }
}

fn einruecken(aus: &mut String, tiefe: usize) {
    for _ in 0..tiefe {
        aus.push_str("  ");
    }
}

fn schreibe_text(aus: &mut String, s: &str) {
    aus.push('"');
    for c in s.chars() {
        match c {
            '"' => aus.push_str("\\\""),
            '\\' => aus.push_str("\\\\"),
            '\n' => aus.push_str("\\n"),
            '\r' => aus.push_str("\\r"),
            '\t' => aus.push_str("\\t"),
            c if u32::from(c) < 0x20 => aus.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => aus.push(c),
        }
    }
    aus.push('"');
}

#[cfg(test)]
mod tests {
    use super::Wert;

    #[test]
    fn maskierung_und_struktur() {
        let w = Wert::objekt([
            ("a", Wert::text("x\"y\\z\n§")),
            ("b", Wert::Liste(vec![Wert::Zahl(1), Wert::Bool(true)])),
            ("c", Wert::Liste(vec![])),
            ("d", Wert::Null),
        ]);
        assert_eq!(
            w.schoen(),
            "{\n  \"a\": \"x\\\"y\\\\z\\n§\",\n  \"b\": [1, true],\n  \"c\": [],\n  \"d\": null\n}\n"
        );
    }
}
