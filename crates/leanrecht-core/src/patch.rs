//! Stichtag-atomic patch engine for amendment articles (HdR command subset).
//!
//! Articles with the same effective date are applied together before anything is checked;
//! event-dependent articles are never applied and are reported as undecidable.

use crate::gii::clean_ws;
use crate::model::{Absatz, EinheitStatus, NormEinheit, NormIndex, Nummer};
use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PatchOp {
    /// Replace (or append) one paragraph of a unit with new text.
    ReplaceAbsatz {
        enbez: String,
        absatz: String,
        text: String,
    },
    /// Insert a unit (replaces a unit of the same designation).
    InsertParagraf {
        enbez: String,
        titel: Option<String>,
        text: String,
    },
    /// Replace every occurrence of `alt` by `neu` in a unit (optionally one paragraph).
    ReplaceWords {
        enbez: String,
        absatz: Option<String>,
        alt: String,
        neu: String,
    },
    RepealParagraf {
        enbez: String,
    },
    EventDependentUndecidable {
        beschreibung: String,
    },
    /// Repeal one paragraph; it stays in place as "(weggefallen)".
    RepealAbsatz {
        enbez: String,
        absatz: String,
    },
    /// Repeal one number of a list ("§ 34 Nummer 11 wird aufgehoben"); it stays in place as
    /// "(weggefallen)". `absatz` is `None` for a unit without paragraph numbers.
    RepealNummer {
        enbez: String,
        absatz: Option<String>,
        nummer: String,
    },
    /// Insert a new paragraph after `nach` (append when `None`).
    InsertAbsatz {
        enbez: String,
        nach: Option<String>,
        absatz: String,
        text: String,
    },
    /// Renumber paragraphs at once ("Die bisherigen Absätze 4 und 5 werden die Absätze 5 und
    /// 6"). A target number may only be held by a paragraph renamed in the same op or by a
    /// repealed one, which then disappears.
    RenumberAbsaetze {
        enbez: String,
        paare: Vec<(String, String)>,
    },
    /// Replace an existing unit completely ("§ 5 wird durch den folgenden § 5 ersetzt").
    ReplaceParagraf {
        enbez: String,
        titel: Option<String>,
        text: String,
    },
    /// A command the engine does not model. It is never applied and never dropped: the CI
    /// reports it as undecidable.
    NichtUnterstuetzt {
        raw_text: String,
        grund: String,
    },
}

impl PatchOp {
    /// Location the op writes to: unit and, for paragraph-level ops, the paragraph.
    /// `None` for ops without a modelled location.
    pub fn ort(&self) -> Option<(&str, Option<&str>)> {
        match self {
            Self::ReplaceAbsatz { enbez, absatz, .. }
            | Self::RepealAbsatz { enbez, absatz }
            | Self::InsertAbsatz { enbez, absatz, .. } => Some((enbez, Some(absatz))),
            Self::ReplaceWords { enbez, absatz, .. } | Self::RepealNummer { enbez, absatz, .. } => {
                Some((enbez, absatz.as_deref()))
            }
            Self::InsertParagraf { enbez, .. }
            | Self::ReplaceParagraf { enbez, .. }
            | Self::RenumberAbsaetze { enbez, .. }
            | Self::RepealParagraf { enbez } => Some((enbez, None)),
            Self::EventDependentUndecidable { .. } | Self::NichtUnterstuetzt { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Inkrafttreten {
    Stichtag(String),
    Ereignisabhaengig(String),
    /// The Inkrafttretensvorschrift could not be read: undecidable, never guessed.
    NichtErkannt(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StichtagsStatus {
    Wirksam,
    NichtWirksam,
    Unentscheidbar,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aenderungsartikel {
    pub bezeichnung: String,
    pub ziel_slug: String,
    pub inkrafttreten: Inkrafttreten,
    pub ops: Vec<PatchOp>,
}

impl Aenderungsartikel {
    pub fn stichtags_status(&self, tag: &str) -> StichtagsStatus {
        match &self.inkrafttreten {
            Inkrafttreten::Stichtag(t) if t == tag => StichtagsStatus::Wirksam,
            Inkrafttreten::Stichtag(_) => StichtagsStatus::NichtWirksam,
            Inkrafttreten::Ereignisabhaengig(_) | Inkrafttreten::NichtErkannt(_) => {
                StichtagsStatus::Unentscheidbar
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixtureQuelle {
    pub url: String,
    pub sha256: String,
    pub abgerufen: String,
}

/// One paragraph of the Inkrafttretensvorschrift. `betrifft` empty = Grundtermin (all other
/// articles).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InkrafttretensAbsatz {
    pub absatz: String,
    pub betrifft: Vec<String>,
    pub inkrafttreten: Inkrafttreten,
    pub wortlaut: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inkrafttretensvorschrift {
    pub artikel: String,
    pub fundstelle: String,
    pub absaetze: Vec<InkrafttretensAbsatz>,
}

impl Inkrafttretensvorschrift {
    /// The rule for an article: the paragraph naming it, otherwise the Grundtermin.
    pub fn fuer(&self, bezeichnung: &str) -> Option<&InkrafttretensAbsatz> {
        self.absaetze
            .iter()
            .find(|a| a.betrifft.iter().any(|b| b == bezeichnung))
            .or_else(|| self.absaetze.iter().find(|a| a.betrifft.is_empty()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aenderungsgesetz {
    pub drucksache: String,
    #[serde(default)]
    pub titel: Option<String>,
    #[serde(default)]
    pub quelle: Option<FixtureQuelle>,
    /// Provenance and caveats of the modelled amendment text.
    pub hinweis: String,
    pub stichtag: String,
    #[serde(default)]
    pub inkrafttretensvorschrift: Option<Inkrafttretensvorschrift>,
    pub artikel: Vec<Aenderungsartikel>,
}

impl Aenderungsgesetz {
    pub fn laden(path: &std::path::Path) -> Result<Self> {
        let s = std::fs::read_to_string(path).with_context(|| format!("{}", path.display()))?;
        let g: Self =
            serde_json::from_str(&s).with_context(|| format!("JSON {}", path.display()))?;
        g.pruefe_inkrafttreten()
            .with_context(|| format!("{}", path.display()))?;
        Ok(g)
    }

    pub fn artikel(&self, bezeichnung: &str) -> Option<&Aenderungsartikel> {
        self.artikel.iter().find(|a| a.bezeichnung == bezeichnung)
    }

    /// Every modelled article must carry exactly the date its Inkrafttretensvorschrift gives it.
    pub fn pruefe_inkrafttreten(&self) -> Result<()> {
        let Some(v) = &self.inkrafttretensvorschrift else {
            return Ok(());
        };
        for a in &self.artikel {
            let regel = v
                .fuer(&a.bezeichnung)
                .with_context(|| format!("{}: keine Regel in {}", a.bezeichnung, v.artikel))?;
            if regel.inkrafttreten != a.inkrafttreten {
                bail!(
                    "{}: Inkrafttreten {:?} widerspricht {} Abs. {} ({:?})",
                    a.bezeichnung,
                    a.inkrafttreten,
                    v.artikel,
                    regel.absatz,
                    regel.inkrafttreten
                );
            }
        }
        Ok(())
    }
}

/// The set of law versions a check runs against.
#[derive(Debug, Clone, Default)]
pub struct Rechtsstand {
    pub dokumente: BTreeMap<String, NormIndex>,
}

static ABSATZ_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|\s)\((\d{1,3}[a-z]{0,2})\)\s").unwrap());

fn absaetze_aus_text(text: &str) -> Vec<Absatz> {
    let starts: Vec<(usize, String)> = ABSATZ_START
        .captures_iter(text)
        .map(|c| (c.get(1).unwrap().start() - 1, c[1].to_string()))
        .collect();
    if starts.is_empty() {
        return vec![neuer_absatz(String::new(), text)];
    }
    let mut out = Vec::new();
    for (i, (s, l)) in starts.iter().enumerate() {
        let e = starts.get(i + 1).map(|x| x.0).unwrap_or(text.len());
        out.push(neuer_absatz(l.clone(), &text[*s..e]));
    }
    out
}

static NUMMER_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|\s)(\d{1,2})\.\s").unwrap());

/// "folgende Aufgaben: 1. …, 2. …, 3. …": a numbered list after a colon, counted from 1.
fn nummern_aus_text(text: &str) -> (usize, Vec<Nummer>) {
    let Some(doppelpunkt) = text.find(':') else {
        return (text.len(), Vec::new());
    };
    let mut starts: Vec<(usize, usize, String)> = Vec::new();
    for c in NUMMER_START.captures_iter(&text[doppelpunkt..]) {
        let l = &c[1];
        if l.parse::<usize>().ok() == Some(starts.len() + 1) {
            let m = c.get(1).unwrap();
            starts.push((
                doppelpunkt + m.start(),
                doppelpunkt + m.end() + 1,
                l.to_string(),
            ));
        }
    }
    if starts.len() < 2 {
        return (text.len(), Vec::new());
    }
    let nummern = starts
        .iter()
        .enumerate()
        .map(|(i, (_, inhalt, label))| {
            let ende = starts.get(i + 1).map_or(text.len(), |n| n.0);
            let t = clean_ws(&text[*inhalt..ende]);
            Nummer {
                label: label.clone(),
                status: EinheitStatus::Aktiv,
                text: t.clone(),
                eigentext: t,
                byte_span: (0, 0),
                buchstaben: Vec::new(),
                rueckverweisungsklausel: None,
                liste: 0,
            }
        })
        .collect();
    (starts[0].0, nummern)
}

fn neuer_absatz(label: String, text: &str) -> Absatz {
    let text = clean_ws(text);
    let (einleitung_ende, nummern) = nummern_aus_text(&text);
    let eigentext = clean_ws(&text[..einleitung_ende]);
    Absatz {
        label,
        status: EinheitStatus::Aktiv,
        listen_einleitungen: if nummern.is_empty() {
            Vec::new()
        } else {
            vec![eigentext.clone()]
        },
        eigentext,
        text,
        byte_span: (0, 0),
        nummern,
        rueckverweisungsklausel: None,
    }
}

fn neu_berechnen(e: &mut NormEinheit) {
    e.absaetze = e.gliederung.iter().map(|a| a.label.clone()).collect();
    e.text = clean_ws(
        &e.gliederung
            .iter()
            .map(|a| a.text.as_str())
            .collect::<Vec<_>>()
            .join(" "),
    );
}

/// The unit an amendment writes to. A repealed unit cannot be amended (HdR: such a command is
/// "gegenstandslos und mithin nicht ausführbar").
fn einheit_mut<'a>(idx: &'a mut NormIndex, enbez: &str) -> Result<&'a mut NormEinheit> {
    let slug = idx.gii_slug.clone();
    let e = idx
        .einheiten
        .iter_mut()
        .find(|e| e.enbez == enbez)
        .with_context(|| format!("{enbez} nicht in {slug}: Änderungsbefehl nicht ausführbar"))?;
    if e.status == EinheitStatus::Weggefallen {
        bail!("{enbez} in {slug} ist aufgehoben: Änderungsbefehl nicht ausführbar");
    }
    Ok(e)
}

fn neue_einheit(enbez: &str, titel: &Option<String>, text: &str) -> NormEinheit {
    let mut e = NormEinheit {
        enbez: enbez.to_string(),
        enbez_roh: enbez.to_string(),
        doknr: String::new(),
        titel: titel.clone(),
        status: EinheitStatus::Aktiv,
        absaetze: Vec::new(),
        nummern: Vec::new(),
        gliederung: absaetze_aus_text(text),
        gliederung_bekannt: true,
        text: String::new(),
        fussnoten: String::new(),
        kursiv: Vec::new(),
        byte_span: (0, 0),
        aus_bereich: None,
    };
    neu_berechnen(&mut e);
    e
}

/// Replaces every occurrence and keeps whitespace normalised (a deletion leaves no gap).
fn ersetze(s: &mut String, alt: &str, neu: &str) -> usize {
    let n = s.matches(alt).count();
    if n > 0 {
        *s = clean_ws(&s.replace(alt, neu));
    }
    n
}

pub fn anwende_op(idx: &mut NormIndex, op: &PatchOp) -> Result<()> {
    match op {
        PatchOp::ReplaceAbsatz {
            enbez,
            absatz,
            text,
        } => {
            let e = einheit_mut(idx, enbez)?;
            let neu = neuer_absatz(absatz.clone(), text);
            match e.gliederung.iter_mut().find(|a| &a.label == absatz) {
                Some(a) => *a = neu,
                None => e.gliederung.push(neu),
            }
            neu_berechnen(e);
        }
        PatchOp::InsertParagraf { enbez, titel, text } => {
            let neu = neue_einheit(enbez, titel, text);
            match idx.einheiten.iter().position(|e| &e.enbez == enbez) {
                Some(i) => idx.einheiten[i] = neu,
                None => idx.einheiten.push(neu),
            }
        }
        PatchOp::ReplaceParagraf { enbez, titel, text } => {
            let e = einheit_mut(idx, enbez)?;
            *e = neue_einheit(enbez, titel, text);
        }
        PatchOp::ReplaceWords {
            enbez,
            absatz,
            alt,
            neu,
        } => {
            let e = einheit_mut(idx, enbez)?;
            let mut treffer = 0;
            for a in e.gliederung.iter_mut() {
                if absatz.as_ref().is_some_and(|l| l != &a.label) {
                    continue;
                }
                treffer += ersetze(&mut a.text, alt, neu);
                ersetze(&mut a.eigentext, alt, neu);
                for n in a.nummern.iter_mut() {
                    ersetze(&mut n.text, alt, neu);
                    ersetze(&mut n.eigentext, alt, neu);
                    for b in n.buchstaben.iter_mut() {
                        ersetze(&mut b.text, alt, neu);
                    }
                }
            }
            if treffer == 0 {
                let ort = absatz
                    .as_ref()
                    .map(|l| format!("{enbez} Abs. {l}"))
                    .unwrap_or_else(|| enbez.clone());
                bail!("„{alt}“ kommt in {ort} nicht vor: Änderungsbefehl nicht ausführbar");
            }
            neu_berechnen(e);
        }
        PatchOp::RepealParagraf { enbez } => {
            let e = einheit_mut(idx, enbez)?;
            e.status = EinheitStatus::Weggefallen;
            e.gliederung.clear();
            e.gliederung_bekannt = false;
            e.text = "(weggefallen)".into();
            neu_berechnen(e);
        }
        PatchOp::RepealAbsatz { enbez, absatz } => {
            let e = einheit_mut(idx, enbez)?;
            let a = e
                .gliederung
                .iter_mut()
                .find(|a| &a.label == absatz)
                .with_context(|| {
                    format!(
                        "{enbez} Abs. {absatz} nicht vorhanden: Änderungsbefehl nicht ausführbar"
                    )
                })?;
            if a.status == EinheitStatus::Weggefallen {
                bail!("{enbez} Abs. {absatz} ist aufgehoben: Änderungsbefehl nicht ausführbar");
            }
            let mut weg = neuer_absatz(absatz.clone(), &format!("({absatz}) (weggefallen)"));
            weg.status = EinheitStatus::Weggefallen;
            *a = weg;
            neu_berechnen(e);
        }
        PatchOp::RepealNummer {
            enbez,
            absatz,
            nummer,
        } => {
            let e = einheit_mut(idx, enbez)?;
            let ort = match absatz {
                Some(l) => format!("{enbez} Abs. {l} Nr. {nummer}"),
                None => format!("{enbez} Nr. {nummer}"),
            };
            let mut kandidaten: Vec<&mut Absatz> = e
                .gliederung
                .iter_mut()
                .filter(|a| match absatz {
                    Some(l) => &a.label == l,
                    None => a.nummern.iter().any(|n| &n.label == nummer),
                })
                .collect();
            let a = match kandidaten.len() {
                1 => kandidaten.pop().unwrap(),
                0 => bail!("{ort} nicht vorhanden: Änderungsbefehl nicht ausführbar"),
                _ => bail!(
                    "{ort} nicht eindeutig (mehrere Absätze): Änderungsbefehl nicht ausführbar"
                ),
            };
            let n = a
                .nummern
                .iter_mut()
                .find(|n| &n.label == nummer)
                .with_context(|| {
                    format!("{ort} nicht vorhanden: Änderungsbefehl nicht ausführbar")
                })?;
            if n.status == EinheitStatus::Weggefallen {
                bail!("{ort} ist aufgehoben: Änderungsbefehl nicht ausführbar");
            }
            let alt = std::mem::replace(&mut n.text, "(weggefallen)".into());
            n.eigentext = "(weggefallen)".into();
            n.status = EinheitStatus::Weggefallen;
            n.buchstaben.clear();
            n.rueckverweisungsklausel = None;
            if !alt.is_empty() {
                a.text = clean_ws(&a.text.replacen(&alt, "(weggefallen)", 1));
            }
            neu_berechnen(e);
        }
        PatchOp::InsertAbsatz {
            enbez,
            nach,
            absatz,
            text,
        } => {
            let e = einheit_mut(idx, enbez)?;
            let neu = neuer_absatz(absatz.clone(), text);
            // A repealed paragraph's number may be reused; a live one may not.
            if let Some(i) = e.gliederung.iter().position(|a| &a.label == absatz) {
                if e.gliederung[i].status != EinheitStatus::Weggefallen {
                    bail!(
                        "{enbez} Abs. {absatz} besteht bereits: Änderungsbefehl nicht ausführbar"
                    );
                }
                e.gliederung[i] = neu;
            } else {
                let pos = match nach {
                    None => e.gliederung.len(),
                    Some(l) => e
                        .gliederung
                        .iter()
                        .position(|a| &a.label == l)
                        .with_context(|| {
                            format!(
                                "{enbez} Abs. {l} nicht vorhanden: Änderungsbefehl nicht ausführbar"
                            )
                        })?
                        + 1,
                };
                e.gliederung.insert(pos, neu);
            }
            neu_berechnen(e);
        }
        PatchOp::RenumberAbsaetze { enbez, paare } => {
            let e = einheit_mut(idx, enbez)?;
            let von: BTreeSet<&str> = paare.iter().map(|(v, _)| v.as_str()).collect();
            let ziele: BTreeSet<&str> = paare.iter().map(|(_, n)| n.as_str()).collect();
            for (v, n) in paare {
                if !e.gliederung.iter().any(|a| &a.label == v) {
                    bail!("{enbez} Abs. {v} nicht vorhanden: Änderungsbefehl nicht ausführbar");
                }
                if e.gliederung.iter().any(|a| {
                    &a.label == n
                        && !von.contains(n.as_str())
                        && a.status != EinheitStatus::Weggefallen
                }) {
                    bail!("{enbez} Abs. {n} besteht bereits: Änderungsbefehl nicht ausführbar");
                }
            }
            e.gliederung.retain(|a| {
                !(ziele.contains(a.label.as_str())
                    && !von.contains(a.label.as_str())
                    && a.status == EinheitStatus::Weggefallen)
            });
            for a in &mut e.gliederung {
                let Some((v, n)) = paare.iter().find(|(v, _)| *v == a.label) else {
                    continue;
                };
                let (alt, neu) = (format!("({v})"), format!("({n})"));
                for t in [&mut a.text, &mut a.eigentext] {
                    if let Some(r) = t.strip_prefix(alt.as_str()) {
                        *t = format!("{neu}{r}");
                    }
                }
                a.label = n.clone();
            }
            neu_berechnen(e);
        }
        PatchOp::EventDependentUndecidable { .. } | PatchOp::NichtUnterstuetzt { .. } => {}
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
pub struct BatchErgebnis {
    pub angewendet: Vec<String>,
    pub unentscheidbar: Vec<String>,
    pub nicht_wirksam: Vec<String>,
    /// Unsupported commands inside applied articles (never silently dropped).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub nicht_unterstuetzt: Vec<String>,
}

/// Applies all articles effective on `tag` together (atomic), skipping event-dependent ones.
pub fn anwende_batch(
    stand: &Rechtsstand,
    artikel: &[&Aenderungsartikel],
    tag: &str,
) -> Result<(Rechtsstand, BatchErgebnis)> {
    let mut neu = stand.clone();
    let mut erg = BatchErgebnis {
        angewendet: Vec::new(),
        unentscheidbar: Vec::new(),
        nicht_wirksam: Vec::new(),
        nicht_unterstuetzt: Vec::new(),
    };
    for a in artikel {
        match a.stichtags_status(tag) {
            StichtagsStatus::Wirksam => {
                let idx = neu.dokumente.get_mut(&a.ziel_slug).with_context(|| {
                    format!("{}: Zieldokument {} fehlt", a.bezeichnung, a.ziel_slug)
                })?;
                for op in &a.ops {
                    if let PatchOp::NichtUnterstuetzt { raw_text, .. } = op {
                        erg.nicht_unterstuetzt
                            .push(format!("{}: {raw_text}", a.bezeichnung));
                    }
                    anwende_op(idx, op).with_context(|| a.bezeichnung.clone())?;
                }
                erg.angewendet.push(a.bezeichnung.clone());
            }
            StichtagsStatus::Unentscheidbar => erg.unentscheidbar.push(a.bezeichnung.clone()),
            StichtagsStatus::NichtWirksam => erg.nicht_wirksam.push(a.bezeichnung.clone()),
        }
    }
    Ok((neu, erg))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gii::parse_bytes;
    use crate::model::{Pfad, PruefStatus, pruefe_pfad};

    const AO: &str = r#"<?xml version="1.0" encoding="UTF-8" ?><dokumente builddate="1" doknr="BJNRAO"><norm doknr="BJNRAO"><metadaten><jurabk>AO</jurabk></metadaten></norm><norm doknr="BJNRAO1"><metadaten><jurabk>AO</jurabk><enbez>§ 31b</enbez></metadaten><textdaten><text format="XML"><Content><P>(1) Eins.</P><P>(3a) Übermittlung an eine Stelle nach § 50c des Geldwäschegesetzes und nach § 55 Absatz 3b des Geldwäschegesetzes.</P></Content></text></textdaten></norm></dokumente>"#;
    const GWG: &str = r#"<?xml version="1.0" encoding="UTF-8" ?><dokumente builddate="1" doknr="BJNRGWG"><norm doknr="BJNRGWG"><metadaten><jurabk>GwG</jurabk></metadaten></norm><norm doknr="BJNRGWG1"><metadaten><jurabk>GwG</jurabk><enbez>§ 50</enbez></metadaten><textdaten><text format="XML"><Content><P>Text.</P></Content></text></textdaten></norm><norm doknr="BJNRGWG2"><metadaten><jurabk>GwG</jurabk><enbez>§ 55</enbez></metadaten><textdaten><text format="XML"><Content><P>(1) a</P><P>(3b) b</P></Content></text></textdaten></norm></dokumente>"#;

    fn stand() -> Rechtsstand {
        let mut s = Rechtsstand::default();
        s.dokumente.insert(
            "ao_1977".into(),
            parse_bytes(AO.as_bytes(), "ao_1977", "ao"),
        );
        s.dokumente.insert(
            "gwg_2017".into(),
            parse_bytes(GWG.as_bytes(), "gwg_2017", "gwg"),
        );
        s
    }

    fn art(b: &str, slug: &str, ink: Inkrafttreten, ops: Vec<PatchOp>) -> Aenderungsartikel {
        Aenderungsartikel {
            bezeichnung: b.into(),
            ziel_slug: slug.into(),
            inkrafttreten: ink,
            ops,
        }
    }

    #[test]
    fn same_day_articles_apply_atomically() {
        let tag = "T";
        let a10 = art(
            "Art. 10",
            "ao_1977",
            Inkrafttreten::Stichtag(tag.into()),
            vec![PatchOp::ReplaceWords {
                enbez: "§ 31b".into(),
                absatz: Some("3a".into()),
                alt: "§ 50c des Geldwäschegesetzes".into(),
                neu: "§ 50a des Geldwäschegesetzes".into(),
            }],
        );
        let a19 = art(
            "Art. 19",
            "gwg_2017",
            Inkrafttreten::Stichtag(tag.into()),
            vec![PatchOp::InsertParagraf {
                enbez: "§ 50a".into(),
                titel: None,
                text: "(1) Neu.".into(),
            }],
        );
        let a26 = art(
            "Art. 26",
            "gwg_2017",
            Inkrafttreten::Ereignisabhaengig("Ereignis".into()),
            vec![PatchOp::EventDependentUndecidable {
                beschreibung: "offen".into(),
            }],
        );
        let s = stand();
        let gwg = |s: &Rechtsstand| s.dokumente["gwg_2017"].clone();
        assert_eq!(
            pruefe_pfad(&gwg(&s), "§ 50c", &Pfad::default()),
            PruefStatus::ZielFehltInVollstaendigemDokument
        );

        // Naive: Art. 10 alone creates a transient dead reference to § 50a.
        let (naiv, _) = anwende_batch(&s, &[&a10], tag).unwrap();
        assert!(
            naiv.dokumente["ao_1977"]
                .einheit("§ 31b")
                .unwrap()
                .text
                .contains("§ 50a")
        );
        assert_eq!(
            pruefe_pfad(&gwg(&naiv), "§ 50a", &Pfad::default()),
            PruefStatus::ZielFehltInVollstaendigemDokument
        );

        // Atomic: Art. 10 + Art. 19 together resolve; Art. 26 stays undecidable.
        let (atomar, erg) = anwende_batch(&s, &[&a10, &a19, &a26], tag).unwrap();
        assert_eq!(
            pruefe_pfad(&gwg(&atomar), "§ 50a", &Pfad::default()),
            PruefStatus::ZielVorhanden
        );
        assert_eq!(erg.angewendet, vec!["Art. 10", "Art. 19"]);
        assert_eq!(erg.unentscheidbar, vec!["Art. 26"]);
        // Order inside a batch does not matter.
        let (umgekehrt, _) = anwende_batch(&s, &[&a26, &a19, &a10], tag).unwrap();
        assert_eq!(
            umgekehrt.dokumente["gwg_2017"],
            atomar.dokumente["gwg_2017"]
        );
        assert_eq!(umgekehrt.dokumente["ao_1977"], atomar.dokumente["ao_1977"]);
        // Different day: nothing applies.
        let (anders, erg) = anwende_batch(&s, &[&a10, &a19], "U").unwrap();
        assert_eq!(erg.nicht_wirksam.len(), 2);
        assert_eq!(anders.dokumente["gwg_2017"], s.dokumente["gwg_2017"]);
    }

    #[test]
    fn unexecutable_commands_fail_like_gii_gold_labels() {
        let mut idx = stand().dokumente["ao_1977"].clone();
        let op = PatchOp::ReplaceWords {
            enbez: "§ 31b".into(),
            absatz: None,
            alt: "§ 99z".into(),
            neu: "x".into(),
        };
        assert!(
            anwende_op(&mut idx, &op)
                .unwrap_err()
                .to_string()
                .contains("nicht ausführbar")
        );
        let op = PatchOp::RepealParagraf {
            enbez: "§ 77".into(),
        };
        assert!(anwende_op(&mut idx, &op).is_err());
        anwende_op(
            &mut idx,
            &PatchOp::RepealParagraf {
                enbez: "§ 31b".into(),
            },
        )
        .unwrap();
        assert_eq!(
            pruefe_pfad(&idx, "§ 31b", &Pfad::default()),
            PruefStatus::ZielAufgehoben
        );
        anwende_op(
            &mut idx,
            &PatchOp::InsertParagraf {
                enbez: "§ 31b".into(),
                titel: None,
                text: "(1) a (2) b".into(),
            },
        )
        .unwrap();
        anwende_op(
            &mut idx,
            &PatchOp::ReplaceAbsatz {
                enbez: "§ 31b".into(),
                absatz: "3".into(),
                text: "(3) c".into(),
            },
        )
        .unwrap();
        assert_eq!(idx.einheit("§ 31b").unwrap().absaetze, vec!["1", "2", "3"]);
    }

    #[test]
    fn paragraph_level_repeal_insert_and_replacement() {
        let mut idx = stand().dokumente["ao_1977"].clone();
        let op = |o: PatchOp, idx: &mut NormIndex| anwende_op(idx, &o);
        let p = |a: &str| Pfad {
            absatz: Some(a.into()),
            ..Pfad::default()
        };
        op(
            PatchOp::RepealAbsatz {
                enbez: "§ 31b".into(),
                absatz: "3a".into(),
            },
            &mut idx,
        )
        .unwrap();
        assert_eq!(
            pruefe_pfad(&idx, "§ 31b", &p("3a")),
            PruefStatus::ZielAufgehoben
        );
        assert_eq!(
            pruefe_pfad(&idx, "§ 31b", &p("1")),
            PruefStatus::ZielVorhanden
        );
        // Repealing twice, or a paragraph that does not exist, is not executable.
        for a in ["3a", "9"] {
            let e = op(
                PatchOp::RepealAbsatz {
                    enbez: "§ 31b".into(),
                    absatz: a.into(),
                },
                &mut idx,
            )
            .unwrap_err();
            assert!(e.to_string().contains("nicht ausführbar"), "{a}: {e}");
        }
        // A live paragraph number cannot be inserted again; a repealed one can be reused.
        let ins = |absatz: &str, nach: Option<&str>| PatchOp::InsertAbsatz {
            enbez: "§ 31b".into(),
            nach: nach.map(Into::into),
            absatz: absatz.into(),
            text: format!("({absatz}) neu"),
        };
        assert!(op(ins("1", None), &mut idx).is_err());
        assert!(op(ins("1a", Some("7")), &mut idx).is_err());
        op(ins("1a", Some("1")), &mut idx).unwrap();
        op(ins("3a", None), &mut idx).unwrap();
        assert_eq!(
            idx.einheit("§ 31b").unwrap().absaetze,
            vec!["1", "1a", "3a"]
        );
        assert_eq!(
            pruefe_pfad(&idx, "§ 31b", &p("3a")),
            PruefStatus::ZielVorhanden
        );
        // Renumbering is atomic, may reuse a repealed number and keeps the label prefix.
        let ren = |paare: &[(&str, &str)]| PatchOp::RenumberAbsaetze {
            enbez: "§ 31b".into(),
            paare: paare
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect(),
        };
        assert!(op(ren(&[("1", "1a")]), &mut idx).is_err());
        assert!(op(ren(&[("9", "10")]), &mut idx).is_err());
        let mut r = idx.clone();
        op(ren(&[("1a", "3a"), ("3a", "4")]), &mut r).unwrap();
        assert_eq!(r.einheit("§ 31b").unwrap().absaetze, vec!["1", "3a", "4"]);
        assert!(
            r.einheit("§ 31b").unwrap().gliederung[2]
                .text
                .starts_with("(4) ")
        );
        op(
            PatchOp::RepealAbsatz {
                enbez: "§ 31b".into(),
                absatz: "3a".into(),
            },
            &mut r,
        )
        .unwrap();
        op(ren(&[("4", "3a")]), &mut r).unwrap();
        assert_eq!(r.einheit("§ 31b").unwrap().absaetze, vec!["1", "3a"]);
        // Replacing a unit requires it to exist and live.
        let ersetze = |enbez: &str| PatchOp::ReplaceParagraf {
            enbez: enbez.into(),
            titel: Some("Neu".into()),
            text: "(1) x".into(),
        };
        assert!(op(ersetze("§ 99"), &mut idx).is_err());
        op(ersetze("§ 31b"), &mut idx).unwrap();
        assert_eq!(idx.einheit("§ 31b").unwrap().absaetze, vec!["1"]);
        // Unsupported commands never change the law.
        let vorher = idx.clone();
        op(
            PatchOp::NichtUnterstuetzt {
                raw_text: "x".into(),
                grund: "y".into(),
            },
            &mut idx,
        )
        .unwrap();
        assert_eq!(idx, vorher);
    }

    #[test]
    fn fixture_follows_the_official_inkrafttretensvorschrift() {
        let pfad = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/br_drs_692_26.json");
        let g = Aenderungsgesetz::laden(&pfad).unwrap();
        let v = g.inkrafttretensvorschrift.as_ref().unwrap();
        assert_eq!(v.absaetze.len(), 6);
        let ink = |b: &str| v.fuer(b).unwrap().inkrafttreten.clone();
        let tag = Inkrafttreten::Stichtag("Tag nach der Verkündung".into());
        for b in ["Art. 10", "Art. 17", "Art. 19", "Art. 23 Abs. 10"] {
            assert_eq!(ink(b), tag, "{b}");
        }
        assert_eq!(
            ink("Art. 11"),
            Inkrafttreten::Stichtag("1. Januar 2027".into())
        );
        assert_eq!(
            ink("Art. 13 Nr. 2–4"),
            Inkrafttreten::Stichtag("1. Januar 2028".into())
        );
        for b in ["Art. 9", "Art. 13 Nr. 1 Buchst. b", "Art. 23 Abs. 9"] {
            assert!(matches!(ink(b), Inkrafttreten::Ereignisabhaengig(_)), "{b}");
        }
        // Art. 10 replaces AO § 31b Abs. 3a completely (S. 68).
        let PatchOp::ReplaceAbsatz {
            enbez,
            absatz,
            text,
        } = &g.artikel("Art. 10").unwrap().ops[0]
        else {
            panic!("Art. 10 muss ReplaceAbsatz sein");
        };
        assert_eq!((enbez.as_str(), absatz.as_str()), ("§ 31b", "3a"));
        assert_eq!(text.matches("§ 50a des Geldwäschegesetzes").count(), 2);
        assert_eq!(
            text.matches("§ 50 Nummer 9 des Geldwäschegesetzes").count(),
            2
        );
        assert!(!text.contains("§ 50c"));
        // A modelled date that contradicts Art. 26 is rejected.
        let mut falsch = g.clone();
        falsch.artikel[1].inkrafttreten = Inkrafttreten::Stichtag("1. Januar 2027".into());
        assert!(falsch.pruefe_inkrafttreten().is_err());
    }

    #[test]
    fn inserted_paragraph_keeps_numbered_tasks() {
        let mut idx = stand().dokumente["gwg_2017"].clone();
        anwende_op(
            &mut idx,
            &PatchOp::InsertParagraf {
                enbez: "§ 50a".into(),
                titel: None,
                text: "(1) Eins. (2) Folgende Aufgaben: 1. a nach § 50 Nummer 9, 2. b, 3. c nach § 51. (3) Drei nach den Absätzen 1 und 2.".into(),
            },
        )
        .unwrap();
        let e = idx.einheit("§ 50a").unwrap();
        assert_eq!(e.absaetze, vec!["1", "2", "3"]);
        let labels: Vec<&str> = e.gliederung[1]
            .nummern
            .iter()
            .map(|n| n.label.as_str())
            .collect();
        assert_eq!(labels, vec!["1", "2", "3"]);
        assert_eq!(e.gliederung[1].nummern[2].text, "c nach § 51.");
        assert!(e.gliederung[0].nummern.is_empty());
    }
}
