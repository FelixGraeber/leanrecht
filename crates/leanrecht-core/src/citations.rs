//! German statutory citation extractor with the three orthogonal axes
//! (`ZielEbene`, `Zeitbindung`, `VerweisFunktion`) and the Gesetz-Registry that maps
//! designations such as "des Waffengesetzes" or "AO" to GII slugs.

use crate::gii::{clean_ws, kanonisch_enbez};
use crate::model::{NormIndex, Pfad, Zeitbindung, ZielEbene};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

fn re(p: &str) -> Regex {
    Regex::new(p).unwrap()
}

static UNIT: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:(§§?)|(Artikeln|Artikel|Art\.))\s*"));
static NUM: LazyLock<Regex> = LazyLock::new(|| re(r"^(\d{1,4}(?:\.\d{1,3})*[a-z]{0,2})"));
static LETTER: LazyLock<Regex> = LazyLock::new(|| re(r"^([a-z]{1,3})"));
static LEVEL: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(Absatz|Absätze|Absätzen|Abs\.|Satz|Sätze|Sätzen|Nummer|Nummern|Nr\.|Nrn\.|Buchstabe|Buchstaben|Buchst\.|lit\.)\s*",
    )
});
static SUBLEVEL: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:(?:Doppelbuchstabe|Doppelbuchstaben|Doppelbuchst\.|Dreifachbuchstabe|Unterabsatz|Unterabs\.|Spiegelstrich|Halbsatz|Halbs\.|Alternative|Alt\.|Variante)\s+[0-9a-z]{1,4}|(?:erste[rns]?|zweite[rns]?|dritte[rns]?|vierte[rns]?|letzte[rns]?|\d{1,2}\.)\s+(?:Halbsatz|Halbsatzes|Alternative|Variante|Unterabsatz|Unterabsatzes))",
    )
});
static SEP: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:,\s*|\s+)(oder|und|sowie|bis|beziehungsweise|bzw\.)\s+|^(,)\s*"));
static ARTIKEL_VOR_UNIT: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:den|dem|die|der|des)\s+(?:§|Artikel|Art\.)"));
static FASSUNG_STATISCH: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^,?\s*(in der (?:(?:am|bis zum|vor dem|ab dem|seit dem|zum|vom) [^,;()]{1,60}? )?(?:geltenden|gültigen|maßgeblichen|maßgebenden) Fassung|in der Fassung (?:der Bekanntmachung |des [^,;]{1,80}? )?vom \d{1,2}\. ?[A-Za-zä]+ \d{4}|a\. ?F\.|alter Fassung|aF\b)",
    )
});
/// A version laid down in an annex of the citing act ("§ 1.28 Nummer 5 der
/// Binnenschifffahrtsstraßen-Ordnung in der Fassung der Nummer II.2 des Anhangs zu dieser
/// Verordnung"): the citation targets the modified text, not the base law of the corpus.
static FASSUNG_ANHANG: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^,?\s*(in der Fassung (?:der |des )?[^,;()]{0,40}?(?:des Anhangs|des Anhanges|der Anlage)(?: [IVX]+| \d+[a-z]?)?(?: (?:zu )?dieser Verordnung)?|in der sich aus (?:dem Anhang|der Anlage)[^,;()]{0,60}? ergebenden Fassung|nach (?:Nummer [^,;()]{1,15} )?(?:des Anhangs|dem Anhang|der Anlage)(?: [IVX]+| \d+[a-z]?)? (?:zu )?dieser Verordnung)",
    )
});
static FASSUNG_DYNAMISCH: LazyLock<Regex> =
    LazyLock::new(|| re(r"^,?\s*in der jeweils (?:geltenden|gültigen) Fassung"));
static VOM_DATUM: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^vom \d{1,2}\. ?(?:Januar|Februar|März|April|Mai|Juni|Juli|August|September|Oktober|November|Dezember|\d{1,2}\.) ?(\d{4})",
    )
});
/// "des Waffengesetzes von 1972": a historical edition named by its year.
static VON_JAHR: LazyLock<Regex> = LazyLock::new(|| re(r"^von (1[6-9]\d{2}|20\d{2})\b"));
static DIESES: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(dieses|dieser) (Gesetzes|Gesetzbuches|Gesetzbuchs|Verordnung|Buches|Abkommens|Vertrages|Übereinkommens|Anordnung|Bekanntmachung|Ordnung|Satzung|Staatsvertrages|Teils|Kapitels|Abschnitts|Unterabschnitts|Titels|Anhangs|Anlage|Vorschrift|Regelung)\b",
    )
});
static EU: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:des|der) ((?:Delegierten |Durchführungs)?(?:Verordnung|Richtlinie|Entscheidung|Beschlusses|Durchführungsverordnung|Empfehlung|Rahmenbeschlusses)\s*\((?:EU|EG|EWG|Euratom|EGKS|EU, Euratom)\)(?:\s*(?:Nr\.\s*)?\d+/\d+)?|Richtlinie \d+/\d+/(?:EG|EU|EWG)|Vertrages über die (?:Arbeitsweise der Europäischen Union|Europäische Union)|Charta der Grundrechte der Europäischen Union)",
    )
});
static EU_KUERZEL: LazyLock<Regex> = LazyLock::new(|| re(r"^(AEUV|EUV|DSGVO|EGV|EG-Vertrag)\b"));
static LAND: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^(?:des|der) (?:jeweiligen |zuständigen )?(?:Landes(?:rechts)?|Länder)\b")
});
static DES_DER: LazyLock<Regex> = LazyLock::new(|| re(r"^(des|der) "));
static EINSCHUB: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^,\s*(?:auch\s+)?in\s+Verbindung\s+mit\s+(?:Satz|Absatz|Nummer|Buchstabe)\s+[0-9]{1,3}[a-z]?(?:\s+(?:Satz|Nummer|Buchstabe)\s+[0-9a-z]{1,4})*\s*,",
    )
});
static KUERZEL: LazyLock<Regex> =
    LazyLock::new(|| re(r"^([A-ZÄÖÜ][A-Za-zÄÖÜäöüß0-9\-]{0,24}(?: [IVX]{1,4}\b| \d{1,2}\b)?)"));
static GESETZESNOMEN: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)(gesetz|gesetzes|gesetzbuch|gesetzbuches|gesetzbuchs|ordnung|verordnung|abkommens?|vertrag|vertrages|vertrags|übereinkommens?|statuts?|satzung|kodex|buches|buchs|protokolls?|vereinbarung|staatsvertrages|charta|tarifvertrages)\b",
    )
});
static ENTGEGEN: LazyLock<Regex> = LazyLock::new(|| re(r"entgegen(?: den| dem| der)?\s*$"));
static IM_SINNE: LazyLock<Regex> = LazyLock::new(|| re(r"im Sinne (?:des|der|von)\s*$"));
static NACH_SATZANFANG: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:^|[.;:] |\(\d{1,3}[a-z]?\) )Nach\s*$"));
static AUF_GRUND: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?:Auf Grund|Aufgrund|auf Grund|aufgrund)(?: des| der| von| den| dem)?\s*$")
});
static ERMAECHTIGUNG: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?:Rechtsverordnung(?:en)?|Verordnung(?:en)?)(?: nach| auf Grund| aufgrund)(?: den| dem| des)?\s*$",
    )
});
static NACH_ENDE: LazyLock<Regex> = LazyLock::new(|| re(r"\bnach(?: den| dem)?\s*$"));
static ERLASSENE_VO: LazyLock<Regex> = LazyLock::new(|| re(r"erlassene[n]? Rechtsverordnung"));
static ENTSPRECHEND: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^[^.;]{0,160}?\b(?:(?:gilt|gelten)(?: [a-zäöüß]+){0,2} entsprechend|(?:ist|sind) entsprechend anzuwenden|finden? entsprechende Anwendung|entsprechend anzuwenden)",
    )
});
static GEAHNDET: LazyLock<Regex> = LazyLock::new(|| re(r"^[^.;]{0,160}?\bgeahndet\b"));

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Ebene {
    Einheit,
    Absatz,
    Satz,
    Nummer,
    Buchstabe,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bezeichnung {
    /// No designation: the citing law itself.
    Implizit,
    /// "dieses Gesetzes", "dieser Verordnung", …
    Dieses(String),
    /// "des Waffengesetzes" — words after the article, as written.
    Name(String),
    /// "StGB", "AO", …
    Kuerzel(String),
    Eu(String),
    Land(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kontext {
    pub entgegen: bool,
    pub im_sinne: bool,
    pub nach_satzanfang: bool,
    pub auf_grund: bool,
    pub ermaechtigung: bool,
    pub entsprechend: bool,
    pub geahndet: bool,
}

/// A citation as written, before resolution against the registry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RohVerweis {
    pub einheit: String,
    pub pfad: Pfad,
    /// Byte range of the whole chain plus designation within the scanned text.
    pub start: usize,
    pub end: usize,
    pub fundtext: String,
    pub bezeichnung: Bezeichnung,
    pub ziel_ebene: ZielEbene,
    pub ziel_slug: Option<String>,
    pub zeitbindung: Zeitbindung,
    pub kontext: Kontext,
    /// Upper end of a "bis" range (only endpoints are checked).
    pub bereichsende: bool,
    /// The designation stands after a later unit of the same chain
    /// ("§ 284 Absatz 1 oder § 4a … des Aufenthaltsgesetzes").
    pub bezeichnung_uebertragen: bool,
}

#[derive(Debug, Clone, Default)]
struct Pos {
    unit_praefix: String,
    unit: String,
    absatz: Option<String>,
    satz: Option<String>,
    nummer: Option<String>,
    buchstabe: Option<String>,
    /// "Nummer 3 Satz 2": the sentence belongs to the number, continuing on the sentence level
    /// keeps the number.
    satz_unter_nummer: bool,
}

impl Pos {
    /// Level keyword directly after a value of the same reference ("Nummer 3 Satz 2").
    fn set_inner(&mut self, e: Ebene, v: String) {
        if e == Ebene::Satz && self.nummer.is_some() {
            self.satz = Some(v);
            self.satz_unter_nummer = true;
        } else {
            self.set(e, v);
        }
    }

    fn set(&mut self, e: Ebene, v: String) {
        match e {
            Ebene::Einheit => {
                self.unit = v;
                self.satz_unter_nummer = false;
                self.absatz = None;
                self.satz = None;
                self.nummer = None;
                self.buchstabe = None;
            }
            Ebene::Absatz => {
                self.absatz = Some(v);
                self.satz_unter_nummer = false;
                self.satz = None;
                self.nummer = None;
                self.buchstabe = None;
            }
            Ebene::Satz => {
                self.satz = Some(v);
                if !self.satz_unter_nummer {
                    self.nummer = None;
                    self.buchstabe = None;
                }
            }
            Ebene::Nummer => {
                if self.satz_unter_nummer {
                    self.satz = None;
                    self.satz_unter_nummer = false;
                }
                self.nummer = Some(v);
                self.buchstabe = None;
            }
            Ebene::Buchstabe => self.buchstabe = Some(v),
        }
    }

    fn einheit(&self) -> String {
        kanonisch_enbez(&format!("{} {}", self.unit_praefix, self.unit))
    }

    fn pfad(&self) -> Pfad {
        Pfad {
            absatz: self.absatz.clone(),
            satz_heuristik: self.satz.clone(),
            nummer: self.nummer.clone(),
            buchstabe: self.buchstabe.clone(),
        }
    }
}

fn level_of(word: &str) -> Ebene {
    match word {
        w if w.starts_with("Abs") => Ebene::Absatz,
        w if w.starts_with("Sät") || w.starts_with("Satz") => Ebene::Satz,
        w if w.starts_with("Nu") || w.starts_with("Nr") => Ebene::Nummer,
        _ => Ebene::Buchstabe,
    }
}

fn skip_ws(t: &str, mut p: usize) -> usize {
    while let Some(c) = t[p..].chars().next() {
        if c == ' ' {
            p += 1;
        } else {
            break;
        }
    }
    p
}

/// Parses a value (number, or letters on the letter level) at `p`.
fn value_at(t: &str, p: usize, e: Ebene) -> Option<(String, usize)> {
    let rest = &t[p..];
    let m = if e == Ebene::Buchstabe {
        LETTER.find(rest)?
    } else {
        NUM.find(rest)?
    };
    let end = p + m.end();
    // Must end on a word boundary.
    if t[end..]
        .chars()
        .next()
        .is_some_and(|c| c.is_alphanumeric() && c != 'ß')
    {
        return None;
    }
    let mut v = m.as_str().to_string();
    // Trailing "." of an enumeration ("Nr. 1.") is never part of the value.
    while v.ends_with('.') {
        v.pop();
    }
    Some((v, end))
}

struct Chain {
    refs: Vec<(Pos, bool)>,
    end: usize,
}

/// Parses a citation chain starting at a unit marker at byte `start`.
fn parse_chain(t: &str, start: usize) -> Option<Chain> {
    let m = UNIT.captures(&t[start..])?;
    let praefix = if m.get(1).is_some() { "§" } else { "Art." };
    let mut p = start + m.get(0).unwrap().end();
    let (v, np) = value_at(t, p, Ebene::Einheit)?;
    p = np;
    let mut cur = Pos {
        unit_praefix: praefix.to_string(),
        ..Default::default()
    };
    cur.set(Ebene::Einheit, v);
    let mut last = Ebene::Einheit;
    let mut refs: Vec<(Pos, bool)> = Vec::new();
    let mut bereich = false;
    loop {
        let q = skip_ws(t, p);
        // Deeper level keyword directly after a value.
        if let Some(lm) = LEVEL.captures(&t[q..]) {
            let e = level_of(&lm[1]);
            let vp = q + lm.get(0).unwrap().end();
            if let Some((v, np)) = value_at(t, vp, e) {
                cur.set_inner(e, v);
                last = e;
                p = np;
                continue;
            }
            break;
        }
        if let Some(sm) = SUBLEVEL.find(&t[q..]) {
            p = q + sm.end();
            continue;
        }
        // Separator followed by something that continues the chain.
        let Some(sep) = SEP.captures(&t[p..]) else {
            break;
        };
        let after = p + sep.get(0).unwrap().end();
        let is_bis = sep.get(1).is_some_and(|g| g.as_str() == "bis");
        let mut a = after;
        if let Some(am) = ARTIKEL_VOR_UNIT.find(&t[a..]) {
            // "oder den §§ 39a" → skip the article.
            let art_len = am.as_str().find(['§', 'A']).unwrap_or(0);
            a += art_len;
        }
        if let Some(um) = UNIT.captures(&t[a..]) {
            let vp = a + um.get(0).unwrap().end();
            if let Some((v, np)) = value_at(t, vp, Ebene::Einheit) {
                refs.push((cur.clone(), bereich));
                bereich = is_bis;
                cur = Pos {
                    unit_praefix: if um.get(1).is_some() { "§" } else { "Art." }.to_string(),
                    ..Default::default()
                };
                cur.set(Ebene::Einheit, v);
                last = Ebene::Einheit;
                p = np;
                continue;
            }
            break;
        }
        if let Some(lm) = LEVEL.captures(&t[a..]) {
            let e = level_of(&lm[1]);
            let vp = a + lm.get(0).unwrap().end();
            if let Some((v, np)) = value_at(t, vp, e) {
                refs.push((cur.clone(), bereich));
                bereich = is_bis;
                cur.set(e, v);
                last = e;
                p = np;
                continue;
            }
            break;
        }
        if let Some((v, np)) = value_at(t, a, last) {
            // A bare value continues on the last level ("Satz 1 oder 3", "Nummer 13, 14").
            // Guard against "§ 5 und 6 Monate": the next word must not be a plain noun.
            let tail = &t[skip_ws(t, np)..];
            let starts_noun = tail.chars().next().is_some_and(|c| c.is_uppercase())
                && !LEVEL.is_match(tail)
                && !SUBLEVEL.is_match(tail)
                && !DIESES.is_match(tail)
                && !KUERZEL.is_match(tail);
            if starts_noun && last == Ebene::Einheit {
                break;
            }
            refs.push((cur.clone(), bereich));
            bereich = is_bis;
            cur.set(last, v);
            p = np;
            continue;
        }
        break;
    }
    refs.push((cur, bereich));
    Some(Chain { refs, end: p })
}

/// Extracts all citations from a cleaned text. With a registry, designations are resolved
/// immediately (which also fixes where a designation ends).
pub fn extrahiere(text: &str, reg: Option<&GesetzRegistry>, citing_slug: &str) -> Vec<RohVerweis> {
    let t = text;
    let mut out = Vec::new();
    let mut p = 0;
    while p < t.len() {
        let Some(off) = t[p..].find(['§', 'A']) else {
            break;
        };
        let s = p + off;
        let at_word_start = s == 0 || t[..s].ends_with([' ', '(', '/', '„', '"']);
        let chain = if at_word_start && UNIT.is_match(&t[s..]) {
            parse_chain(t, s)
        } else {
            None
        };
        let Some(chain) = chain else {
            p = s + t[s..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
            continue;
        };
        let d = bezeichnung_nach(t, chain.end, reg, citing_slug);
        let vor = floor_boundary_slice(t, s, 80);
        let nach = &t[d.end..];
        let kontext = Kontext {
            entgegen: ENTGEGEN.is_match(vor),
            im_sinne: IM_SINNE.is_match(vor),
            nach_satzanfang: NACH_SATZANFANG.is_match(vor) || t[..s].trim_end() == "Nach",
            auf_grund: AUF_GRUND.is_match(vor),
            ermaechtigung: ERMAECHTIGUNG.is_match(vor)
                || (NACH_ENDE.is_match(vor)
                    && ERLASSENE_VO.is_match(&nach[..floor_char(nach, 300)])),
            entsprechend: ENTSPRECHEND.is_match(nach),
            geahndet: GEAHNDET.is_match(nach),
        };
        let fundtext = t[s..d.end].trim_end_matches([',', ' ']).to_string();
        let letzte = chain
            .refs
            .last()
            .map(|(p, _)| p.einheit())
            .unwrap_or_default();
        let bezeichnet = d.bezeichnung != Bezeichnung::Implizit;
        for (pos, bereichsende) in chain.refs {
            let bezeichnung_uebertragen = bezeichnet && pos.einheit() != letzte;
            out.push(RohVerweis {
                einheit: pos.einheit(),
                pfad: pos.pfad(),
                start: s,
                end: d.end,
                fundtext: fundtext.clone(),
                bezeichnung: d.bezeichnung.clone(),
                ziel_ebene: d.ebene,
                ziel_slug: d.slug.clone(),
                zeitbindung: d.zeitbindung.clone(),
                kontext: kontext.clone(),
                bereichsende,
                bezeichnung_uebertragen,
            });
        }
        p = d.end.max(s + 1);
        while !t.is_char_boundary(p) {
            p += 1;
        }
    }
    out
}

fn floor_char(s: &str, n: usize) -> usize {
    let mut n = n.min(s.len());
    while !s.is_char_boundary(n) {
        n -= 1;
    }
    n
}

fn floor_boundary_slice(t: &str, end: usize, back: usize) -> &str {
    let mut a = end.saturating_sub(back);
    while !t.is_char_boundary(a) {
        a += 1;
    }
    &t[a..end]
}

/// Lower-case words that may occur inside a law name ("Gesetz über die …", "zur …").
const NAMENSGLIED: &[&str] = &[
    "über",
    "zur",
    "zum",
    "für",
    "und",
    "des",
    "der",
    "die",
    "den",
    "dem",
    "das",
    "von",
    "vor",
    "gegen",
    "auf",
    "aus",
    "mit",
    "bei",
    "in",
    "an",
    "zu",
    "im",
    "am",
    "sowie",
    "eines",
    "einer",
    "einem",
    "nach",
    "durch",
    "betreffend",
    "bestimmter",
    "sonstiger",
];

struct Designation {
    bezeichnung: Bezeichnung,
    ebene: ZielEbene,
    slug: Option<String>,
    zeitbindung: Zeitbindung,
    end: usize,
}

fn fassung_at(t: &str, p: usize) -> Option<(Zeitbindung, usize)> {
    if let Some(m) = FASSUNG_DYNAMISCH.find(&t[p..]) {
        return Some((Zeitbindung::Dynamisch, p + m.end()));
    }
    let m = FASSUNG_STATISCH
        .captures(&t[p..])
        .or_else(|| FASSUNG_ANHANG.captures(&t[p..]))?;
    Some((
        Zeitbindung::Statisch(m[1].to_string()),
        p + m.get(0).unwrap().end(),
    ))
}

/// Designation and temporal binding right after a chain.
fn bezeichnung_nach(
    t: &str,
    chain_end: usize,
    reg: Option<&GesetzRegistry>,
    citing_slug: &str,
) -> Designation {
    let mut p = skip_ws(t, chain_end);
    let mut zeit = None;
    if let Some((z, e)) = fassung_at(t, p) {
        zeit = Some(z);
        p = skip_ws(t, e);
    }
    // ", auch in Verbindung mit Satz 2, des X-Gesetzes": the designation follows an aside.
    if let Some(m) = EINSCHUB.find(&t[p..]) {
        let q = skip_ws(t, p + m.end());
        if DES_DER.is_match(&t[q..]) || DIESES.is_match(&t[q..]) {
            p = q;
        }
    }
    // "§ 651w Absatz 3 Satz 4, des Bürgerlichen Gesetzbuchs" closes an aside: accept the
    // comma only when the name resolves.
    if t[p..].starts_with(',') {
        let q = skip_ws(t, p + 1);
        if let Some(m) = DES_DER.find(&t[q..])
            && reg
                .and_then(|r| r.resolve_name_prefix(&t[q + m.end()..], citing_slug))
                .is_some()
        {
            p = q;
        }
    }
    let rest = &t[p..];
    let implizit = |zeit: Option<Zeitbindung>, end: usize| Designation {
        bezeichnung: Bezeichnung::Implizit,
        ebene: ZielEbene::Intern,
        slug: Some(citing_slug.to_string()),
        zeitbindung: zeit.unwrap_or(Zeitbindung::Dynamisch),
        end,
    };
    let fallback_end = if zeit.is_some() { p } else { chain_end };
    let (bezeichnung, ebene, slug, mut end) = if let Some(m) = DIESES.find(rest) {
        let b = Bezeichnung::Dieses(m.as_str().to_string());
        (
            b,
            ZielEbene::Intern,
            Some(citing_slug.to_string()),
            p + m.end(),
        )
    } else if let Some(m) = EU.captures(rest) {
        let b = Bezeichnung::Eu(m[1].to_string());
        (b, ZielEbene::Eu, None, p + m.get(0).unwrap().end())
    } else if let Some(m) = EU_KUERZEL.find(rest) {
        (
            Bezeichnung::Eu(m.as_str().to_string()),
            ZielEbene::Eu,
            None,
            p + m.end(),
        )
    } else if let Some(m) = LAND.find(rest) {
        (
            Bezeichnung::Land(m.as_str().to_string()),
            ZielEbene::Land,
            None,
            p + m.end(),
        )
    } else if let Some(m) = DES_DER.find(rest) {
        let ws = p + m.end();
        match reg.and_then(|r| r.resolve_name_prefix(&t[ws..], citing_slug)) {
            Some((slug, len)) => {
                let b = Bezeichnung::Name(t[ws..ws + len].to_string());
                let ebene = if slug == citing_slug {
                    ZielEbene::Intern
                } else {
                    ZielEbene::ExternBund
                };
                (b, ebene, Some(slug), ws + len)
            }
            None => {
                let phrase = name_phrase(t, ws);
                if !phrase.is_empty() && GESETZESNOMEN.is_match(&phrase) {
                    let len = phrase.len();
                    (
                        Bezeichnung::Name(phrase),
                        ZielEbene::Unbekannt,
                        None,
                        ws + len,
                    )
                } else {
                    return implizit(zeit, fallback_end);
                }
            }
        }
    } else if let Some(m) = KUERZEL.find(rest) {
        let k = m.as_str();
        let kurz = k.split(' ').next().unwrap_or(k);
        let resolved = reg.and_then(|r| {
            r.resolve_kuerzel(k)
                .map(|s| (s, k.len()))
                .or_else(|| r.resolve_kuerzel(kurz).map(|s| (s, kurz.len())))
        });
        match resolved {
            Some((slug, len)) => {
                let ebene = if slug == citing_slug {
                    ZielEbene::Intern
                } else {
                    ZielEbene::ExternBund
                };
                (
                    Bezeichnung::Kuerzel(t[p..p + len].to_string()),
                    ebene,
                    Some(slug),
                    p + len,
                )
            }
            None => {
                let binnen_gross = kurz.chars().skip(1).any(|c| c.is_uppercase());
                let plausibel =
                    kurz.len() >= 2 && (binnen_gross || kurz.ends_with('G') || kurz.ends_with('V'));
                if plausibel {
                    let b = Bezeichnung::Kuerzel(kurz.to_string());
                    (b, ZielEbene::Unbekannt, None, p + kurz.len())
                } else {
                    return implizit(zeit, fallback_end);
                }
            }
        }
    } else {
        return implizit(zeit, fallback_end);
    };
    if zeit.is_none() {
        let q = skip_ws(t, end);
        let statisch = |m: &regex::Captures| {
            (
                Zeitbindung::Statisch(m[0].to_string()),
                q + m.get(0).unwrap().end(),
            )
        };
        if let Some((z, e)) = fassung_at(t, q) {
            zeit = Some(z);
            end = e;
        } else if let Some(m) = VOM_DATUM.captures(&t[q..]) {
            if anderes_jahr(reg, slug.as_deref(), &m[1]) == Some(true) {
                let (z, e) = statisch(&m);
                zeit = Some(z);
                end = e;
            } else {
                zeit = Some(Zeitbindung::Unbekannt);
            }
        } else if let Some(m) = VON_JAHR.captures(&t[q..]) {
            match anderes_jahr(reg, slug.as_deref(), &m[1]) {
                Some(true) => {
                    let (z, e) = statisch(&m);
                    zeit = Some(z);
                    end = e;
                }
                // The Ausfertigung year only identifies the law.
                Some(false) => {}
                None => zeit = Some(Zeitbindung::Unbekannt),
            }
        }
    }
    let zeitbindung = zeit.unwrap_or(match ebene {
        ZielEbene::Eu | ZielEbene::Land => Zeitbindung::Unbekannt,
        _ => Zeitbindung::Dynamisch,
    });
    Designation {
        bezeichnung,
        ebene,
        slug,
        zeitbindung,
        end,
    }
}

/// Whether a cited year names an edition other than the resolved law's Ausfertigung
/// ("Waffengesetz von 1972" while the corpus holds the WaffG of 2002); `None` when the
/// registry cannot date the law.
fn anderes_jahr(reg: Option<&GesetzRegistry>, slug: Option<&str>, jahr: &str) -> Option<bool> {
    let bekannt = reg?.slugs.get(slug?)?.ausfertigung_jahr.as_deref()?;
    Some(bekannt != jahr)
}

/// A short unresolved law name: capitalised words joined by name glue words.
fn name_phrase(t: &str, start: usize) -> String {
    let rest = &t[start..];
    let mut end = 0;
    let mut n = 0;
    for (i, w) in split_words(rest) {
        let bare = w.trim_end_matches([',', ';', ':', ')', '.']);
        let gross = bare.chars().next().is_some_and(|c| c.is_uppercase());
        if !gross && !(n > 0 && NAMENSGLIED.contains(&bare)) {
            break;
        }
        if w.starts_with('(') {
            break;
        }
        n += 1;
        if gross {
            end = i + bare.len();
        }
        if bare.len() != w.len() || n >= 12 {
            break;
        }
    }
    rest[..end].to_string()
}

fn split_words(s: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut i = 0;
    std::iter::from_fn(move || {
        while s[i..].starts_with(' ') {
            i += 1;
        }
        if i >= s.len() {
            return None;
        }
        let start = i;
        let len = s[i..].find(' ').unwrap_or(s.len() - i);
        i += len;
        Some((start, &s[start..start + len]))
    })
}

// ---------------------------------------------------------------------------------------------
// Gesetz-Registry
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GesetzRegistry {
    pub namen: HashMap<String, Vec<String>>,
    pub kuerzel: HashMap<String, Vec<String>>,
    /// Names only valid inside the Sozialgesetzbuch ("des Zehnten Buches").
    pub sgb_intern: HashMap<String, String>,
    pub slugs: BTreeMap<String, SlugInfo>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SlugInfo {
    pub bjnr_doknr: Option<String>,
    pub jurabk: Option<String>,
    pub titel: Option<String>,
    /// Year of the Ausfertigung (`ausfertigung-datum`), used to recognise historical editions.
    #[serde(default)]
    pub ausfertigung_jahr: Option<String>,
}

pub fn norm_key(s: &str) -> String {
    clean_ws(&s.replace(['–', '‑', '—'], "-"))
        .trim_end_matches([',', ';', ':', '.', ')', '*', ' '])
        .to_lowercase()
}

const GENERISCH: &[&str] = &[
    "gesetz",
    "gesetzes",
    "gesetzs",
    "verordnung",
    "ordnung",
    "bekanntmachung",
    "vertrag",
    "abkommen",
    "abkommens",
    "buch",
    "buches",
];

static KLAMMER: LazyLock<Regex> = LazyLock::new(|| re(r"\(([^()]{3,120})\)"));
static SGB_SLUG: LazyLock<Regex> = LazyLock::new(|| re(r"^sgb_(\d{1,2})$"));

const ORDINAL: &[&str] = &[
    "",
    "Erstes",
    "Zweites",
    "Drittes",
    "Viertes",
    "Fünftes",
    "Sechstes",
    "Siebtes",
    "Achtes",
    "Neuntes",
    "Zehntes",
    "Elftes",
    "Zwölftes",
    "Dreizehntes",
    "Vierzehntes",
];
const ROEMISCH: &[&str] = &[
    "", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "XIII", "XIV",
];

/// Genitive forms of a law name ("Waffengesetz" → "Waffengesetzes", "Allgemeine X-Verordnung" →
/// "Allgemeinen X-Verordnung", "Erstes Gesetz zur …" → "Ersten Gesetzes zur …").
pub fn genitiv_varianten(name: &str) -> Vec<String> {
    let words: Vec<&str> = name.split(' ').filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        return Vec::new();
    }
    let nomen = |w: &str| -> Vec<String> {
        let mut v = vec![w.to_string()];
        if !w.ends_with('s') && !w.ends_with("ung") && !w.ends_with('e') {
            v.push(format!("{w}es"));
            v.push(format!("{w}s"));
        }
        v
    };
    let adjektiv = |w: &str| -> Option<String> {
        if w.ends_with("es") || w.ends_with("er") {
            Some(format!("{}en", &w[..w.len() - 2]))
        } else if w.ends_with('e') {
            Some(format!("{w}n"))
        } else {
            None
        }
    };
    let mut out = Vec::new();
    // Head noun at the end ("Artikel 10-Gesetz" → "Artikel 10-Gesetzes").
    if words.len() > 1 {
        let last = words[words.len() - 1];
        let l = last.to_lowercase();
        if l.ends_with("gesetz") || l.ends_with("buch") {
            let head = words[..words.len() - 1].join(" ");
            for v in nomen(last).into_iter().skip(1) {
                out.push(format!("{head} {v}"));
            }
        }
    }
    let rest = |i: usize| words[i..].join(" ");
    for v0 in nomen(words[0]) {
        out.push(if words.len() > 1 {
            format!("{v0} {}", rest(1))
        } else {
            v0
        });
    }
    let first_is_adj = words[0].chars().next().is_some_and(|c| c.is_uppercase())
        && adjektiv(words[0]).is_some()
        && words.len() > 1;
    if first_is_adj {
        let a = adjektiv(words[0]).unwrap();
        for v1 in nomen(words[1]) {
            let tail = if words.len() > 2 {
                format!(" {}", rest(2))
            } else {
                String::new()
            };
            out.push(format!("{a} {v1}{tail}"));
        }
    }
    out
}

impl GesetzRegistry {
    fn add_name(&mut self, name: &str, slug: &str) {
        let name = clean_ws(name);
        let name = name.trim_end_matches(['*', ')', ' ']).trim();
        if name.len() < 4 {
            return;
        }
        for v in genitiv_varianten(name) {
            let k = norm_key(&v);
            if k.len() < 5 || GENERISCH.contains(&k.as_str()) {
                continue;
            }
            let e = self.namen.entry(k).or_default();
            if !e.iter().any(|s| s == slug) {
                e.push(slug.to_string());
            }
        }
    }

    fn add_kuerzel(&mut self, k: &str, slug: &str) {
        let k = clean_ws(k);
        if k.len() < 2 {
            return;
        }
        let e = self.kuerzel.entry(k).or_default();
        if !e.iter().any(|s| s == slug) {
            e.push(slug.to_string());
        }
    }

    fn add_titel(&mut self, titel: &str, slug: &str) {
        let t = clean_ws(titel);
        let haupt = t.split(" (").next().unwrap_or(&t);
        let haupt = haupt.split(" - ").next().unwrap_or(haupt);
        self.add_name(haupt, slug);
        for c in KLAMMER.captures_iter(&t) {
            let inner = c[1].trim();
            if inner.split(' ').count() >= 1 && GESETZESNOMEN.is_match(inner) {
                let name = inner.split(" - ").next().unwrap_or(inner);
                self.add_name(name, slug);
                if let Some((_, k)) = inner.rsplit_once(" - ") {
                    self.add_kuerzel(k.trim(), slug);
                }
            }
        }
    }

    pub fn add_index(&mut self, idx: &NormIndex) {
        let slug = idx.gii_slug.as_str();
        let info = self.slugs.entry(slug.to_string()).or_default();
        info.bjnr_doknr = Some(idx.bjnr_doknr.clone());
        info.jurabk = Some(idx.jurabk.clone());
        info.ausfertigung_jahr = idx
            .ausfertigung_datum
            .as_deref()
            .and_then(|d| d.get(..4))
            .filter(|j| j.chars().all(|c| c.is_ascii_digit()))
            .map(str::to_string);
        if let Some(k) = &idx.kurzue {
            self.add_titel(k, slug);
        }
        if let Some(l) = &idx.langue {
            self.add_titel(l, slug);
        }
        if let Some(a) = &idx.amtabk {
            self.add_kuerzel(a, slug);
        }
        self.add_kuerzel(&idx.jurabk, slug);
        if let Some((ohne_jahr, jahr)) = idx.jurabk.rsplit_once(' ')
            && jahr.len() == 4
            && jahr.chars().all(|c| c.is_ascii_digit())
        {
            self.add_kuerzel(ohne_jahr, slug);
        }
        if let Some(m) = SGB_SLUG.captures(slug) {
            let n: usize = m[1].parse().unwrap_or(0);
            if (1..ORDINAL.len()).contains(&n) {
                let ord = ORDINAL[n];
                let genitiv = format!("{}en", &ord[..ord.len() - 2]);
                for name in [
                    format!("{ord} Buch Sozialgesetzbuch"),
                    format!("{genitiv} Buches Sozialgesetzbuch"),
                    format!("{genitiv} Buchs Sozialgesetzbuch"),
                ] {
                    let e = self.namen.entry(norm_key(&name)).or_default();
                    if !e.iter().any(|s| s == slug) {
                        e.push(slug.to_string());
                    }
                }
                self.sgb_intern
                    .insert(norm_key(&format!("{genitiv} Buches")), slug.to_string());
                self.sgb_intern
                    .insert(norm_key(&format!("{genitiv} Buchs")), slug.to_string());
                self.add_kuerzel(&format!("SGB {}", ROEMISCH[n]), slug);
                self.add_kuerzel(&format!("SGB {n}"), slug);
            }
        }
    }

    /// Adds names from `gii-toc.xml` (title → slug), covering laws not (yet) downloaded.
    pub fn add_toc(&mut self, toc_xml: &str) {
        static ITEM: LazyLock<Regex> = LazyLock::new(|| {
            re(r"(?s)<item>\s*<title>(.*?)</title>\s*<link>[^<]*/([^/<]+)/xml\.zip</link>")
        });
        for c in ITEM.captures_iter(toc_xml) {
            let titel = c[1]
                .replace("&quot;", "\"")
                .replace("&amp;", "&")
                .replace("&apos;", "'");
            let slug = c[2].to_string();
            self.slugs.entry(slug.clone()).or_default().titel = Some(titel.clone());
            self.add_titel(&titel, &slug);
        }
    }

    /// Longest registry name that is a word prefix of `text`; returns slug and matched length.
    /// Ambiguous names resolve to nothing.
    pub fn resolve_name_prefix(&self, text: &str, citing_slug: &str) -> Option<(String, usize)> {
        let words: Vec<(usize, &str)> = split_words(text).take(25).collect();
        for k in (1..=words.len()).rev() {
            let (start, w) = words[k - 1];
            let bare = w.trim_end_matches([',', ';', ':', ')', '.']);
            let end = start + bare.len();
            let key = norm_key(&text[..end]);
            if let Some(slugs) = self.namen.get(&key) {
                return (slugs.len() == 1).then(|| (slugs[0].clone(), end));
            }
            if citing_slug.starts_with("sgb_")
                && let Some(s) = self.sgb_intern.get(&key)
            {
                return Some((s.clone(), end));
            }
        }
        None
    }

    /// Every name key (lowercase, incl. SGB-internal names) and abbreviation that resolves to
    /// `slug`. A citation of `slug` from another law always contains one of them, so a text
    /// without any is skipped safely by a prefilter.
    pub fn nadeln(&self, slug: &str) -> (Vec<String>, Vec<String>) {
        let eindeutig = |v: &Vec<String>| v.len() == 1 && v[0] == slug;
        let mut namen: Vec<String> = self
            .namen
            .iter()
            .filter(|(_, v)| eindeutig(v))
            .map(|(k, _)| k.clone())
            .chain(
                self.sgb_intern
                    .iter()
                    .filter(|(_, v)| *v == slug)
                    .map(|(k, _)| k.clone()),
            )
            .collect();
        let mut kuerzel: Vec<String> = self
            .kuerzel
            .iter()
            .filter(|(_, v)| eindeutig(v))
            .map(|(k, _)| k.clone())
            .collect();
        namen.sort();
        kuerzel.sort();
        (namen, kuerzel)
    }

    pub fn resolve_kuerzel(&self, k: &str) -> Option<String> {
        let slugs = self.kuerzel.get(k)?;
        (slugs.len() == 1).then(|| slugs[0].clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(t: &str) -> Vec<(String, Pfad, Bezeichnung)> {
        extrahiere(t, None, "x")
            .into_iter()
            .map(|r| (r.einheit, r.pfad, r.bezeichnung))
            .collect()
    }

    fn p(a: Option<&str>, s: Option<&str>, n: Option<&str>, b: Option<&str>) -> Pfad {
        Pfad {
            absatz: a.map(Into::into),
            satz_heuristik: s.map(Into::into),
            nummer: n.map(Into::into),
            buchstabe: b.map(Into::into),
        }
    }

    #[test]
    fn simple_and_designated() {
        let r =
            one("Ordnungswidrig im Sinne des § 53 Abs. 1 Nr. 23 des Waffengesetzes handelt, wer");
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].0, "§ 53");
        assert_eq!(r[0].1, p(Some("1"), None, Some("23"), None));
        assert_eq!(r[0].2, Bezeichnung::Name("Waffengesetzes".into()));
        let all = extrahiere(
            "Ordnungswidrig im Sinne des § 53 Abs. 1 Nr. 23 des Waffengesetzes handelt",
            None,
            "x",
        );
        assert!(all[0].kontext.im_sinne);
    }

    #[test]
    fn continuation_lists() {
        let r = one(
            "entgegen § 10 Abs. 2 Satz 1 oder 3, § 22 Abs. 2 Satz 1 oder 3 oder Abs. 3 Satz 3 oder § 25a Absatz 1 Satz 2 eine Anzeige",
        );
        let got: Vec<(String, Pfad)> = r.into_iter().map(|x| (x.0, x.1)).collect();
        assert_eq!(
            got,
            vec![
                ("§ 10".into(), p(Some("2"), Some("1"), None, None)),
                ("§ 10".into(), p(Some("2"), Some("3"), None, None)),
                ("§ 22".into(), p(Some("2"), Some("1"), None, None)),
                ("§ 22".into(), p(Some("2"), Some("3"), None, None)),
                ("§ 22".into(), p(Some("3"), Some("3"), None, None)),
                ("§ 25a".into(), p(Some("1"), Some("2"), None, None)),
            ]
        );
        let r = one(
            "einer Rechtsverordnung nach § 15a Absatz 4, § 27 Absatz 7 Satz 2, § 36 Absatz 5, den §§ 39a, 39c Absatz 1 oder 2 Satz 1, § 42 Absatz 5 Satz 1 oder § 47 oder einer",
        );
        let e: Vec<String> = r
            .iter()
            .map(|x| format!("{}{}", x.0, x.1.anzeige()))
            .collect();
        assert_eq!(
            e,
            vec![
                "§ 15a Abs. 4",
                "§ 27 Abs. 7 Satz 2",
                "§ 36 Abs. 5",
                "§ 39a",
                "§ 39c Abs. 1",
                "§ 39c Abs. 2 Satz 1",
                "§ 42 Abs. 5 Satz 1",
                "§ 47"
            ]
        );
        let r = one(
            "nach § 47 Absatz 1 Nummer 3 Satz 2, Absatz 2 Nummer 3 Satz 2 oder Absatz 4 Nummer 2 Satz 2 eine Angabe",
        );
        let e: Vec<String> = r
            .iter()
            .map(|x| format!("{}{}", x.0, x.1.anzeige()))
            .collect();
        assert_eq!(
            e,
            vec![
                "§ 47 Abs. 1 Satz 2 Nr. 3",
                "§ 47 Abs. 2 Satz 2 Nr. 3",
                "§ 47 Abs. 4 Satz 2 Nr. 2"
            ]
        );
    }

    #[test]
    fn letters_ranges_and_abbreviations() {
        let r = one("im Sinne des § 18 Abs. 1 Nr. 3 Buchstabe a des Tierschutzgesetzes handelt");
        assert_eq!(r[0].1, p(Some("1"), None, Some("3"), Some("a")));
        let r = extrahiere(
            "Verpflichtete nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes",
            None,
            "x",
        );
        assert_eq!(r.len(), 2);
        assert_eq!(r[1].pfad.nummer.as_deref(), Some("16"));
        assert!(r[1].bereichsende);
        let r = one("eine Straftat nach § 261 StGB begeht");
        assert_eq!(r[0].2, Bezeichnung::Kuerzel("StGB".into()));
        let r = one("nach Artikel 4 Absatz 1 der Verordnung (EU) 2019/1148 des Europäischen");
        assert_eq!(r[0].0, "Art. 4");
        assert!(matches!(r[0].2, Bezeichnung::Eu(_)));
        let r = one("entgegen § 12 Abs. 2 Satz 2 eine Schießstätte betreibt");
        assert_eq!(r[0].2, Bezeichnung::Implizit);
        let r = one("nach § 4 Absatz 1 dieser Verordnung");
        assert!(matches!(r[0].2, Bezeichnung::Dieses(_)));
    }

    #[test]
    fn temporal_binding_and_function_context() {
        let r = extrahiere(
            "§ 3 Absatz 2 in der bis zum 31. Dezember 2019 geltenden Fassung ist weiter anzuwenden",
            None,
            "x",
        );
        assert!(matches!(r[0].zeitbindung, Zeitbindung::Statisch(_)));
        let r = extrahiere(
            "§ 5 des Waffengesetzes in der jeweils geltenden Fassung",
            None,
            "x",
        );
        assert_eq!(r[0].zeitbindung, Zeitbindung::Dynamisch);
        let r = extrahiere(
            "§ 45 Absatz 3 und 4 des Geldwäschegesetzes gilt entsprechend.",
            None,
            "x",
        );
        assert!(r.iter().all(|x| x.kontext.entsprechend));
        let r = extrahiere(
            "Auf Grund des § 6 Abs. 4 und § 47 des Waffengesetzes vom 11. Oktober 2002 (BGBl. I S. 3970) verordnet",
            None,
            "x",
        );
        assert!(r[0].kontext.auf_grund);
        assert_eq!(r[1].zeitbindung, Zeitbindung::Unbekannt);
        let r = extrahiere(
            "(1) Nach § 48 Absatz 1 Nummer 2 des Weingesetzes wird bestraft, wer",
            None,
            "x",
        );
        assert!(r[0].kontext.nach_satzanfang);
        let r = extrahiere(
            "einer nach § 2a oder § 9 Absatz 2 erlassenen Rechtsverordnung zuwiderhandelt",
            None,
            "x",
        );
        assert!(r.iter().all(|x| x.kontext.ermaechtigung));
        let r = extrahiere(
            "1. entgegen § 7 Abs. 1 Satz 2 oder § 22 Abs. 1 Satz 3 eine Schießübung",
            None,
            "x",
        );
        assert!(r.iter().all(|x| x.kontext.entgegen));
    }

    #[test]
    fn asides_and_carried_designations() {
        let mut reg = GesetzRegistry::default();
        reg.add_toc(r#"<items><item><title>Mindestlohngesetz</title><link>http://www.gesetze-im-internet.de/milog/xml.zip</link></item><item><title>Bürgerliches Gesetzbuch</title><link>http://www.gesetze-im-internet.de/bgb/xml.zip</link></item><item><title>Aufenthaltsgesetz</title><link>http://www.gesetze-im-internet.de/aufenthg_2004/xml.zip</link></item><item><title>Artikel 10-Gesetz</title><link>http://www.gesetze-im-internet.de/g10_2001/xml.zip</link></item></items>"#);
        let slug_von = |t: &str, e: &str| {
            extrahiere(t, Some(&reg), "x")
                .into_iter()
                .find(|r| r.einheit == e)
                .map(|r| (r.ziel_slug, r.bezeichnung_uebertragen))
        };
        // ", auch in Verbindung mit Satz 2," between citation and designation.
        let t = "entgegen § 6 in Verbindung mit § 17 Absatz 1 Satz 1, auch in Verbindung mit Satz 2, des Mindestlohngesetzes eine Aufzeichnung";
        assert_eq!(slug_von(t, "§ 17"), Some((Some("milog".into()), false)));
        assert_eq!(slug_von(t, "§ 6"), Some((Some("x".into()), false)));
        // Comma closing an aside before a resolvable designation.
        let t = "auch in Verbindung mit § 651u Absatz 1 Satz 1 oder § 651w Absatz 3 Satz 4, des Bürgerlichen Gesetzbuchs eine Zahlung";
        assert_eq!(slug_von(t, "§ 651w"), Some((Some("bgb".into()), false)));
        assert_eq!(slug_von(t, "§ 651u"), Some((Some("bgb".into()), true)));
        // An unresolvable phrase after a comma stays implicit.
        assert_eq!(
            slug_von("nach § 5, des Weiteren", "§ 5"),
            Some((Some("x".into()), false))
        );
        // Designation carried back over the chain is flagged.
        let t = "entgegen § 284 Absatz 1 oder § 4a Absatz 5 Satz 1 oder 2 des Aufenthaltsgesetzes";
        assert_eq!(
            slug_von(t, "§ 284"),
            Some((Some("aufenthg_2004".into()), true))
        );
        assert_eq!(
            slug_von(t, "§ 4a"),
            Some((Some("aufenthg_2004".into()), false))
        );
        // Head noun at the end of the name.
        let t = "§ 2 Absatz 1a Satz 1 Nummer 2 des Artikel 10-Gesetzes";
        assert_eq!(slug_von(t, "§ 2"), Some((Some("g10_2001".into()), false)));
    }

    #[test]
    fn registry_genitive_and_resolution() {
        let v = genitiv_varianten("Waffengesetz");
        assert!(v.contains(&"Waffengesetzes".to_string()));
        let v = genitiv_varianten("Allgemeine Waffengesetz-Verordnung");
        assert!(v.contains(&"Allgemeinen Waffengesetz-Verordnung".to_string()));
        let v = genitiv_varianten("Gesetz über Ordnungswidrigkeiten");
        assert!(v.contains(&"Gesetzes über Ordnungswidrigkeiten".to_string()));
        let mut reg = GesetzRegistry::default();
        reg.add_toc(r#"<items><item><title>Waffengesetz</title><link>http://www.gesetze-im-internet.de/waffg_2002/xml.zip</link></item><item><title>Abgabenordnung</title><link>http://www.gesetze-im-internet.de/ao_1977/xml.zip</link></item><item><title>Gesetz über Ordnungswidrigkeiten</title><link>http://www.gesetze-im-internet.de/owig_1968/xml.zip</link></item></items>"#);
        let r = extrahiere(
            "Ordnungswidrig im Sinne des § 53 Abs. 1 Nr. 23 des Waffengesetzes handelt, wer",
            Some(&reg),
            "awaffv",
        );
        assert_eq!(r[0].ziel_ebene, ZielEbene::ExternBund);
        assert_eq!(r[0].ziel_slug.as_deref(), Some("waffg_2002"));
        assert_eq!(r[0].fundtext, "§ 53 Abs. 1 Nr. 23 des Waffengesetzes");
        let r = extrahiere(
            "§ 381 Abs. 1 Nr. 1 der Abgabenordnung",
            Some(&reg),
            "ao_1977",
        );
        assert_eq!(r[0].ziel_ebene, ZielEbene::Intern);
        let r = extrahiere(
            "§ 17 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987",
            Some(&reg),
            "x",
        );
        assert_eq!(r[0].ziel_slug.as_deref(), Some("owig_1968"));
        assert!(matches!(r[0].zeitbindung, Zeitbindung::Statisch(_)));
        let r = extrahiere("§ 4 des Unbekanntengesetzes", Some(&reg), "x");
        assert_eq!(r[0].ziel_ebene, ZielEbene::Unbekannt);
        assert_eq!(r[0].ziel_slug, None);
    }

    #[test]
    fn historical_editions_pin_a_static_binding() {
        let mut reg = GesetzRegistry::default();
        reg.add_toc(r#"<items><item><title>Waffengesetz</title><link>http://www.gesetze-im-internet.de/waffg_2002/xml.zip</link></item><item><title>Gesetz über Ordnungswidrigkeiten</title><link>http://www.gesetze-im-internet.de/owig_1968/xml.zip</link></item></items>"#);
        reg.slugs.get_mut("waffg_2002").unwrap().ausfertigung_jahr = Some("2002".into());
        let eins = |t: &str| extrahiere(t, Some(&reg), "krwaffkontrg").remove(0);
        // KrWaffKontrG § 22a Abs. 1 Nr. 3: the WaffG of 1972 is not the WaffG of 2002.
        let r = eins(
            "Inhaber einer Waffenbesitzkarte für Kriegswaffen gemäß § 59 Absatz 4 des Waffengesetzes von 1972 im Rahmen von Umzugshandlungen",
        );
        assert_eq!(r.ziel_slug.as_deref(), Some("waffg_2002"));
        assert_eq!(r.zeitbindung, Zeitbindung::Statisch("von 1972".into()));
        assert_eq!(r.fundtext, "§ 59 Absatz 4 des Waffengesetzes von 1972");
        let r = eins("§ 6 des Waffengesetzes vom 19. September 1972 (BGBl. I S. 1797)");
        assert_eq!(
            r.zeitbindung,
            Zeitbindung::Statisch("vom 19. September 1972".into())
        );
        let r = eins(
            "§ 5 des Waffengesetzes in der Fassung der Bekanntmachung vom 8. März 1976 (BGBl. I S. 432)",
        );
        assert!(matches!(r.zeitbindung, Zeitbindung::Statisch(_)));
        // The Ausfertigung year only identifies the law.
        assert_eq!(
            eins("§ 59 des Waffengesetzes von 2002 gilt").zeitbindung,
            Zeitbindung::Dynamisch
        );
        assert_eq!(
            eins("§ 6 des Waffengesetzes vom 11. Oktober 2002").zeitbindung,
            Zeitbindung::Unbekannt
        );
        // Undatable law: a cited year never resolves dynamically.
        assert_eq!(
            eins("§ 17 des Gesetzes über Ordnungswidrigkeiten von 1968").zeitbindung,
            Zeitbindung::Unbekannt
        );
    }

    #[test]
    fn annex_versions_of_a_deviation_ordinance_are_static() {
        let mut reg = GesetzRegistry::default();
        reg.add_toc(r#"<items><item><title>Binnenschifffahrtsstraßen-Ordnung</title><link>http://www.gesetze-im-internet.de/binschstro_2012/xml.zip</link></item></items>"#);
        let eins = |t: &str| extrahiere(t, Some(&reg), "binschstro2012abwv_6").remove(0);
        // 6. BinSchStrOAbweichV § 3 Nr. 2 Buchst. e (Astra, Runde 2).
        let r = eins(
            "entgegen § 1.28 Nummer 5 der Binnenschifffahrtsstraßen-Ordnung in der Fassung der Nummer II.2 des Anhangs zu dieser Verordnung in dem dort genannten Fall Bilder nicht aufzeichnet",
        );
        assert_eq!(r.ziel_slug.as_deref(), Some("binschstro_2012"));
        assert_eq!(
            r.zeitbindung,
            Zeitbindung::Statisch(
                "in der Fassung der Nummer II.2 des Anhangs zu dieser Verordnung".into()
            )
        );
        for t in [
            "§ 1.03 der Binnenschifffahrtsstraßen-Ordnung in der Fassung der Anlage 2 zu dieser Verordnung",
            "§ 1.03 der Binnenschifffahrtsstraßen-Ordnung in der sich aus dem Anhang ergebenden Fassung",
            "§ 1.03 der Binnenschifffahrtsstraßen-Ordnung nach Nummer II.2 des Anhangs zu dieser Verordnung",
        ] {
            assert!(
                matches!(eins(t).zeitbindung, Zeitbindung::Statisch(_)),
                "{t}"
            );
        }
        // Without the annex clause the base ordinance is cited dynamically.
        assert_eq!(
            eins("§ 1.28 der Binnenschifffahrtsstraßen-Ordnung nicht beachtet").zeitbindung,
            Zeitbindung::Dynamisch
        );
    }
}
