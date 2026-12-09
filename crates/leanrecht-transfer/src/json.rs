//! Minimaler JSON-Schreiber mit exakten Dezimalzahlen (keine Gleitkommazahlen im Export).

use crate::gesetz::N;

#[derive(Clone, Debug)]
pub enum Json {
    Null,
    Bool(bool),
    /// Zahl als fertiges JSON-Literal (z. B. exakte Dezimalzahl).
    Zahl(String),
    Text(String),
    Liste(Vec<Json>),
    Objekt(Vec<(String, Json)>),
}

impl Json {
    pub fn text(s: impl Into<String>) -> Json {
        Json::Text(s.into())
    }
    pub fn ganz(n: impl Into<i128>) -> Json {
        Json::Zahl(n.into().to_string())
    }
    pub fn nat(n: N) -> Json {
        Json::Zahl(n.to_string())
    }
    /// Cent-Betrag als Euro-Dezimalzahl mit zwei Nachkommastellen.
    pub fn euro(cent: i128) -> Json {
        Json::Zahl(dezimal(cent, 2))
    }
    pub fn objekt(felder: Vec<(&str, Json)>) -> Json {
        Json::Objekt(
            felder
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
        )
    }

    pub fn schreiben(&self, out: &mut String, einzug: usize) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Zahl(z) => out.push_str(z),
            Json::Text(s) => text_schreiben(out, s),
            Json::Liste(l) => {
                if l.is_empty() {
                    out.push_str("[]");
                    return;
                }
                // Listen aus Skalaren und kleinen Objekten (Kurvenpunkte) einzeilig je Element.
                out.push('[');
                for (i, v) in l.iter().enumerate() {
                    out.push('\n');
                    einruecken(out, einzug + 1);
                    v.schreiben(out, einzug + 1);
                    if i + 1 < l.len() {
                        out.push(',');
                    }
                }
                out.push('\n');
                einruecken(out, einzug);
                out.push(']');
            }
            Json::Objekt(f) => {
                if f.is_empty() {
                    out.push_str("{}");
                    return;
                }
                let flach = f.iter().all(|(_, v)| {
                    matches!(
                        v,
                        Json::Null | Json::Bool(_) | Json::Zahl(_) | Json::Text(_)
                    )
                }) && f.len() <= 16;
                if flach {
                    out.push('{');
                    for (i, (k, v)) in f.iter().enumerate() {
                        text_schreiben(out, k);
                        out.push_str(": ");
                        v.schreiben(out, einzug);
                        if i + 1 < f.len() {
                            out.push_str(", ");
                        }
                    }
                    out.push('}');
                    return;
                }
                out.push('{');
                for (i, (k, v)) in f.iter().enumerate() {
                    out.push('\n');
                    einruecken(out, einzug + 1);
                    text_schreiben(out, k);
                    out.push_str(": ");
                    v.schreiben(out, einzug + 1);
                    if i + 1 < f.len() {
                        out.push(',');
                    }
                }
                out.push('\n');
                einruecken(out, einzug);
                out.push('}');
            }
        }
    }

    pub fn als_text(&self) -> String {
        let mut s = String::new();
        self.schreiben(&mut s, 0);
        s.push('\n');
        s
    }
}

fn einruecken(out: &mut String, n: usize) {
    for _ in 0..n {
        out.push_str("  ");
    }
}

fn text_schreiben(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Ganzzahl `wert / 10^stellen` als exakte Dezimalzahl.
pub fn dezimal(wert: i128, stellen: u32) -> String {
    let teiler = 10i128.pow(stellen);
    let vz = if wert < 0 { "-" } else { "" };
    let b = wert.unsigned_abs();
    let t = teiler as u128;
    if stellen == 0 {
        format!("{vz}{b}")
    } else {
        format!("{vz}{}.{:0width$}", b / t, b % t, width = stellen as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dezimalzahlen_sind_exakt() {
        assert_eq!(dezimal(-2372, 2), "-23.72");
        assert_eq!(dezimal(5, 2), "0.05");
        assert_eq!(dezimal(3372, 1), "337.2");
        assert_eq!(dezimal(0, 2), "0.00");
        assert_eq!(dezimal(-5, 1), "-0.5");
    }

    #[test]
    fn texte_werden_escaped() {
        let j = Json::objekt(vec![("a\"b", Json::text("§ 1\n\\"))]);
        assert_eq!(j.als_text(), "{\"a\\\"b\": \"§ 1\\n\\\\\"}\n");
    }
}
