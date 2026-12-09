//! Normtext-Abgleich mit den amtlichen XML-Dateien von gesetze-im-internet.de.
//!
//! Jede modellierte Regel ist an ein wörtliches Zitat gebunden. [`pruefe`] liest die XML-Datei,
//! berechnet ihre SHA-256-Summe, zerlegt sie in Normen und Absätze und prüft jedes Zitat im
//! angegebenen Absatz. Negativ-Anker halten fest, was eine Norm gerade nicht enthält
//! (etwa dass § 108 Abs. 3 AO keine Hinweisausnahme wie § 31 Abs. 3 Satz 2 VwVfG kennt).

use std::path::Path;

use crate::sha256;

/// Ein wörtlicher Anker im Normtext.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Anker {
    /// `enbez` der Norm, etwa `§ 187`.
    pub norm: &'static str,
    /// Absatzmarke wie `(1)`; `None` für Normen ohne Absätze (dann ganzer Text).
    pub absatz: Option<&'static str>,
    /// Zitat nach Leerraum-Normalisierung.
    pub zitat: &'static str,
    /// `true`: Zitat muss vorkommen. `false`: darf in der ganzen Norm nicht vorkommen.
    pub vorhanden: bool,
    /// Lean-Gegenstück oder Modellierungsstatus.
    pub lean: &'static str,
}

/// Ein Gesetz mit Datei und Ankern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gesetz {
    pub kuerzel: &'static str,
    /// Pfad relativ zum GII-Datenverzeichnis.
    pub datei: &'static str,
    pub anker: &'static [Anker],
}

const fn a(
    norm: &'static str,
    absatz: Option<&'static str>,
    zitat: &'static str,
    lean: &'static str,
) -> Anker {
    Anker {
        norm,
        absatz,
        zitat,
        vorhanden: true,
        lean,
    }
}

const fn nicht(norm: &'static str, zitat: &'static str, lean: &'static str) -> Anker {
    Anker {
        norm,
        absatz: None,
        zitat,
        vorhanden: false,
        lean,
    }
}

const NICHT_MODELLIERT: &str = "nicht modelliert (außerhalb des Kerns, dokumentiert)";

/// Die vier Quellgesetze.
pub const GESETZE: [Gesetz; 4] = [
    Gesetz {
        kuerzel: "BGB",
        datei: "xml/bgb/BJNR001950896.xml",
        anker: &[
            a(
                "§ 186",
                None,
                "gelten die Auslegungsvorschriften der §§ 187 bis 193",
                "Anfrage (Rechtsgebiet.BGB)",
            ),
            a(
                "§ 187",
                Some("(1)"),
                "so wird bei der Berechnung der Frist der Tag nicht mitgerechnet, in welchen das Ereignis oder der Zeitpunkt fällt",
                "FristArt.ereignisfrist, tagesfristEnde",
            ),
            a(
                "§ 187",
                Some("(2)"),
                "Ist der Beginn eines Tages der für den Anfang einer Frist maßgebende Zeitpunkt, so wird dieser Tag bei der Berechnung der Frist mitgerechnet.",
                "FristArt.beginnfrist, tagesfristEnde",
            ),
            a(
                "§ 188",
                Some("(1)"),
                "Eine nach Tagen bestimmte Frist endigt mit dem Ablauf des letzten Tages der Frist.",
                "tagesfristEnde",
            ),
            a(
                "§ 188",
                Some("(2)"),
                "welcher durch seine Benennung oder seine Zahl dem Tage entspricht, in den das Ereignis oder der Zeitpunkt fällt",
                "monatsfristEnde .ereignisfrist, rohesFristende (.wochen)",
            ),
            a(
                "§ 188",
                Some("(2)"),
                "welcher dem Tage vorhergeht, der durch seine Benennung oder seine Zahl dem Anfangstag der Frist entspricht",
                "monatsfristEnde .beginnfrist",
            ),
            a(
                "§ 188",
                Some("(3)"),
                "Fehlt bei einer nach Monaten bestimmten Frist in dem letzten Monat der für ihren Ablauf maßgebende Tag, so endigt die Frist mit dem Ablauf des letzten Tages dieses Monats.",
                "monatsfristEnde (Kappung auf tageImMonat)",
            ),
            a(
                "§ 189",
                Some("(1)"),
                "Unter einem halben Jahr wird eine Frist von sechs Monaten, unter einem Vierteljahr eine Frist von drei Monaten, unter einem halben Monat eine Frist von 15 Tagen verstanden.",
                "Dauer.halbesJahr, Dauer.vierteljahr, Dauer.halberMonat",
            ),
            a(
                "§ 189",
                Some("(2)"),
                "so sind die 15 Tage zuletzt zu zählen",
                NICHT_MODELLIERT,
            ),
            a(
                "§ 190",
                None,
                "Im Falle der Verlängerung einer Frist wird die neue Frist von dem Ablauf der vorigen Frist an berechnet.",
                NICHT_MODELLIERT,
            ),
            a(
                "§ 191",
                None,
                "so wird der Monat zu 30, das Jahr zu 365 Tagen gerechnet",
                NICHT_MODELLIERT,
            ),
            a(
                "§ 192",
                None,
                "unter Ende des Monats der letzte Tag des Monats verstanden",
                NICHT_MODELLIERT,
            ),
            a(
                "§ 193",
                None,
                "eine Willenserklärung abzugeben oder eine Leistung zu bewirken",
                "Anfrage.erklaerungOderLeistung, werktagsregelGilt .BGB",
            ),
            a(
                "§ 193",
                None,
                "auf einen Sonntag, einen am Erklärungs- oder Leistungsort staatlich anerkannten allgemeinen Feiertag oder einen Sonnabend",
                "Ort, istFeiertag, istWochenende",
            ),
            a(
                "§ 193",
                None,
                "so tritt an die Stelle eines solchen Tages der nächste Werktag",
                "naechsterWerktag, fristende",
            ),
        ],
    },
    Gesetz {
        kuerzel: "AO",
        datei: "xml/ao_1977/BJNR006130976.xml",
        anker: &[
            a(
                "§ 108",
                Some("(1)"),
                "gelten die §§ 187 bis 193 des Bürgerlichen Gesetzbuchs entsprechend",
                "rohesFristende (Rechtsgebiet.AO)",
            ),
            a(
                "§ 108",
                Some("(2)"),
                "beginnt mit dem Tag, der auf die Bekanntgabe der Frist folgt",
                "FristArt.ereignisfrist (Behördenfrist)",
            ),
            a(
                "§ 108",
                Some("(3)"),
                "Fällt das Ende einer Frist auf einen Sonntag, einen gesetzlichen Feiertag oder einen Sonnabend, so endet die Frist mit dem Ablauf des nächstfolgenden Werktags.",
                "werktagsregelGilt .AO, ao_108_abs3_unbedingt",
            ),
            nicht(
                "§ 108",
                "unter Hinweis auf",
                "§ 108 Abs. 3 AO kennt keinen Satz 2; Anfrage.hinweisAufBestimmtenTag wirkt nur im VwVfG",
            ),
            a(
                "§ 108",
                Some("(4)"),
                "so endet dieser Zeitraum auch dann mit dem Ablauf seines letzten Tages",
                "Anfrage.behoerdlicherLeistungszeitraum",
            ),
            a(
                "§ 108",
                Some("(5)"),
                "Der von einer Behörde gesetzte Termin ist auch dann einzuhalten",
                NICHT_MODELLIERT,
            ),
            a(
                "§ 122",
                Some("(2)"),
                "am vierten Tage nach der Aufgabe zur Post",
                "bekanntgabeTageAO, bekanntgabeAO",
            ),
            a(
                "§ 355",
                Some("(1)"),
                "innerhalb eines Monats nach Bekanntgabe des Verwaltungsakts einzulegen",
                "einspruchsfrist, Faelle.einspruchAO",
            ),
        ],
    },
    Gesetz {
        kuerzel: "ZPO",
        datei: "xml/zpo/BJNR005330950.xml",
        anker: &[
            a(
                "§ 222",
                Some("(1)"),
                "Für die Berechnung der Fristen gelten die Vorschriften des Bürgerlichen Gesetzbuchs.",
                "rohesFristende (Rechtsgebiet.ZPO)",
            ),
            a(
                "§ 222",
                Some("(2)"),
                "Fällt das Ende einer Frist auf einen Sonntag, einen allgemeinen Feiertag oder einen Sonnabend, so endet die Frist mit Ablauf des nächsten Werktages.",
                "werktagsregelGilt .ZPO, zpo_222_abs2_unbedingt",
            ),
            nicht(
                "§ 222",
                "Willenserklärung",
                "keine Beschränkung wie § 193 BGB: zpo_222_abs2_unbedingt",
            ),
        ],
    },
    Gesetz {
        kuerzel: "VwVfG",
        datei: "xml/vwvfg/BJNR012530976.xml",
        anker: &[
            a(
                "§ 31",
                Some("(1)"),
                "gelten die §§ 187 bis 193 des Bürgerlichen Gesetzbuchs entsprechend",
                "rohesFristende (Rechtsgebiet.VwVfG)",
            ),
            a(
                "§ 31",
                Some("(3)"),
                "Fällt das Ende einer Frist auf einen Sonntag, einen gesetzlichen Feiertag oder einen Sonnabend, so endet die Frist mit dem Ablauf des nächstfolgenden Werktags.",
                "werktagsregelGilt .VwVfG",
            ),
            a(
                "§ 31",
                Some("(3)"),
                "Dies gilt nicht, wenn dem Betroffenen unter Hinweis auf diese Vorschrift ein bestimmter Tag als Ende der Frist mitgeteilt worden ist.",
                "Anfrage.hinweisAufBestimmtenTag, vwvfg_31_abs3_satz2",
            ),
            a(
                "§ 31",
                Some("(4)"),
                "so endet dieser Zeitraum auch dann mit dem Ablauf seines letzten Tages",
                "Anfrage.behoerdlicherLeistungszeitraum, leistungszeitraum_ohne_verschiebung",
            ),
            a(
                "§ 31",
                Some("(7)"),
                "Fristen, die von einer Behörde gesetzt sind, können verlängert werden.",
                NICHT_MODELLIERT,
            ),
        ],
    },
];

/// Eine Norm aus der XML-Datei.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Norm {
    pub enbez: String,
    pub titel: String,
    pub builddate: String,
    /// Absätze (je `<P>`), Leerraum normalisiert.
    pub absaetze: Vec<String>,
}

impl Norm {
    /// Absatz mit Marke `(n)`.
    pub fn absatz(&self, marke: &str) -> Option<&str> {
        self.absaetze
            .iter()
            .find(|p| p.starts_with(marke))
            .map(String::as_str)
    }

    /// Volltext (Absätze mit Leerzeichen verbunden).
    pub fn text(&self) -> String {
        self.absaetze.join(" ")
    }
}

/// Zerlegtes XML-Dokument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dokument {
    pub builddate: String,
    pub jurabk: String,
    /// Standangaben (`standtyp`, `standkommentar`) der Rahmennorm.
    pub stand: Vec<(String, String)>,
    pub normen: Vec<Norm>,
}

impl Dokument {
    /// Norm mit `enbez`.
    pub fn norm(&self, enbez: &str) -> Option<&Norm> {
        self.normen.iter().find(|n| n.enbez == enbez)
    }
}

fn zwischen<'a>(s: &'a str, auf: &str, zu: &str) -> Option<&'a str> {
    let start = s.find(auf)? + auf.len();
    let ende = s[start..].find(zu)? + start;
    Some(&s[start..ende])
}

fn attribut(tag: &str, name: &str) -> String {
    zwischen(tag, &format!("{name}=\""), "\"")
        .unwrap_or_default()
        .to_string()
}

/// Entfernt Tags (als Leerzeichen), dekodiert Entitäten und normalisiert Leerraum.
pub fn klartext(xml: &str) -> String {
    let mut roh = String::with_capacity(xml.len());
    let mut im_tag = false;
    for c in xml.chars() {
        match c {
            '<' => im_tag = true,
            '>' if im_tag => {
                im_tag = false;
                roh.push(' ');
            }
            _ if !im_tag => roh.push(c),
            _ => {}
        }
    }
    let dekodiert = entitaeten(&roh);
    let mut aus = String::with_capacity(dekodiert.len());
    for wort in dekodiert.split(|c: char| c.is_whitespace() || c == '\u{a0}') {
        if wort.is_empty() {
            continue;
        }
        let haengt_an = wort.starts_with([',', '.', ';', ':', ')']);
        if !aus.is_empty() && !haengt_an {
            aus.push(' ');
        }
        aus.push_str(wort);
    }
    aus
}

fn entitaeten(s: &str) -> String {
    let mut aus = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        aus.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(j) = rest.find(';').filter(|&j| j <= 10) else {
            aus.push('&');
            rest = &rest[1..];
            continue;
        };
        let name = &rest[1..j];
        let zeichen = match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some('\u{a0}'),
            _ => name
                .strip_prefix("#x")
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| name.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match zeichen {
            Some(c) => {
                aus.push(c);
                rest = &rest[j + 1..];
            }
            None => {
                aus.push('&');
                rest = &rest[1..];
            }
        }
    }
    aus.push_str(rest);
    aus
}

/// Zerlegt eine GII-XML-Datei.
pub fn zerlege(xml: &str) -> Dokument {
    let wurzel = zwischen(xml, "<dokumente", ">").unwrap_or_default();
    let mut dok = Dokument {
        builddate: attribut(wurzel, "builddate"),
        jurabk: String::new(),
        stand: Vec::new(),
        normen: Vec::new(),
    };
    let mut rest = xml;
    let mut erste = true;
    while let Some(i) = rest.find("<norm ") {
        let Some(len) = rest[i..].find("</norm>") else {
            break;
        };
        let block = &rest[i..i + len];
        rest = &rest[i + len + "</norm>".len()..];
        let kopf = zwischen(block, "<norm", ">").unwrap_or_default();
        let meta = zwischen(block, "<metadaten>", "</metadaten>").unwrap_or_default();
        if erste {
            erste = false;
            dok.jurabk = zwischen(meta, "<jurabk>", "</jurabk>")
                .map(klartext)
                .unwrap_or_default();
            let mut s = meta;
            while let Some(st) = zwischen(s, "<standangabe", "</standangabe>") {
                let typ = zwischen(st, "<standtyp>", "</standtyp>").map(klartext);
                let kommentar = zwischen(st, "<standkommentar>", "</standkommentar>").map(klartext);
                if let (Some(t), Some(k)) = (typ, kommentar) {
                    dok.stand.push((t, k));
                }
                let weiter = s.find("</standangabe>").map_or(s.len(), |p| p + 14);
                s = &s[weiter..];
            }
        }
        let Some(enbez) = zwischen(meta, "<enbez>", "</enbez>") else {
            continue;
        };
        let titel = meta
            .find("<titel")
            .and_then(|p| zwischen(&meta[p..], ">", "</titel>"))
            .map(klartext)
            .unwrap_or_default();
        let text = zwischen(block, "<textdaten>", "</textdaten>")
            .and_then(|t| t.find("<text").map(|p| &t[p..]))
            .and_then(|t| zwischen(t, ">", "</text>"))
            .unwrap_or_default();
        let absaetze = text
            .split("<P>")
            .map(klartext)
            .filter(|p| !p.is_empty())
            .collect();
        dok.normen.push(Norm {
            enbez: klartext(enbez),
            titel,
            builddate: attribut(kopf, "builddate"),
            absaetze,
        });
    }
    dok
}

/// Ergebnis eines Ankers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnkerErgebnis {
    pub anker: Anker,
    pub ok: bool,
    pub grund: String,
}

/// Prüft einen Anker gegen ein zerlegtes Dokument.
pub fn pruefe_anker(dok: &Dokument, anker: &Anker) -> AnkerErgebnis {
    let ergebnis = |ok: bool, grund: String| AnkerErgebnis {
        anker: *anker,
        ok,
        grund,
    };
    let Some(norm) = dok.norm(anker.norm) else {
        return ergebnis(false, format!("{} nicht gefunden", anker.norm));
    };
    if !anker.vorhanden {
        return if norm.text().contains(anker.zitat) {
            ergebnis(
                false,
                format!("„{}“ kommt in {} vor", anker.zitat, anker.norm),
            )
        } else {
            ergebnis(
                true,
                format!("„{}“ fehlt in {} (wie erwartet)", anker.zitat, anker.norm),
            )
        };
    }
    let (bereich, ort) = match anker.absatz {
        Some(m) => match norm.absatz(m) {
            Some(p) => (
                p.to_string(),
                format!("{} Abs. {}", anker.norm, m.trim_matches(['(', ')'])),
            ),
            None => return ergebnis(false, format!("{} {m} nicht gefunden", anker.norm)),
        },
        None => (norm.text(), anker.norm.to_string()),
    };
    if bereich.contains(anker.zitat) {
        ergebnis(true, format!("wörtlich in {ort}"))
    } else {
        ergebnis(false, format!("Zitat fehlt in {ort}"))
    }
}

/// Bericht über eine Quelldatei.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bericht {
    pub gesetz: Gesetz,
    pub sha256: String,
    pub bytes: u64,
    pub dokument: Dokument,
    pub anker: Vec<AnkerErgebnis>,
}

impl Bericht {
    /// Alle Anker erfüllt.
    pub fn ok(&self) -> bool {
        self.anker.iter().all(|a| a.ok)
    }

    /// Die referenzierten Normen in Tabellenreihenfolge, ohne Doppelungen.
    pub fn normen(&self) -> Vec<&Norm> {
        let mut aus: Vec<&Norm> = Vec::new();
        for a in self.gesetz.anker {
            if let Some(n) = self.dokument.norm(a.norm)
                && !aus.iter().any(|m| m.enbez == n.enbez)
            {
                aus.push(n);
            }
        }
        aus
    }
}

/// Liest und prüft die Quelldatei eines Gesetzes.
pub fn pruefe(datenverzeichnis: &Path, gesetz: &Gesetz) -> std::io::Result<Bericht> {
    let bytes = std::fs::read(datenverzeichnis.join(gesetz.datei))?;
    let xml = String::from_utf8_lossy(&bytes);
    let dokument = zerlege(&xml);
    let anker = gesetz
        .anker
        .iter()
        .map(|a| pruefe_anker(&dokument, a))
        .collect();
    Ok(Bericht {
        gesetz: *gesetz,
        sha256: sha256::hex(&bytes),
        bytes: bytes.len() as u64,
        dokument,
        anker,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROBE: &str = r#"<?xml version="1.0" encoding="UTF-8" ?><dokumente builddate="20261123220005" doknr="X"><norm builddate="1" doknr="X1"><metadaten><jurabk>AO 1977</jurabk><standangabe checked="ja"><standtyp>Stand</standtyp><standkommentar>zuletzt geändert durch Art. 6</standkommentar></standangabe></metadaten></norm><norm builddate="20261123220005" doknr="X2"><metadaten><jurabk>AO 1977</jurabk><enbez>§ 108</enbez><titel format="XML">Fristen und Termine</titel></metadaten><textdaten><text format="XML"><Content><P>(1) Erster&#160;Absatz &amp; mehr.</P><P>(3) Fällt das Ende einer Frist auf einen Sonntag, einen gesetzlichen Feiertag oder einen Sonnabend, so endet die Frist mit dem Ablauf des nächstfolgenden Werktags.</P></Content></text><fussnoten/></textdaten></norm><norm builddate="2" doknr="X3"><metadaten><enbez>§ 122</enbez></metadaten><textdaten><text format="XML"><Content><P>(2) gilt als bekannt gegeben <DL><DT>1.</DT><DD><LA>bei einer Übermittlung im Inland am vierten Tage nach der Aufgabe zur Post,</LA></DD></DL></P></Content></text></textdaten></norm></dokumente>"#;

    #[test]
    fn zerlegt_normen_und_absaetze() {
        let d = zerlege(PROBE);
        assert_eq!(d.builddate, "20261123220005");
        assert_eq!(d.jurabk, "AO 1977");
        assert_eq!(
            d.stand,
            vec![("Stand".into(), "zuletzt geändert durch Art. 6".into())]
        );
        let n = d.norm("§ 108").unwrap();
        assert_eq!(n.titel, "Fristen und Termine");
        assert_eq!(n.absatz("(1)"), Some("(1) Erster Absatz & mehr."));
        assert!(
            n.absatz("(3)")
                .unwrap()
                .ends_with("nächstfolgenden Werktags.")
        );
        let p = d.norm("§ 122").unwrap().absatz("(2)").unwrap();
        assert_eq!(
            p,
            "(2) gilt als bekannt gegeben 1. bei einer Übermittlung im Inland am vierten Tage nach der Aufgabe zur Post,"
        );
    }

    #[test]
    fn anker_positiv_und_negativ() {
        let d = zerlege(PROBE);
        let ao = &GESETZE[1];
        let abs3 = ao.anker.iter().find(|a| a.absatz == Some("(3)")).unwrap();
        assert!(pruefe_anker(&d, abs3).ok);
        let ohne_satz2 = ao.anker.iter().find(|a| !a.vorhanden).unwrap();
        assert!(pruefe_anker(&d, ohne_satz2).ok);
        let bekanntgabe = ao.anker.iter().find(|a| a.norm == "§ 122").unwrap();
        assert!(pruefe_anker(&d, bekanntgabe).ok);
        let falsch = Anker {
            zitat: "so endet die Frist mit Ablauf des nächsten Werktages.",
            ..*abs3
        };
        assert!(!pruefe_anker(&d, &falsch).ok);
        let fehlend = Anker {
            absatz: Some("(4)"),
            ..*abs3
        };
        assert!(!pruefe_anker(&d, &fehlend).ok);
    }
}
