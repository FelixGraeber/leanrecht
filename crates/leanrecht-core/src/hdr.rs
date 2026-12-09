//! HdR-Änderungsbefehl-Compiler.
//!
//! Compiles the prose of an Artikelgesetz (amendment grammar of the BMJ *Handbuch der
//! Rechtsförmlichkeit*, 3rd and 4th edition) deterministically into an [`Aenderungsgesetz`]:
//!
//! * Article headers ("Artikel 10" / "Änderung der Abgabenordnung") resolve their target law
//!   through the corpus [`GesetzRegistry`]; the Eingangssatz is the fallback.
//! * Nested command lists (Nummer → Buchstabe → Doppelbuchstabe) inherit their location
//!   context ("§ 8 wird wie folgt geändert: a) Absatz 2 …: aa) In Nummer 3 …").
//! * The Inkrafttretensvorschrift yields fixed, promulgation-relative and event-dependent dates.
//!
//! A command outside the supported grammar becomes [`PatchOp::NichtUnterstuetzt`] with its raw
//! text and the reason; nothing is ever skipped silently.

use crate::citations::GesetzRegistry;
use crate::gii::{clean_ws, sha256_hex};
use crate::patch::{
    Aenderungsartikel, Aenderungsgesetz, FixtureQuelle, Inkrafttreten, InkrafttretensAbsatz,
    Inkrafttretensvorschrift, PatchOp,
};
use anyhow::{Context, Result};
use regex::Regex;
use serde::Serialize;
use std::collections::BTreeSet;
use std::sync::LazyLock;

fn re(p: &str) -> Regex {
    Regex::new(p).unwrap()
}

const AUSLASSUNG: &str = "[…]";
/// The promulgation-relative Stichtag every CI run applies first.
pub const VERKUENDUNG: &str = "Tag nach der Verkündung";
const MONATE: &str =
    "Januar|Februar|März|April|Mai|Juni|Juli|August|September|Oktober|November|Dezember";

static DRUCKSACHE_KOPF: LazyLock<Regex> = LazyLock::new(|| re(r"^Drucksache \d+/\d+$"));
static SEITENZAHL: LazyLock<Regex> = LazyLock::new(|| re(r"^–\s*(\d+)\s*–$"));
static ARTIKEL_KOPF: LazyLock<Regex> = LazyLock::new(|| re(r"^Artikel (\d+[a-z]?)$"));
static NUMMER_LABEL: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(\d{1,3})([a-z]{0,2})\.(?:\s+(.*))?$"));
static BUCHST_LABEL: LazyLock<Regex> = LazyLock::new(|| re(r"^([a-z]{1,3})\)(?:\s+(.*))?$"));
static ABSATZ_LABEL: LazyLock<Regex> = LazyLock::new(|| re(r"^\((\d{1,3}[a-z]?)\)\s"));
static MONAT_START: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"^(?:{MONATE})\b")));
static AENDERUNG_TITEL: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:(?:Weitere|Erneute|Nochmalige|Zweite|Dritte|Vierte|Fünfte) )?Änderung (?:des|der) (.+)$",
    )
});
static INKRAFT_TITEL: LazyLock<Regex> = LazyLock::new(|| re(r"^Inkrafttreten\b"));
static WIE_FOLGT_GEAENDERT: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:wird|werden) wie folgt geändert:$"));
static EINGANG_NAME: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:\(\d+[a-z]?\) )?(?:Das|Die|Der) (.+?)(?: vom \d| in der Fassung|, (?:das|die|der) | \(|$)",
    )
});

// ---------------------------------------------------------------------------------------------
// Pre-processing
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Zeile {
    text: String,
    seite: Option<u32>,
}

impl Zeile {
    fn ist_auslassung(&self) -> bool {
        self.text == AUSLASSUNG || self.text == "[...]"
    }
}

/// Metadata lines ("# Key: Wert") at the top of a fixture and the cleaned text lines: page
/// headers removed (the printed page number is kept per line), soft hyphens at line ends
/// joined, blank lines dropped.
fn vorbereiten(text: &str) -> (Vec<(String, String)>, Vec<Zeile>) {
    let mut meta = Vec::new();
    let mut roh: Vec<Zeile> = Vec::new();
    let mut seite = None;
    let mut kopf = true;
    for l in text.lines() {
        let l = l.replace('\u{c}', "");
        let t = l.trim();
        if kopf && t.starts_with('#') {
            if let Some((k, v)) = t[1..].split_once(':') {
                meta.push((k.trim().to_string(), v.trim().to_string()));
            }
            continue;
        }
        if t.is_empty() {
            continue;
        }
        kopf = false;
        if DRUCKSACHE_KOPF.is_match(t) {
            continue;
        }
        if let Some(c) = SEITENZAHL.captures(t) {
            seite = c[1].parse().ok();
            continue;
        }
        roh.push(Zeile {
            text: t.to_string(),
            seite,
        });
    }
    let mut zeilen: Vec<Zeile> = Vec::new();
    let mut weiter = false;
    for z in roh {
        if weiter && let Some(letzte) = zeilen.last_mut() {
            letzte.text.push_str(&z.text);
        } else {
            zeilen.push(z);
        }
        let letzte = zeilen.last_mut().unwrap();
        weiter = letzte.text.ends_with('\u{ad}');
        letzte.text = letzte.text.replace('\u{ad}', "");
    }
    (meta, zeilen)
}

fn tiefe_delta(s: &str) -> i32 {
    s.chars()
        .map(|c| match c {
            '„' => 1,
            '“' => -1,
            _ => 0,
        })
        .sum()
}

fn verbinde(zeilen: &[Zeile]) -> String {
    clean_ws(
        &zeilen
            .iter()
            .map(|z| z.text.as_str())
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// Top-level quoted blocks „…“ as lines (inner quotes ‚…‘ untouched).
fn zitat_bloecke(zeilen: &[Zeile]) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut tiefe = 0;
    let mut aktuell = String::new();
    for z in zeilen {
        for c in z.text.chars() {
            match c {
                '„' => {
                    if tiefe > 0 {
                        aktuell.push(c);
                    }
                    tiefe += 1;
                }
                '“' if tiefe > 0 => {
                    tiefe -= 1;
                    if tiefe == 0 {
                        out.push(
                            std::mem::take(&mut aktuell)
                                .lines()
                                .map(|l| l.trim().to_string())
                                .filter(|l| !l.is_empty())
                                .collect(),
                        );
                    } else {
                        aktuell.push(c);
                    }
                }
                _ if tiefe > 0 => aktuell.push(c),
                _ => {}
            }
        }
        if tiefe > 0 {
            aktuell.push('\n');
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Articles and command lists
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct RohArtikel {
    nummer: String,
    titel: String,
    zeilen: Vec<Zeile>,
}

fn artikel_zerlegen(zeilen: &[Zeile]) -> Vec<RohArtikel> {
    let mut out: Vec<RohArtikel> = Vec::new();
    let mut tiefe = 0;
    let mut i = 0;
    while i < zeilen.len() {
        let z = &zeilen[i];
        if tiefe == 0
            && let Some(c) = ARTIKEL_KOPF.captures(&z.text)
            && i + 1 < zeilen.len()
        {
            let titel = zeilen[i + 1].text.clone();
            out.push(RohArtikel {
                nummer: c[1].to_string(),
                titel,
                zeilen: vec![z.clone()],
            });
            i += 2;
            continue;
        }
        tiefe = (tiefe + tiefe_delta(&z.text)).max(0);
        if let Some(a) = out.last_mut() {
            a.zeilen.push(z.clone());
        }
        i += 1;
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Ebene {
    Nummer,
    Buchstabe,
    Doppel,
    Dreifach,
}

impl Ebene {
    fn kurz(self) -> &'static str {
        match self {
            Ebene::Nummer => "Nr.",
            Ebene::Buchstabe => "Buchst.",
            Ebene::Doppel => "Doppelbuchst.",
            Ebene::Dreifach => "Dreifachbuchst.",
        }
    }
}

#[derive(Debug, Clone)]
struct Punkt {
    ebene: Ebene,
    label: String,
    zeilen: Vec<Zeile>,
    kinder: Vec<Punkt>,
}

fn label_lesen(text: &str) -> Option<(Ebene, String, Option<String>)> {
    if let Some(c) = NUMMER_LABEL.captures(text) {
        let rest = c.get(3).map(|m| m.as_str().to_string());
        if rest.as_deref().is_some_and(|r| MONAT_START.is_match(r)) {
            return None;
        }
        return Some((Ebene::Nummer, format!("{}{}", &c[1], &c[2]), rest));
    }
    let c = BUCHST_LABEL.captures(text)?;
    let l = c[1].to_string();
    let erster = l.chars().next()?;
    if !l.chars().all(|x| x == erster) {
        return None;
    }
    let ebene = match l.len() {
        1 => Ebene::Buchstabe,
        2 => Ebene::Doppel,
        _ => Ebene::Dreifach,
    };
    Some((ebene, l, c.get(2).map(|m| m.as_str().to_string())))
}

fn label_schluessel(e: Ebene, l: &str) -> (u32, String) {
    match e {
        Ebene::Nummer => {
            let d: String = l.chars().take_while(|c| c.is_ascii_digit()).collect();
            (d.parse().unwrap_or(0), l[d.len()..].to_string())
        }
        _ => (
            l.chars().next().map(|c| c as u32).unwrap_or(0),
            String::new(),
        ),
    }
}

/// Is `neu` a legal next label after `vorher` on the same level ("3" → "4" or "3a")?
fn folgt(e: Ebene, vorher: Option<&str>, neu: &str) -> bool {
    let (n, s) = label_schluessel(e, neu);
    match vorher {
        None => match e {
            Ebene::Nummer => n == 1 && s.is_empty(),
            _ => neu.starts_with('a'),
        },
        Some(v) => {
            let (vn, vs) = label_schluessel(e, v);
            (n == vn + 1 && s.is_empty()) || (n == vn && s > vs)
        }
    }
}

/// Splits the lines after the Eingangssatz into the command tree. Lines before the first label
/// form an unlabelled single command. An omission marker "[…]" accepts any next label.
fn punkte(zeilen: &[Zeile]) -> (Vec<Zeile>, Vec<Punkt>, usize) {
    let mut vorab: Vec<Zeile> = Vec::new();
    let mut wurzel: Vec<Punkt> = Vec::new();
    let mut stapel: Vec<Punkt> = Vec::new();
    let mut letzte: [Option<String>; 4] = Default::default();
    let mut frei = false;
    let mut auslassungen = 0;
    let mut tiefe = 0;

    fn schliessen(stapel: &mut Vec<Punkt>, wurzel: &mut Vec<Punkt>, bis: Ebene) {
        while stapel.last().is_some_and(|p| p.ebene >= bis) {
            let p = stapel.pop().unwrap();
            match stapel.last_mut() {
                Some(eltern) => eltern.kinder.push(p),
                None => wurzel.push(p),
            }
        }
    }

    for z in zeilen {
        if tiefe == 0 && z.ist_auslassung() {
            auslassungen += 1;
            frei = true;
            continue;
        }
        let label = if tiefe == 0 {
            label_lesen(&z.text)
        } else {
            None
        };
        let label = label.filter(|(e, l, _)| {
            let i = *e as usize;
            let eltern_ok = i == 0 || stapel.iter().any(|p| (p.ebene as usize) + 1 == i);
            eltern_ok && (frei || folgt(*e, letzte[i].as_deref(), l))
        });
        if let Some((e, l, rest)) = label {
            schliessen(&mut stapel, &mut wurzel, e);
            let i = e as usize;
            letzte[i] = Some(l.clone());
            for x in letzte.iter_mut().skip(i + 1) {
                *x = None;
            }
            frei = false;
            let mut p = Punkt {
                ebene: e,
                label: l,
                zeilen: Vec::new(),
                kinder: Vec::new(),
            };
            if let Some(r) = rest {
                tiefe = (tiefe + tiefe_delta(&r)).max(0);
                p.zeilen.push(Zeile {
                    text: r,
                    seite: z.seite,
                });
            }
            stapel.push(p);
            continue;
        }
        tiefe = (tiefe + tiefe_delta(&z.text)).max(0);
        match stapel.last_mut() {
            Some(p) => p.zeilen.push(z.clone()),
            None => vorab.push(z.clone()),
        }
    }
    schliessen(&mut stapel, &mut wurzel, Ebene::Nummer);
    (vorab, wurzel, auslassungen)
}

// ---------------------------------------------------------------------------------------------
// Locations ("In § 8 Absatz 2 Satz 1 Nummer 3 …")
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Stelle {
    einheiten: Vec<String>,
    bereich: bool,
    sonder: Option<String>,
    absaetze: Vec<String>,
    satz: Option<String>,
    nummer: Option<String>,
    buchstabe: Option<String>,
}

impl Stelle {
    fn enbez(&self) -> Option<&str> {
        match self.einheiten.as_slice() {
            [e] => Some(e),
            _ => None,
        }
    }

    fn absatz(&self) -> Option<&str> {
        match self.absaetze.as_slice() {
            [a] => Some(a),
            _ => None,
        }
    }

    fn hoechste(&self) -> usize {
        if !self.einheiten.is_empty() || self.sonder.is_some() {
            0
        } else if !self.absaetze.is_empty() {
            1
        } else if self.satz.is_some() {
            2
        } else if self.nummer.is_some() {
            3
        } else if self.buchstabe.is_some() {
            4
        } else {
            5
        }
    }

    /// Levels above the highest level named here are inherited from the context.
    fn mit_kontext(mut self, ctx: &Stelle) -> Stelle {
        let h = self.hoechste();
        if h > 0 {
            self.einheiten = ctx.einheiten.clone();
            self.sonder = ctx.sonder.clone();
            self.bereich = ctx.bereich;
        }
        if h > 1 {
            self.absaetze = ctx.absaetze.clone();
        }
        if h > 2 {
            self.satz = ctx.satz.clone();
        }
        if h > 3 {
            self.nummer = ctx.nummer.clone();
        }
        if h > 4 {
            self.buchstabe = ctx.buchstabe.clone();
        }
        self
    }

    fn anzeige(&self) -> String {
        let mut s = String::new();
        if let Some(x) = &self.sonder {
            s.push_str(x);
        }
        if !self.einheiten.is_empty() {
            let trenner = if self.bereich { " bis " } else { ", " };
            if !s.is_empty() {
                s.push(' ');
            }
            s.push_str(&self.einheiten.join(trenner));
        }
        for (k, v) in [
            (
                "Abs.",
                (!self.absaetze.is_empty()).then(|| self.absaetze.join(", ")),
            ),
            ("Satz", self.satz.clone()),
            ("Nr.", self.nummer.clone()),
            ("Buchst.", self.buchstabe.clone()),
        ] {
            if let Some(v) = v {
                s.push_str(&format!(" {k} {v}"));
            }
        }
        s.trim().to_string()
    }
}

static T_EINHEIT: LazyLock<Regex> = LazyLock::new(|| re(r"^§ (\d+[a-z]*)"));
static T_EINHEITEN: LazyLock<Regex> =
    LazyLock::new(|| re(r"^§§ (\d+[a-z]*(?:, \d+[a-z]*)*(?: und \d+[a-z]*)?)"));
static T_EINHEITEN_BIS: LazyLock<Regex> = LazyLock::new(|| re(r"^§§ (\d+[a-z]*) bis (\d+[a-z]*)"));
static T_ARTIKEL: LazyLock<Regex> = LazyLock::new(|| re(r"^Artikel (\d+[a-z]*)"));
static T_ANLAGE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:der |die |dem )?(Anlage(?: \d+[a-z]*)?)"));
static T_SONDER: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:der |die |dem )?(Inhaltsübersicht|Überschrift|Eingangsformel|Schlussformel|Satzteil vor der Aufzählung|Satzteil nach der Aufzählung)",
    )
});
static T_ABSATZ: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:der |dem )?Absatz (\d+[a-z]*(?: bis \d+[a-z]*)?)"));
static T_ABSAETZE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:die |den )?Absätze[n]? (\d+[a-z]*(?:(?:, | und | bis )\d+[a-z]*)*)"));
static T_SATZ: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^(?:dem |der )?(?:Satz|Sätze[n]?|Halbsatz) (\d+(?:(?:, | und | bis )\d+)*)")
});
static T_NUMMER: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^(?:der |die |den )?(?:Nummer|Nummern) (\d+[a-z]*(?:(?:, | und | bis )\d+[a-z]*)*)")
});
static T_BUCHSTABE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:dem |der )?(?:Buchstabe|Buchstaben|Doppelbuchstabe|Dreifachbuchstabe) ([a-z]+(?:(?:, | und | bis )[a-z]+)*)",
    )
});

/// "4 bis 6" → 4, 5, 6; "3a bis 3c" → 3a, 3b, 3c; other ranges stay as their two ends.
fn bereich(a: &str, b: &str) -> Vec<String> {
    let teile = |x: &str| {
        let i = x.find(|c: char| !c.is_ascii_digit()).unwrap_or(x.len());
        (x[..i].parse::<u32>().ok(), x[i..].to_string())
    };
    match (teile(a), teile(b)) {
        ((Some(x), sa), (Some(y), sb))
            if sa.is_empty() && sb.is_empty() && x <= y && y - x < 100 =>
        {
            (x..=y).map(|n| n.to_string()).collect()
        }
        ((Some(x), sa), (Some(y), sb)) if x == y && sa.len() == 1 && sb.len() == 1 && sa <= sb => {
            let (ca, cb) = (sa.as_bytes()[0], sb.as_bytes()[0]);
            (ca..=cb).map(|c| format!("{x}{}", c as char)).collect()
        }
        _ => vec![a.to_string(), b.to_string()],
    }
}

/// A list that may contain ranges: "1, 2 und 4 bis 6".
fn liste_mit_bereich(s: &str) -> Vec<String> {
    liste(s)
        .into_iter()
        .flat_map(|t| match t.split_once(" bis ") {
            Some((a, b)) => bereich(a.trim(), b.trim()),
            None => vec![t],
        })
        .collect()
}

fn liste(s: &str) -> Vec<String> {
    s.split(", ")
        .flat_map(|t| t.split(" und "))
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect()
}

/// Reads a location at the start of `s`; returns it and the unread rest.
fn stelle_lesen(s: &str) -> (Stelle, &str) {
    let mut st = Stelle::default();
    let mut rest = s;
    for p in ["In ", "Im ", "Dem ", "Der ", "Die ", "Das ", "Den "] {
        if let Some(r) = rest.strip_prefix(p) {
            rest = r;
            break;
        }
    }
    // "Der bisherige Absatz 7 …": the numbering before this act, which is what is read here.
    for p in ["bisherigen ", "bisherige "] {
        if let Some(r) = rest.strip_prefix(p) {
            rest = r;
            break;
        }
    }
    loop {
        let r = rest.trim_start();
        let (len, gelesen) = if let Some(c) = T_EINHEITEN_BIS.captures(r) {
            st.einheiten = vec![format!("§ {}", &c[1]), format!("§ {}", &c[2])];
            st.bereich = true;
            (c[0].len(), true)
        } else if let Some(c) = T_EINHEITEN.captures(r) {
            st.einheiten = liste(&c[1]).iter().map(|e| format!("§ {e}")).collect();
            (c[0].len(), true)
        } else if let Some(c) = T_EINHEIT.captures(r) {
            st.einheiten = vec![format!("§ {}", &c[1])];
            (c[0].len(), true)
        } else if let Some(c) = T_ARTIKEL.captures(r) {
            st.einheiten = vec![format!("Art. {}", &c[1])];
            (c[0].len(), true)
        } else if let Some(c) = T_SONDER.captures(r) {
            st.sonder = Some(c[1].to_string());
            (c[0].len(), true)
        } else if let Some(c) = T_ANLAGE.captures(r) {
            st.einheiten = vec![c[1].to_string()];
            (c[0].len(), true)
        } else if let Some(c) = T_ABSAETZE.captures(r) {
            st.absaetze = liste_mit_bereich(&c[1]);
            (c[0].len(), true)
        } else if let Some(c) = T_ABSATZ.captures(r) {
            st.absaetze = liste_mit_bereich(&c[1]);
            (c[0].len(), true)
        } else if let Some(c) = T_SATZ.captures(r) {
            st.satz = Some(c[1].to_string());
            (c[0].len(), true)
        } else if let Some(c) = T_NUMMER.captures(r) {
            st.nummer = Some(c[1].to_string());
            (c[0].len(), true)
        } else if let Some(c) = T_BUCHSTABE.captures(r) {
            st.buchstabe = Some(c[1].to_string());
            (c[0].len(), true)
        } else {
            (0, false)
        };
        if !gelesen {
            break;
        }
        rest = &r[len..];
        // "der Inhaltsübersicht" / "in der Überschrift von": glue words between components.
        for p in [" von ", " zu "] {
            if let Some(x) = rest.strip_prefix(p) {
                rest = x;
            }
        }
    }
    (st, rest.trim_start())
}

// ---------------------------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------------------------

static W_ERSETZT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"„([^“]*)“,? (?:(?:wird|werden) )?(?:jeweils )?durch (?:die |das |den |ein |eine )?(?:[A-Za-zäöüß]+ (?:und (?:die |das |den )?[A-Za-zäöüß]+ )?)?„([^“]*)“",
    )
});
static W_ERSETZT_ENDE: LazyLock<Regex> = LazyLock::new(|| re(r"“ (?:jeweils )?ersetzt\.?$"));
static W_GESTRICHEN: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:wird|werden) (?:jeweils )?(?:die |das |der )?(?:[A-Za-zäöüß]+ (?:und (?:die |das |der )?[A-Za-zäöüß]+ )?)?„([^“]*)“ (?:jeweils )?(?:gestrichen|aufgehoben)\.?$",
    )
});
/// Passive form after a fronted object: "Die Angabe „…“ wird gestrichen."
static W_GESTRICHEN_PASSIV: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:[A-Za-zäöüß]+ (?:und (?:die |das |der )?[A-Za-zäöüß]+ )?)?„([^“]*)“ (?:wird|werden) (?:jeweils )?(?:gestrichen|aufgehoben)\.?$",
    )
});
static W_EINGEFUEGT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:wird|werden) (?:jeweils )?(nach|vor) (?:der |dem |den |die )?(?:[A-Za-zäöüß]+ )?„([^“]*)“ (?:jeweils )?(?:(ein Komma und |ein Semikolon und )?(?:die |das |der |den )?(?:[A-Za-zäöüß]+ )?)?„([^“]*)“ eingefügt\.?$",
    )
});
static B_ABSATZ_ERSETZT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:wird|werden) (?:durch (?:den folgenden|folgenden) Absatz (\d+[a-z]*) ersetzt|wie folgt gefasst):",
    )
});
static B_EINHEIT_ERSETZT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:wird|werden) (?:durch (?:den folgenden|folgenden) (?:§|Artikel) (\d+[a-z]*) ersetzt|wie folgt gefasst):",
    )
});
static B_AUFGEHOBEN: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^(?:wird|werden) (?:aufgehoben|gestrichen)\.$|^(?:entfällt|entfallen)\.$")
});
static B_IN_ABSATZ_AUFGEHOBEN: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:wird|werden) (?:der |die )?(?:Absatz|Absätze) (\d+[a-z]*(?:, \d+[a-z]*)*(?: und \d+[a-z]*)?) (?:aufgehoben|gestrichen)\.$",
    )
});
static B_NACH_EINGEFUEGT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^Nach (.+?) (?:wird|werden) (?:der folgende|die folgenden|die folgende|das folgende|den folgenden|folgender|folgendes|folgende) (.+?) eingefügt:",
    )
});
static B_ABSATZ_ANGEFUEGT: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^(?:wird|werden) (?:der folgende|folgender) Absatz (\d+[a-z]*) angefügt:")
});
static B_FOLGENDER_ABSATZ_ANGEFUEGT: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:Der folgende|Folgender) Absatz (\d+[a-z]*) wird angefügt:"));
static B_SATZEBENE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\b(?:Satz|Sätze|Halbsatz|Halbsätze)\b[^„]*(?:ersetzt|eingefügt|angefügt|gefasst|aufgehoben|gestrichen)",
    )
});
static B_NUMMERNEBENE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\b(?:Nummer|Nummern|Buchstabe|Buchstaben)\b[^„]*(?:ersetzt|eingefügt|angefügt|gefasst|aufgehoben|gestrichen)",
    )
});
static B_UMNUMMERIERT: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:wird|werden) (?:Absatz|Absätze|§|§§|Nummer|Artikel) [\d a-z,]+\.$"));
/// "Der bisherige Absatz 7 wird Absatz 8." / "Die bisherigen Absätze 4 bis 6 werden zu den
/// Absätzen 5 bis 7." / "Absatz 3 wird zu Absatz 2."
static B_ABSAETZE_UMNUMMERIERT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:Der |Die )?(?:bisherigen? )?(?:Absatz|Absätze) (\d+[a-z]?)(?: (bis|und) (\d+[a-z]?))? (?:wird|werden) (?:zu )?(?:den |die |dem )?(?:Absatz|Absätzen|Absätze) (\d+[a-z]?)(?: (bis|und) (\d+[a-z]?))?\.$",
    )
});
/// Renumbering of units, numbers or letters ("Der bisherige § 146d wird zu § 146e.").
static B_SONST_UMNUMMERIERT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:Der |Die |Das )?(?:bisherigen? )?(?:§§?|Artikel|Nummer|Nummern|Buchstabe|Buchstaben|Anlage) [^„]*? (?:wird|werden) (?:zu |zur )?(?:den |die |dem |der )?(?:§§?|Artikel|Nummer|Nummern|Buchstabe|Buchstaben|Anlage) [^„]*$",
    )
});
/// "Absatz 2 wird durch die folgenden Absätze 2 und 3 ersetzt:" / "In § 10 werden die
/// Absätze 1 bis 4 durch die folgenden Absätze 1 bis 4 ersetzt:"
static B_ABSAETZE_ERSETZT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:wird|werden) (?:(?:der |die )?(?:Absatz|Absätze) (\d+[a-z]?(?:(?:, | und | bis )\d+[a-z]?)*) )?durch (?:die folgenden|folgende) Absätze (\d+[a-z]?(?:(?:, | und | bis )\d+[a-z]?)*) ersetzt:",
    )
});
/// "(2) …" at the start of a line of a quoted block.
static BLOCK_ABSATZ: LazyLock<Regex> = LazyLock::new(|| re(r"^\((\d{1,3}[a-z]?)\)(?:\s|$)"));
static EINHEIT_KOPF: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:§|Artikel) (\d+[a-z]*)(?:\s+(.*))?$"));
static EINHEIT_KOPF_ALLEIN: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:§|Artikel) \d+[a-z]*$"));

/// A compiled command with its provenance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HdrBefehl {
    pub artikel: String,
    /// List path inside the article ("Nr. 30", "Nr. 5 Buchst. a Doppelbuchst. bb").
    pub gliederung: String,
    pub seite: Option<u32>,
    /// Inherited location context ("§ 8 Abs. 2").
    pub kontext: String,
    pub wortlaut: String,
    pub op: PatchOp,
}

fn nicht(raw: &str, grund: impl Into<String>) -> Vec<PatchOp> {
    vec![PatchOp::NichtUnterstuetzt {
        raw_text: raw.to_string(),
        grund: grund.into(),
    }]
}

/// Text of a quoted unit or paragraph block (lines joined, quotes stripped).
fn block_text(zeilen: &[String]) -> String {
    clean_ws(&zeilen.join(" "))
}

/// "§ 50a\nTitel\n(1) …" → (enbez, title, text). Several units in one block are split at their
/// head lines ("§ 50a" alone on a line; only the first line may carry the title as well, so a
/// wrapped line starting with "§ 2 Absatz 1 …" is never taken for a head).
fn einheiten_aus_block(zeilen: &[String]) -> Vec<(String, Option<String>, String)> {
    let mut out = Vec::new();
    let mut starts: Vec<usize> = zeilen
        .iter()
        .enumerate()
        .filter(|(i, z)| EINHEIT_KOPF_ALLEIN.is_match(z) || (*i == 0 && EINHEIT_KOPF.is_match(z)))
        .map(|(i, _)| i)
        .collect();
    starts.push(zeilen.len());
    for w in starts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let c = EINHEIT_KOPF.captures(&zeilen[a]).unwrap();
        let praefix = if zeilen[a].starts_with('§') {
            "§"
        } else {
            "Art."
        };
        let enbez = format!("{praefix} {}", &c[1]);
        let koerper = &zeilen[a + 1..b];
        let (titel, text) = match c.get(2).map(|m| m.as_str().trim()) {
            Some(t) if !t.is_empty() => (Some(t.to_string()), block_text(koerper)),
            _ => {
                // Title lines run up to the first paragraph number; without paragraph numbers
                // the title is one line.
                let erster_absatz = koerper.iter().position(|z| z.starts_with("(1)"));
                let n = erster_absatz.unwrap_or(1.min(koerper.len()));
                let titel = block_text(&koerper[..n]);
                (
                    (!titel.is_empty()).then_some(titel),
                    block_text(&koerper[n..]),
                )
            }
        };
        out.push((enbez, titel, text));
    }
    out
}

/// "(2) …\n(3) …" → [("2", "(2) …"), ("3", "(3) …")]; `None` if the block does not start with
/// a paragraph number.
fn absaetze_aus_block(zeilen: &[String]) -> Option<Vec<(String, String)>> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for z in zeilen {
        if let Some(c) = BLOCK_ABSATZ.captures(z) {
            out.push((c[1].to_string(), vec![z.clone()]));
        } else {
            out.last_mut()?.1.push(z.clone());
        }
    }
    Some(
        out.into_iter()
            .map(|(l, zs)| (l, block_text(&zs)))
            .collect(),
    )
}

fn einfuege_verbindung(alt: &str, neu: &str, vor: bool, komma: Option<&str>) -> String {
    let neu = match komma {
        Some(k) if k.starts_with("ein Komma") => format!(", {neu}"),
        Some(_) => format!("; {neu}"),
        None => neu.to_string(),
    };
    if vor {
        format!("{neu} {alt}")
    } else if neu.starts_with([',', ';', '.', ':', ')']) {
        format!("{alt}{neu}")
    } else {
        format!("{alt} {neu}")
    }
}

/// One leaf command in its context.
fn befehl(kopf: &str, bloecke: &[Vec<String>], ctx: &Stelle) -> Vec<PatchOp> {
    let raw = kopf;
    // "Nach § 50 wird der folgende § 50a eingefügt:" / "Nach Absatz 2 wird … Absatz 2a eingefügt:"
    if let Some(c) = B_NACH_EINGEFUEGT.captures(kopf) {
        let (nach, _) = stelle_lesen(&c[1]);
        let nach = nach.mit_kontext(ctx);
        let was = c[2].to_string();
        let Some(block) = bloecke.first() else {
            return nicht(raw, "eingefügter Wortlaut fehlt");
        };
        let gliederung = matches!(
            was.split_whitespace().next(),
            Some(
                "§" | "§§"
                    | "Artikel"
                    | "Teil"
                    | "Kapitel"
                    | "Abschnitt"
                    | "Unterabschnitt"
                    | "Titel"
                    | "Untertitel"
                    | "Buch"
            )
        );
        if gliederung || was.contains("Abschnitt") {
            if nach.absatz().is_some() || nach.satz.is_some() || nach.nummer.is_some() {
                return nicht(raw, "Einfügeort unterhalb der Einheitenebene");
            }
            let es = einheiten_aus_block(block);
            if es.is_empty() {
                return nicht(raw, "keine Einheit im eingefügten Wortlaut erkannt");
            }
            return es
                .into_iter()
                .map(|(enbez, titel, text)| PatchOp::InsertParagraf { enbez, titel, text })
                .collect();
        }
        if let Some(label) = was.strip_prefix("Absatz ").map(str::trim) {
            let (Some(enbez), Some(nach_abs)) = (nach.enbez(), nach.absatz()) else {
                return nicht(raw, "Einfügeort (Einheit und Absatz) nicht eindeutig");
            };
            return vec![PatchOp::InsertAbsatz {
                enbez: enbez.to_string(),
                nach: Some(nach_abs.to_string()),
                absatz: label.to_string(),
                text: block_text(block),
            }];
        }
        if was.contains("Satz") || was.contains("Sätze") {
            return nicht(
                raw,
                "Satzebene wird nicht modelliert (Sätze werden nie geprüft)",
            );
        }
        if was.contains("Nummer") || was.contains("Buchstabe") {
            return nicht(raw, "Nummern-/Buchstabenebene wird nicht modelliert");
        }
        return nicht(raw, format!("Einfügung „{was}“ nicht unterstützt"));
    }
    if let Some(c) = B_ABSAETZE_UMNUMMERIERT.captures(kopf) {
        let seite = |a: usize, op: usize, b: usize| match (c.get(op).map(|m| m.as_str()), c.get(b))
        {
            (Some("bis"), Some(b)) => bereich(&c[a], b.as_str()),
            (Some(_), Some(b)) => vec![c[a].to_string(), b.as_str().to_string()],
            _ => vec![c[a].to_string()],
        };
        let (von, nach) = (seite(1, 2, 3), seite(4, 5, 6));
        let Some(enbez) = ctx.enbez() else {
            return nicht(raw, "Einheit der Umnummerierung nicht eindeutig");
        };
        if von.len() != nach.len() {
            return nicht(
                raw,
                "Umnummerierung: Anzahl alter und neuer Absätze verschieden",
            );
        }
        return vec![PatchOp::RenumberAbsaetze {
            enbez: enbez.to_string(),
            paare: von.into_iter().zip(nach).collect(),
        }];
    }
    if B_SONST_UMNUMMERIERT.is_match(kopf)
        && (kopf.contains(" wird zu") || kopf.contains(" werden zu") || kopf.contains("bisherige"))
    {
        return nicht(
            raw,
            "Umnummerierung von Einheiten, Nummern oder Buchstaben wird nicht modelliert",
        );
    }
    if let Some(c) = B_FOLGENDER_ABSATZ_ANGEFUEGT.captures(kopf) {
        let (Some(enbez), Some(block)) = (ctx.enbez(), bloecke.first()) else {
            return nicht(raw, "Einheit für angefügten Absatz nicht bestimmt");
        };
        return vec![PatchOp::InsertAbsatz {
            enbez: enbez.to_string(),
            nach: None,
            absatz: c[1].to_string(),
            text: block_text(block),
        }];
    }

    let (st, rest) = stelle_lesen(kopf);
    let st = st.mit_kontext(ctx);
    let ort = st.anzeige();
    if let Some(s) = &st.sonder {
        return nicht(raw, format!("{s} wird nicht modelliert (Ort: {ort})"));
    }
    if st.einheiten.is_empty() {
        return nicht(raw, "Befehl nicht erkannt (keine Fundstelle am Satzanfang)");
    }

    // Word-level commands (replace, delete, insert) work on the unit or one paragraph.
    let wort_ziel = || -> Option<(String, Option<String>)> {
        let enbez = st.enbez()?.to_string();
        match st.absaetze.len() {
            0 => Some((enbez, None)),
            1 => Some((enbez, st.absatz().map(str::to_string))),
            _ => None,
        }
    };
    if W_ERSETZT_ENDE.is_match(rest) && rest.contains(" durch ") {
        let paare: Vec<(String, String)> = W_ERSETZT
            .captures_iter(rest)
            .map(|c| (c[1].to_string(), c[2].to_string()))
            .collect();
        let Some((enbez, absatz)) = wort_ziel() else {
            return nicht(
                raw,
                format!("Wortersetzung an mehreren Fundstellen ({ort})"),
            );
        };
        if paare.is_empty() {
            return nicht(raw, "Wortersetzung ohne lesbares Wortpaar");
        }
        return paare
            .into_iter()
            .map(|(alt, neu)| PatchOp::ReplaceWords {
                enbez: enbez.clone(),
                absatz: absatz.clone(),
                alt,
                neu,
            })
            .collect();
    }
    if let Some(c) = W_GESTRICHEN
        .captures(rest)
        .or_else(|| W_GESTRICHEN_PASSIV.captures(rest))
    {
        let Some((enbez, absatz)) = wort_ziel() else {
            return nicht(raw, format!("Streichung an mehreren Fundstellen ({ort})"));
        };
        return vec![PatchOp::ReplaceWords {
            enbez,
            absatz,
            alt: c[1].to_string(),
            neu: String::new(),
        }];
    }
    if let Some(c) = W_EINGEFUEGT.captures(rest) {
        let Some((enbez, absatz)) = wort_ziel() else {
            return nicht(raw, format!("Einfügung an mehreren Fundstellen ({ort})"));
        };
        let alt = c[2].to_string();
        let neu = einfuege_verbindung(&alt, &c[4], &c[1] == "vor", c.get(3).map(|m| m.as_str()));
        return vec![PatchOp::ReplaceWords {
            enbez,
            absatz,
            alt,
            neu,
        }];
    }

    // Structural commands.
    if let Some(c) = B_IN_ABSATZ_AUFGEHOBEN.captures(rest) {
        let Some(enbez) = st.enbez() else {
            return nicht(raw, "Einheit nicht eindeutig");
        };
        return liste(&c[1])
            .into_iter()
            .map(|absatz| PatchOp::RepealAbsatz {
                enbez: enbez.to_string(),
                absatz,
            })
            .collect();
    }
    if B_AUFGEHOBEN.is_match(rest) {
        if st.buchstabe.is_some() {
            return nicht(raw, "Buchstabenebene wird nicht modelliert");
        }
        // "§ 34 Nummer 11 wird aufgehoben." / "Die Nummern 33 und 34 werden aufgehoben." The
        // number stays in place as "(weggefallen)"; a sentence named on the way is irrelevant
        // because numbers hang below the paragraph.
        if let Some(nr) = &st.nummer {
            let Some(enbez) = st.enbez().filter(|_| st.absaetze.len() <= 1) else {
                return nicht(raw, "Einheit oder Absatz der Nummer nicht eindeutig");
            };
            if nr.contains(" bis ") {
                return nicht(
                    raw,
                    "Aufhebung eines Nummernbereichs (… bis …) wird nicht expandiert",
                );
            }
            return liste(nr)
                .into_iter()
                .map(|nummer| PatchOp::RepealNummer {
                    enbez: enbez.to_string(),
                    absatz: st.absatz().map(str::to_string),
                    nummer,
                })
                .collect();
        }
        if st.satz.is_some() {
            return nicht(
                raw,
                "Satzebene wird nicht modelliert (Sätze werden nie geprüft)",
            );
        }
        if !st.absaetze.is_empty() {
            let Some(enbez) = st.enbez() else {
                return nicht(raw, "Einheit nicht eindeutig");
            };
            return st
                .absaetze
                .iter()
                .map(|a| PatchOp::RepealAbsatz {
                    enbez: enbez.to_string(),
                    absatz: a.clone(),
                })
                .collect();
        }
        if st.bereich {
            return nicht(
                raw,
                "Aufhebung eines Bereichs (§§ … bis …) wird nicht expandiert",
            );
        }
        return st
            .einheiten
            .iter()
            .map(|e| PatchOp::RepealParagraf { enbez: e.clone() })
            .collect();
    }
    if let Some(c) = B_ABSATZ_ANGEFUEGT.captures(rest) {
        let (Some(enbez), Some(block)) = (st.enbez(), bloecke.first()) else {
            return nicht(raw, "Einheit oder Wortlaut fehlt");
        };
        if !st.absaetze.is_empty() || st.satz.is_some() || st.nummer.is_some() {
            return nicht(raw, "Anfügung unterhalb der Absatzebene");
        }
        return vec![PatchOp::InsertAbsatz {
            enbez: enbez.to_string(),
            nach: None,
            absatz: c[1].to_string(),
            text: block_text(block),
        }];
    }
    if B_UMNUMMERIERT.is_match(rest) {
        return nicht(raw, "Umnummerierung wird nicht modelliert");
    }
    if B_SATZEBENE.is_match(rest) || (st.satz.is_some() && B_SATZEBENE.is_match(kopf)) {
        return nicht(
            raw,
            "Satzebene wird nicht modelliert (Sätze werden nie geprüft)",
        );
    }
    if (st.nummer.is_some() || st.buchstabe.is_some()) && B_NUMMERNEBENE.is_match(kopf) {
        return nicht(raw, "Nummern-/Buchstabenebene wird nicht modelliert");
    }
    if let Some(c) = B_ABSAETZE_ERSETZT.captures(rest) {
        let alt = match c.get(1) {
            Some(m) => liste_mit_bereich(m.as_str()),
            None => st.absaetze.clone(),
        };
        let neu = liste_mit_bereich(&c[2]);
        let (Some(enbez), Some(block)) = (st.enbez(), bloecke.first()) else {
            return nicht(raw, "Einheit oder Wortlaut der Absatzersetzung fehlt");
        };
        let Some(teile) = absaetze_aus_block(block) else {
            return nicht(
                raw,
                "ersetzter Wortlaut beginnt nicht mit einer Absatznummer",
            );
        };
        if alt.is_empty() || teile.iter().map(|(l, _)| l).ne(neu.iter()) {
            return nicht(
                raw,
                "Absatznummern im ersetzten Wortlaut passen nicht zum Befehl",
            );
        }
        let mut ops = Vec::new();
        let mut vorher: Option<String> = None;
        for (label, text) in teile {
            if alt.contains(&label) {
                ops.push(PatchOp::ReplaceAbsatz {
                    enbez: enbez.to_string(),
                    absatz: label.clone(),
                    text,
                });
            } else {
                let Some(v) = vorher.clone() else {
                    return nicht(raw, "erster neuer Absatz ersetzt keinen bisherigen");
                };
                ops.push(PatchOp::InsertAbsatz {
                    enbez: enbez.to_string(),
                    nach: Some(v),
                    absatz: label.clone(),
                    text,
                });
            }
            vorher = Some(label);
        }
        for a in alt.iter().filter(|a| !neu.contains(a)) {
            ops.push(PatchOp::RepealAbsatz {
                enbez: enbez.to_string(),
                absatz: a.clone(),
            });
        }
        return ops;
    }
    if let Some(c) = B_ABSATZ_ERSETZT.captures(rest)
        && !st.absaetze.is_empty()
    {
        let (Some(enbez), Some(absatz), Some(block)) = (st.enbez(), st.absatz(), bloecke.first())
        else {
            return nicht(
                raw,
                format!("Absatzersetzung an mehreren Fundstellen ({ort})"),
            );
        };
        if let Some(neu) = c.get(1).map(|m| m.as_str()).filter(|n| *n != absatz) {
            // "Der bisherige Absatz 4 wird durch den folgenden Absatz 5 ersetzt:"
            if !kopf.contains("bisherige") {
                return nicht(raw, "Absatz wird durch Absatz mit anderer Nummer ersetzt");
            }
            return vec![
                PatchOp::RenumberAbsaetze {
                    enbez: enbez.to_string(),
                    paare: vec![(absatz.to_string(), neu.to_string())],
                },
                PatchOp::ReplaceAbsatz {
                    enbez: enbez.to_string(),
                    absatz: neu.to_string(),
                    text: block_text(block),
                },
            ];
        }
        return vec![PatchOp::ReplaceAbsatz {
            enbez: enbez.to_string(),
            absatz: absatz.to_string(),
            text: block_text(block),
        }];
    }
    if let Some(c) = B_EINHEIT_ERSETZT.captures(rest)
        && st.absaetze.is_empty()
    {
        let (Some(enbez), Some(block)) = (st.enbez(), bloecke.first()) else {
            return nicht(raw, "Einheit oder Wortlaut fehlt");
        };
        let es = einheiten_aus_block(block);
        let [(neu_enbez, titel, text)] = es.as_slice() else {
            return nicht(raw, "ersetzter Wortlaut enthält nicht genau eine Einheit");
        };
        if neu_enbez != enbez
            || c.get(1).is_some_and(|n| {
                format!("§ {}", n.as_str()) != *enbez && format!("Art. {}", n.as_str()) != *enbez
            })
        {
            return nicht(
                raw,
                "Einheit wird durch Einheit mit anderer Bezeichnung ersetzt",
            );
        }
        return vec![PatchOp::ReplaceParagraf {
            enbez: enbez.to_string(),
            titel: titel.clone(),
            text: text.clone(),
        }];
    }
    nicht(raw, format!("Befehl nicht erkannt (Ort: {ort})"))
}

/// Walks the command tree; context-setting items ("… wird wie folgt geändert:") pass their
/// location to their children.
fn baum(p: &Punkt, pfad: &str, ctx: &Stelle, artikel: &str, out: &mut Vec<(String, HdrBefehl)>) {
    let pfad = format!("{pfad} {} {}", p.ebene.kurz(), p.label)
        .trim()
        .to_string();
    let kopf = verbinde(&p.zeilen);
    if !p.kinder.is_empty() {
        let neu = if WIE_FOLGT_GEAENDERT.is_match(&kopf) {
            let (st, _) = stelle_lesen(&kopf);
            st.mit_kontext(ctx)
        } else {
            ctx.clone()
        };
        if !kopf.is_empty() && !WIE_FOLGT_GEAENDERT.is_match(&kopf) {
            blatt(&p.zeilen, &pfad, ctx, artikel, out);
        } else if kopf.contains(" wird zu ") || kopf.contains(" werden zu ") {
            // "Der bisherige § 7 wird zu § 7b und wird wie folgt geändert:" — the children are
            // read at the old designation, the renaming itself is not modelled.
            out.push((
                pfad.clone(),
                HdrBefehl {
                    artikel: artikel.to_string(),
                    gliederung: pfad.clone(),
                    seite: p.zeilen.first().and_then(|z| z.seite),
                    kontext: ctx.anzeige(),
                    wortlaut: kopf.clone(),
                    op: PatchOp::NichtUnterstuetzt {
                        raw_text: kopf.clone(),
                        grund: "Umnummerierung von Einheiten, Nummern oder Buchstaben wird nicht modelliert".into(),
                    },
                },
            ));
        }
        for k in &p.kinder {
            baum(k, &pfad, &neu, artikel, out);
        }
        return;
    }
    blatt(&p.zeilen, &pfad, ctx, artikel, out);
}

fn blatt(
    zeilen: &[Zeile],
    pfad: &str,
    ctx: &Stelle,
    artikel: &str,
    out: &mut Vec<(String, HdrBefehl)>,
) {
    let wortlaut = verbinde(zeilen);
    if wortlaut.is_empty() {
        return;
    }
    let bloecke = zitat_bloecke(zeilen);
    // The command head ends where its first quoted block begins (word commands keep quotes).
    let kopf = if bloecke.is_empty() || !wortlaut.contains(':') {
        wortlaut.clone()
    } else {
        match wortlaut.find(":") {
            Some(i) if wortlaut[..i].matches('„').count() == 0 => wortlaut[..=i].to_string(),
            _ => wortlaut.clone(),
        }
    };
    let seite = zeilen.first().and_then(|z| z.seite);
    for op in befehl(&kopf, &bloecke, ctx) {
        out.push((
            pfad.to_string(),
            HdrBefehl {
                artikel: artikel.to_string(),
                gliederung: pfad.to_string(),
                seite,
                kontext: ctx.anzeige(),
                wortlaut: wortlaut.clone(),
                op,
            },
        ));
    }
}

/// "Nach Absatz 6 wird folgender Absatz 7 eingefügt. Der bisherige Absatz 7 wird Absatz 8.":
/// renumbering refers to the numbering before the act, so it runs before the first insertion
/// that takes one of the old numbers; several renumberings of a unit run highest first.
fn umnummerierung_vorziehen(out: &mut Vec<(String, HdrBefehl)>) {
    let einheiten: BTreeSet<String> = out
        .iter()
        .filter_map(|(_, b)| match &b.op {
            PatchOp::RenumberAbsaetze { enbez, .. } => Some(enbez.clone()),
            _ => None,
        })
        .collect();
    for enbez in einheiten {
        let ist = |b: &HdrBefehl| matches!(&b.op, PatchOp::RenumberAbsaetze { enbez: e, .. } if *e == enbez);
        let mut umn: Vec<(String, HdrBefehl)> = Vec::new();
        let mut rest = Vec::new();
        let erste = out.iter().position(|(_, b)| ist(b)).unwrap_or(0);
        for (i, x) in std::mem::take(out).into_iter().enumerate() {
            if ist(&x.1) {
                umn.push(x);
            } else {
                rest.push((i, x));
            }
        }
        let von: BTreeSet<String> = umn
            .iter()
            .flat_map(|(_, b)| match &b.op {
                PatchOp::RenumberAbsaetze { paare, .. } => {
                    paare.iter().map(|(v, _)| v.clone()).collect()
                }
                _ => Vec::new(),
            })
            .collect();
        let kollision = rest.iter().find(|(_, (_, b))| {
            matches!(&b.op, PatchOp::InsertAbsatz { enbez: e, absatz, .. } if *e == enbez && von.contains(absatz))
        });
        let ziel = kollision.map_or(erste, |(i, _)| (*i).min(erste));
        let hoechste = |b: &HdrBefehl| match &b.op {
            PatchOp::RenumberAbsaetze { paare, .. } => paare
                .iter()
                .map(|(v, _)| {
                    v.trim_end_matches(|c: char| c.is_ascii_alphabetic())
                        .parse::<u32>()
                        .unwrap_or(0)
                })
                .max()
                .unwrap_or(0),
            _ => 0,
        };
        umn.sort_by_key(|(_, b)| std::cmp::Reverse(hoechste(b)));
        let mut umn = Some(umn);
        for (i, x) in rest {
            if i >= ziel
                && let Some(u) = umn.take()
            {
                out.extend(u);
            }
            out.push(x);
        }
        if let Some(u) = umn {
            out.extend(u);
        }
    }
}

/// Splits an unlabelled run of commands into sentences: at a top-level full stop, and after a
/// quoted block that a colon introduced ("… ersetzt: „…“ In Absatz 2 …").
fn befehlssaetze(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut aktuell = String::new();
    let mut tiefe = 0;
    let mut abschliessen = |a: &mut String| {
        let t = clean_ws(a);
        if t.chars().filter(|c| c.is_alphabetic()).count() > 2 {
            out.push(t);
        }
        a.clear();
    };
    for c in text.chars() {
        aktuell.push(c);
        match c {
            '„' => tiefe += 1,
            '“' if tiefe > 0 => {
                tiefe -= 1;
                let kopf = aktuell.split('„').next().unwrap_or("").trim_end();
                if tiefe == 0 && kopf.ends_with(':') {
                    abschliessen(&mut aktuell);
                }
            }
            '.' | '!' if tiefe == 0 => abschliessen(&mut aktuell),
            _ => {}
        }
    }
    abschliessen(&mut aktuell);
    out
}

/// Compiles an unlabelled run of commands as GII editor notes quote them ("Absatz 1 wird …. In
/// Absatz 2 werden …."); `kontext` is the location they refer to ("§ 29").
pub fn kompiliere_befehlsfolge(text: &str, kontext: &str, artikel: &str) -> Vec<HdrBefehl> {
    let (ctx, _) = stelle_lesen(kontext);
    let mut out = Vec::new();
    for (i, satz) in befehlssaetze(text).into_iter().enumerate() {
        let z = [Zeile {
            text: satz,
            seite: None,
        }];
        blatt(&z, &format!("Satz {}", i + 1), &ctx, artikel, &mut out);
    }
    out.into_iter().map(|(_, b)| b).collect()
}

// ---------------------------------------------------------------------------------------------
// Target law
// ---------------------------------------------------------------------------------------------

fn name_aufloesen(name: &str, reg: &GesetzRegistry) -> Option<String> {
    let name = name.trim().trim_end_matches([',', ':', '.']);
    let (slug, len) = reg.resolve_name_prefix(name, "")?;
    (len + 1 >= name.len()).then_some(slug)
}

/// Target law of an amending article: the title first, then the Eingangssatz.
fn ziel_aufloesen(titel: &str, eingang: &str, reg: &GesetzRegistry) -> (Option<String>, String) {
    if let Some(c) = AENDERUNG_TITEL.captures(titel) {
        let name = c[1].to_string();
        if let Some(s) = name_aufloesen(&name, reg) {
            return (Some(s), name);
        }
    }
    if let Some(c) = EINGANG_NAME.captures(eingang) {
        let name = c[1].to_string();
        if let Some(s) = name_aufloesen(&name, reg) {
            return (Some(s), name);
        }
    }
    // "In § 5 des Waffengesetzes vom …": first designation that resolves.
    for (i, _) in eingang.match_indices(" de") {
        let rest = &eingang[i + 1..];
        let Some(r) = rest
            .strip_prefix("des ")
            .or_else(|| rest.strip_prefix("der "))
        else {
            continue;
        };
        if let Some((s, len)) = reg.resolve_name_prefix(r, "") {
            return (Some(s), r[..len].to_string());
        }
    }
    let name = AENDERUNG_TITEL
        .captures(titel)
        .map(|c| c[1].to_string())
        .unwrap_or_else(|| titel.to_string());
    (None, name)
}

/// "In § 11 des Gesetzes vom …, das zuletzt durch … geändert worden ist, wird …": the command
/// without the law designation.
fn ohne_bezeichnung(satz: &str, name: &str) -> Option<String> {
    let i = satz
        .find(&format!("des {name}"))
        .or_else(|| satz.find(&format!("der {name}")))?;
    let nach = &satz[i..];
    let ende = if let Some(j) = nach.find("geändert worden ist,") {
        j + "geändert worden ist,".len()
    } else {
        nach.find(" wird ").or_else(|| nach.find(" werden "))?
    };
    Some(clean_ws(&format!("{} {}", &satz[..i], &nach[ende..])))
}

// ---------------------------------------------------------------------------------------------
// Inkrafttreten
// ---------------------------------------------------------------------------------------------

static IK_SUBJEKT: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:\(\d+[a-z]?\) )?(.+?) (?:tritt|treten) (.+)$"));
static IM_UEBRIGEN: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(\(\d+[a-z]?\) )?Im Übrigen tritt (?:dieses|das) Gesetz "));
static IK_VERKUENDUNG: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:vorbehaltlich [^.]*? )?am Tag nach der Verkündung in Kraft"));
static IK_DATUM: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"^(?:vorbehaltlich [^.]*? )?(?:am|mit Wirkung vom) (\d{{1,2}}\. (?:{MONATE}) \d{{4}}) in Kraft"
    ))
});
static IK_RELATIV: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(?:vorbehaltlich [^.]*? )?am ((?:ersten|letzten) Tag des (?:[a-zäöü]+ )?auf die Verkündung folgenden (?:Kalendermonats|Kalendervierteljahres|Kalenderjahres|Monats|Quartals)) in Kraft",
    )
});
static IK_AN_DEM_TAG: LazyLock<Regex> =
    LazyLock::new(|| re(r"^an dem Tag in Kraft, an dem (.+?)\.(?: [A-ZÄÖÜ]|$)"));
static IK_TAG_DER: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^am (Tag (?:der|des) .+?)(?:, (?:das|der|die) durch (.+?) festgelegt wird,)? in Kraft")
});
static IK_BEKANNTGABE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(Das|Der|Die) ([^.]+?) gibt (?:diesen Tag|den Tag des Inkrafttretens|den Tag|das Datum)(?: des Inkrafttretens)? (?:im|in dem) (Bundesgesetzblatt|Bundesanzeiger) bekannt",
    )
});
static IK_BEZUG: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(\d+[a-z]?)?(?: Absatz (\d+[a-z]?))?(?: Nummer (\d+[a-z]?)(?: bis (\d+[a-z]?))?)?(?: Buchstabe ([a-z]+))?$",
    )
});

/// How a date was written (for the report; [`Inkrafttreten`] carries the value).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum TerminArt {
    Fest,
    Verkuendungsabhaengig,
    Ereignisabhaengig,
    NichtErkannt,
}

#[derive(Debug, Clone, Serialize)]
pub struct Termin {
    pub absatz: String,
    pub betrifft: Vec<String>,
    pub art: TerminArt,
    pub inkrafttreten: Inkrafttreten,
}

fn bezuege(subjekt: &str) -> Option<Vec<String>> {
    let s = subjekt
        .trim_start_matches("Die ")
        .trim_start_matches("Der ")
        .trim();
    if s.starts_with("Dieses Gesetz") || s.starts_with("Diese Verordnung") {
        return Some(Vec::new());
    }
    let s = s.strip_prefix("Artikel ")?;
    let mut out = Vec::new();
    // Previous designation and the level a bare continuation number refers to
    // ("Artikel 2 Nummer 3 und 5" → Nr. 5; "Artikel 23 Absatz 9 und 10" → Abs. 10).
    let mut vorher: Option<(String, Option<&str>)> = None;
    for (i, teil) in liste(s).into_iter().enumerate() {
        let explizit = i == 0 || teil.starts_with("Artikel ");
        let teil = teil.trim_start_matches("Artikel ");
        let c = IK_BEZUG.captures(teil)?;
        let nur_zahl = c.get(2).is_none() && c.get(3).is_none() && c.get(5).is_none();
        if !explizit
            && nur_zahl
            && let (Some(n), Some((art, Some(ebene)))) = (c.get(1), &vorher)
        {
            out.push(format!("Art. {art} {ebene} {}", n.as_str()));
            continue;
        }
        let art = match (c.get(1), &vorher) {
            (Some(a), _) => a.as_str().to_string(),
            (None, Some((a, _))) => a.clone(),
            (None, None) => return None,
        };
        let mut b = format!("Art. {art}");
        let mut ebene = None;
        if let Some(x) = c.get(2) {
            b.push_str(&format!(" Abs. {}", x.as_str()));
            ebene = Some("Abs.");
        }
        if let Some(x) = c.get(3) {
            b.push_str(&format!(" Nr. {}", x.as_str()));
            if let Some(y) = c.get(4) {
                b.push_str(&format!("–{}", y.as_str()));
            }
            ebene = Some("Nr.");
        }
        if let Some(x) = c.get(5) {
            b.push_str(&format!(" Buchst. {}", x.as_str()));
            ebene = Some("Buchst.");
        }
        vorher = Some((art, ebene));
        out.push(b);
    }
    Some(out)
}

fn termin(praedikat: &str, wortlaut: &str) -> (TerminArt, Inkrafttreten) {
    if IK_VERKUENDUNG.is_match(praedikat) {
        return (
            TerminArt::Verkuendungsabhaengig,
            Inkrafttreten::Stichtag(VERKUENDUNG.into()),
        );
    }
    if let Some(c) = IK_DATUM.captures(praedikat) {
        return (TerminArt::Fest, Inkrafttreten::Stichtag(c[1].to_string()));
    }
    if let Some(c) = IK_RELATIV.captures(praedikat) {
        return (
            TerminArt::Verkuendungsabhaengig,
            Inkrafttreten::Stichtag(c[1].to_string()),
        );
    }
    let ereignis = if let Some(c) = IK_AN_DEM_TAG.captures(praedikat) {
        Some(format!("Tag, an dem {}", &c[1]))
    } else if let Some(c) = IK_TAG_DER.captures(praedikat)
        && !c[1].contains("Verkündung")
    {
        Some(match c.get(2) {
            Some(d) => format!("{} ({})", &c[1], d.as_str()),
            None => c[1].to_string(),
        })
    } else {
        None
    };
    match ereignis {
        Some(mut e) => {
            if let Some(b) = IK_BEKANNTGABE.captures(wortlaut) {
                e.push_str(&format!(
                    "; Bekanntgabe durch {} {} im {}",
                    b[1].to_lowercase(),
                    &b[2],
                    &b[3]
                ));
            }
            (
                TerminArt::Ereignisabhaengig,
                Inkrafttreten::Ereignisabhaengig(e),
            )
        }
        None => (
            TerminArt::NichtErkannt,
            Inkrafttreten::NichtErkannt(praedikat.to_string()),
        ),
    }
}

fn seiten(zeilen: &[Zeile]) -> String {
    let von = zeilen.iter().find_map(|z| z.seite);
    let bis = zeilen.iter().rev().find_map(|z| z.seite);
    match (von, bis) {
        (Some(a), Some(b)) if a != b => format!("S. {a}–{b}"),
        (Some(a), _) => format!("S. {a}"),
        _ => String::new(),
    }
}

fn inkrafttreten_lesen(a: &RohArtikel) -> (Inkrafttretensvorschrift, Vec<Termin>) {
    let koerper = &a.zeilen[1..];
    let mut absaetze: Vec<(String, Vec<Zeile>)> = Vec::new();
    for z in koerper {
        if let Some(c) = ABSATZ_LABEL.captures(&z.text) {
            absaetze.push((c[1].to_string(), vec![z.clone()]));
        } else if let Some(x) = absaetze.last_mut() {
            x.1.push(z.clone());
        } else {
            absaetze.push((String::new(), vec![z.clone()]));
        }
    }
    let mut v = Inkrafttretensvorschrift {
        artikel: format!("Art. {}", a.nummer),
        fundstelle: seiten(&a.zeilen),
        absaetze: Vec::new(),
    };
    let mut termine = Vec::new();
    for (label, zs) in absaetze {
        let wortlaut = verbinde(&zs);
        let satz = IM_UEBRIGEN.replace(&wortlaut, "$1Dieses Gesetz tritt ");
        let (betrifft, art, ink) = match IK_SUBJEKT.captures(&satz) {
            Some(c) => match bezuege(&c[1]) {
                Some(b) => {
                    let (art, ink) = termin(&c[2], &wortlaut);
                    (b, art, ink)
                }
                None => (
                    Vec::new(),
                    TerminArt::NichtErkannt,
                    Inkrafttreten::NichtErkannt(wortlaut.clone()),
                ),
            },
            None => (
                Vec::new(),
                TerminArt::NichtErkannt,
                Inkrafttreten::NichtErkannt(wortlaut.clone()),
            ),
        };
        termine.push(Termin {
            absatz: label.clone(),
            betrifft: betrifft.clone(),
            art,
            inkrafttreten: ink.clone(),
        });
        v.absaetze.push(InkrafttretensAbsatz {
            absatz: label,
            betrifft,
            inkrafttreten: ink,
            wortlaut,
        });
    }
    (v, termine)
}

/// Parsed "Art. 13 Nr. 2–4" for rule matching.
#[derive(Debug, Clone, Default)]
struct Bezug {
    artikel: String,
    absatz: Option<String>,
    nummern: Option<(u32, u32)>,
    nummer_label: Option<String>,
    buchstabe: Option<String>,
}

fn bezug_lesen(b: &str) -> Option<Bezug> {
    static B: LazyLock<Regex> = LazyLock::new(|| {
        re(
            r"^Art\. (\d+[a-z]?)(?: Abs\. (\d+[a-z]?))?(?: Nr\. (\d+[a-z]?)(?:–(\d+[a-z]?))?)?(?: Buchst\. ([a-z]+))?$",
        )
    });
    let c = B.captures(b)?;
    let zahl = |s: &str| -> u32 {
        s.chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse()
            .unwrap_or(0)
    };
    let (nummern, nummer_label) = match (c.get(3), c.get(4)) {
        (Some(a), Some(z)) => (Some((zahl(a.as_str()), zahl(z.as_str()))), None),
        (Some(a), None) => (None, Some(a.as_str().to_string())),
        _ => (None, None),
    };
    Some(Bezug {
        artikel: c[1].to_string(),
        absatz: c.get(2).map(|m| m.as_str().to_string()),
        nummern,
        nummer_label,
        buchstabe: c.get(5).map(|m| m.as_str().to_string()),
    })
}

/// Where a command sits in its article: (article number, sub-article paragraph, Nummer,
/// Buchstabe).
#[derive(Debug, Clone, Default)]
struct OpOrt {
    artikel: String,
    absatz: Option<String>,
    nummer: Option<String>,
    buchstabe: Option<String>,
}

fn spezifitaet(b: &Bezug, o: &OpOrt) -> Option<usize> {
    if b.artikel != o.artikel {
        return None;
    }
    let mut n = 1;
    if let Some(a) = &b.absatz {
        (o.absatz.as_ref() == Some(a)).then_some(())?;
        n += 1;
    }
    if let Some(l) = &b.nummer_label {
        (o.nummer.as_ref() == Some(l)).then_some(())?;
        n += 1;
    }
    if let Some((von, bis)) = b.nummern {
        let nr: u32 = o
            .nummer
            .as_deref()?
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse()
            .ok()?;
        (von <= nr && nr <= bis).then_some(())?;
        n += 1;
    }
    if let Some(x) = &b.buchstabe {
        (o.buchstabe.as_ref() == Some(x)).then_some(())?;
        n += 1;
    }
    Some(n)
}

/// The rule for a command: the most specific paragraph naming it, else the Grundtermin.
fn regel_fuer<'a>(
    v: &'a Inkrafttretensvorschrift,
    o: &OpOrt,
) -> Option<(&'a InkrafttretensAbsatz, Option<&'a str>)> {
    let mut best: Option<(usize, &InkrafttretensAbsatz, &str)> = None;
    for a in &v.absaetze {
        for b in &a.betrifft {
            if let Some(s) = bezug_lesen(b).and_then(|x| spezifitaet(&x, o))
                && best.is_none_or(|(bs, _, _)| s > bs)
            {
                best = Some((s, a, b));
            }
        }
    }
    match best {
        Some((_, a, b)) => Some((a, Some(b))),
        None => v
            .absaetze
            .iter()
            .find(|a| a.betrifft.is_empty())
            .map(|a| (a, None)),
    }
}

// ---------------------------------------------------------------------------------------------
// Compiler
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ArtikelArt {
    Aenderung,
    Inkrafttreten,
    Sonstig,
}

#[derive(Debug, Clone, Serialize)]
pub struct HdrArtikel {
    pub bezeichnung: String,
    pub titel: String,
    pub art: ArtikelArt,
    pub ziel_name: Option<String>,
    pub ziel_slug: Option<String>,
    pub fundstelle: String,
    pub befehle: usize,
    pub nicht_unterstuetzt: usize,
    pub auslassungen: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct HdrErgebnis {
    pub gesetz: Aenderungsgesetz,
    pub artikel: Vec<HdrArtikel>,
    pub befehle: Vec<HdrBefehl>,
    pub termine: Vec<Termin>,
    pub auslassungen: usize,
}

impl HdrErgebnis {
    pub fn nicht_unterstuetzt(&self) -> impl Iterator<Item = &HdrBefehl> {
        self.befehle
            .iter()
            .filter(|b| matches!(b.op, PatchOp::NichtUnterstuetzt { .. }))
    }
}

/// One amending unit: an article, or one paragraph of a Mantel article ("Art. 23 Abs. 10").
struct Einheit {
    absatz: Option<String>,
    zeilen: Vec<Zeile>,
}

fn einheiten_des_artikels(a: &RohArtikel) -> Vec<Einheit> {
    let koerper: Vec<Zeile> = a.zeilen[1..].to_vec();
    let ist_mantel = koerper.first().is_some_and(|z| z.text.starts_with("(1) "))
        && !AENDERUNG_TITEL.is_match(&a.titel);
    if !ist_mantel {
        return vec![Einheit {
            absatz: None,
            zeilen: koerper,
        }];
    }
    let mut out: Vec<Einheit> = Vec::new();
    let mut tiefe = 0;
    for z in koerper {
        if tiefe == 0
            && let Some(c) = ABSATZ_LABEL.captures(&z.text)
        {
            let rest = z.text[c[0].len()..].to_string();
            out.push(Einheit {
                absatz: Some(c[1].to_string()),
                zeilen: vec![Zeile {
                    text: rest,
                    seite: z.seite,
                }],
            });
            tiefe = (tiefe + tiefe_delta(&z.text)).max(0);
            continue;
        }
        tiefe = (tiefe + tiefe_delta(&z.text)).max(0);
        if let Some(e) = out.last_mut() {
            e.zeilen.push(z);
        }
    }
    out
}

pub fn kompiliere(text: &str, reg: &GesetzRegistry) -> Result<HdrErgebnis> {
    let (meta, zeilen) = vorbereiten(text);
    let m = |k: &str| {
        meta.iter()
            .find(|(x, _)| x.eq_ignore_ascii_case(k))
            .map(|(_, v)| v.clone())
    };
    let roh = artikel_zerlegen(&zeilen);
    let auslassungen = zeilen.iter().filter(|z| z.ist_auslassung()).count();

    let mut vorschrift: Option<Inkrafttretensvorschrift> = None;
    let mut termine = Vec::new();
    let mut artikel_info = Vec::new();
    // (Ort, target, befehl)
    let mut befehle: Vec<(OpOrt, Option<String>, HdrBefehl)> = Vec::new();

    for a in &roh {
        let bez = format!("Art. {}", a.nummer);
        if INKRAFT_TITEL.is_match(&a.titel) {
            let (v, t) = inkrafttreten_lesen(a);
            artikel_info.push(HdrArtikel {
                bezeichnung: bez,
                titel: a.titel.clone(),
                art: ArtikelArt::Inkrafttreten,
                ziel_name: None,
                ziel_slug: None,
                fundstelle: v.fundstelle.clone(),
                befehle: 0,
                nicht_unterstuetzt: 0,
                auslassungen: 0,
            });
            vorschrift = Some(v);
            termine = t;
            continue;
        }
        let einheiten = einheiten_des_artikels(a);
        let ist_aenderung = AENDERUNG_TITEL.is_match(&a.titel)
            || einheiten.iter().any(|e| {
                verbinde(&e.zeilen).contains("wie folgt geändert:")
                    || verbinde(&e.zeilen).contains(" wird ")
            }) && !a.titel.contains("Grundrecht");
        if !ist_aenderung {
            artikel_info.push(HdrArtikel {
                bezeichnung: bez,
                titel: a.titel.clone(),
                art: ArtikelArt::Sonstig,
                ziel_name: None,
                ziel_slug: None,
                fundstelle: seiten(&a.zeilen),
                befehle: 0,
                nicht_unterstuetzt: 0,
                auslassungen: 0,
            });
            continue;
        }
        for e in einheiten {
            let bezeichnung = match &e.absatz {
                Some(x) => format!("{bez} Abs. {x}"),
                None => bez.clone(),
            };
            // Eingangssatz: up to "… wird wie folgt geändert:".
            let mut eingang_ende = None;
            let mut tiefe = 0;
            let mut acc: Vec<Zeile> = Vec::new();
            for (i, z) in e.zeilen.iter().enumerate() {
                acc.push(z.clone());
                tiefe = (tiefe + tiefe_delta(&z.text)).max(0);
                if tiefe == 0 && WIE_FOLGT_GEAENDERT.is_match(&verbinde(&acc)) {
                    eingang_ende = Some(i + 1);
                    break;
                }
            }
            let eingang = match eingang_ende {
                Some(n) => verbinde(&e.zeilen[..n]),
                None => verbinde(&e.zeilen),
            };
            let (slug, name) = ziel_aufloesen(&a.titel, &eingang, reg);
            let mut liste_aus = Vec::new();
            let (vorab, punkte_, ausl) = match eingang_ende {
                Some(n) => punkte(&e.zeilen[n..]),
                None => {
                    // Single sentence naming the law itself.
                    let satz = ohne_bezeichnung(&eingang, &name).unwrap_or(eingang.clone());
                    liste_aus.push(Zeile {
                        text: satz,
                        seite: e.zeilen.first().and_then(|z| z.seite),
                    });
                    (liste_aus.clone(), Vec::new(), 0)
                }
            };
            let mut out: Vec<(String, HdrBefehl)> = Vec::new();
            // "§ 42 der … Verordnung vom …, die … geändert worden ist, wird wie folgt geändert:":
            // the Eingangssatz itself names the location of the whole list.
            let mut ctx = match eingang_ende {
                Some(_) => ohne_bezeichnung(&eingang, &name)
                    .and_then(|s| {
                        let (st, rest) = stelle_lesen(&s);
                        (rest.starts_with("wird wie folgt") || rest.starts_with("werden wie folgt"))
                            .then_some(st)
                    })
                    .unwrap_or_default(),
                None => Stelle::default(),
            };
            if !vorab.is_empty() {
                let kopf = verbinde(&vorab);
                if !punkte_.is_empty() && WIE_FOLGT_GEAENDERT.is_match(&kopf) {
                    // "§ 2 Absatz 3 Satz 1 Nummer 7 wird wie folgt geändert:" right after the
                    // Eingangssatz: the location of the whole numbered list below it.
                    ctx = stelle_lesen(&kopf).0.mit_kontext(&ctx);
                } else {
                    blatt(&vorab, "", &ctx, &bezeichnung, &mut out);
                }
            }
            for p in &punkte_ {
                baum(p, "", &ctx, &bezeichnung, &mut out);
            }
            umnummerierung_vorziehen(&mut out);
            let n_nicht = out
                .iter()
                .filter(|(_, b)| matches!(b.op, PatchOp::NichtUnterstuetzt { .. }))
                .count();
            artikel_info.push(HdrArtikel {
                bezeichnung: bezeichnung.clone(),
                titel: a.titel.clone(),
                art: ArtikelArt::Aenderung,
                ziel_name: Some(name.clone()),
                ziel_slug: slug.clone(),
                fundstelle: seiten(&e.zeilen),
                befehle: out.len(),
                nicht_unterstuetzt: n_nicht,
                auslassungen: ausl,
            });
            for (pfad, mut b) in out {
                if slug.is_none() {
                    b.op = PatchOp::NichtUnterstuetzt {
                        raw_text: b.wortlaut.clone(),
                        grund: format!("Zielgesetz „{name}“ nicht im Korpus aufgelöst"),
                    };
                }
                let teile: Vec<&str> = pfad.split(' ').collect();
                let wert = |k: &str| {
                    teile
                        .windows(2)
                        .find(|w| w[0] == k)
                        .map(|w| w[1].to_string())
                };
                let ort = OpOrt {
                    artikel: a.nummer.clone(),
                    absatz: e.absatz.clone(),
                    nummer: wert("Nr."),
                    buchstabe: wert("Buchst."),
                };
                befehle.push((ort, slug.clone(), b));
            }
        }
    }

    // Group commands into dated articles (most specific Inkrafttreten rule per command).
    let mut artikel: Vec<Aenderungsartikel> = Vec::new();
    for (ort, slug, b) in &befehle {
        let (bezeichnung, ink) = match &vorschrift {
            Some(v) => match regel_fuer(v, ort) {
                Some((regel, Some(bez)))
                    if bezug_lesen(bez).is_some_and(|x| {
                        x.absatz.is_some()
                            || x.nummern.is_some()
                            || x.nummer_label.is_some()
                            || x.buchstabe.is_some()
                    }) =>
                {
                    (bez.to_string(), regel.inkrafttreten.clone())
                }
                Some((regel, _)) => (b.artikel.clone(), regel.inkrafttreten.clone()),
                None => (
                    b.artikel.clone(),
                    Inkrafttreten::NichtErkannt(format!("keine Regel in {}", v.artikel)),
                ),
            },
            None => (
                b.artikel.clone(),
                Inkrafttreten::NichtErkannt("keine Inkrafttretensvorschrift im Text".into()),
            ),
        };
        let ziel = slug.clone().unwrap_or_default();
        match artikel
            .iter_mut()
            .find(|a| a.bezeichnung == bezeichnung && a.ziel_slug == ziel)
        {
            Some(a) => a.ops.push(b.op.clone()),
            None => artikel.push(Aenderungsartikel {
                bezeichnung,
                ziel_slug: ziel,
                inkrafttreten: ink,
                ops: vec![b.op.clone()],
            }),
        }
    }
    let stichtag = artikel
        .iter()
        .find_map(|a| match &a.inkrafttreten {
            Inkrafttreten::Stichtag(t) if t == VERKUENDUNG => Some(t.clone()),
            _ => None,
        })
        .or_else(|| {
            artikel.iter().find_map(|a| match &a.inkrafttreten {
                Inkrafttreten::Stichtag(t) => Some(t.clone()),
                _ => None,
            })
        })
        .unwrap_or_default();
    let n_nicht = befehle
        .iter()
        .filter(|(_, _, b)| matches!(b.op, PatchOp::NichtUnterstuetzt { .. }))
        .count();
    let gesetz = Aenderungsgesetz {
        drucksache: m("Drucksache").unwrap_or_default(),
        titel: m("Titel"),
        quelle: m("Quelle").map(|url| FixtureQuelle {
            url,
            sha256: m("Quelle-SHA256").unwrap_or_default(),
            abgerufen: m("Abgerufen").unwrap_or_default(),
        }),
        hinweis: format!(
            "Aus HdR-Prosa kompiliert (leanrecht hdr): {} Artikel, {} Befehle, davon {} nicht unterstützt; {} Auslassungen im Auszug.{}",
            artikel_info.len(),
            befehle.len(),
            n_nicht,
            auslassungen,
            m("Auszug")
                .map(|a| format!(" Auszug: {a}"))
                .unwrap_or_default()
        ),
        stichtag,
        inkrafttretensvorschrift: vorschrift,
        artikel,
    };
    Ok(HdrErgebnis {
        gesetz,
        artikel: artikel_info,
        befehle: befehle.into_iter().map(|(_, _, b)| b).collect(),
        termine,
        auslassungen,
    })
}

/// Reads and compiles a bill file; returns the result and the file's SHA-256.
pub fn kompiliere_datei(
    pfad: &std::path::Path,
    reg: &GesetzRegistry,
) -> Result<(HdrErgebnis, String)> {
    let bytes = std::fs::read(pfad).with_context(|| format!("{}", pfad.display()))?;
    let text = std::str::from_utf8(&bytes)
        .with_context(|| format!("{} ist kein UTF-8", pfad.display()))?;
    Ok((kompiliere(text, reg)?, sha256_hex(&bytes)))
}

/// All articles effective on one Stichtag plus the undecidable rules — the unit that is applied
/// atomically.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PatchBatch {
    pub stichtag: String,
    pub wirksam: Vec<Aenderungsartikel>,
    /// Designations under an event-dependent (or unreadable) Inkrafttreten rule.
    pub unentscheidbar: Vec<String>,
}

pub fn patch_batch(g: &Aenderungsgesetz, tag: &str) -> PatchBatch {
    let wirksam = g
        .artikel
        .iter()
        .filter(|a| matches!(&a.inkrafttreten, Inkrafttreten::Stichtag(t) if t == tag))
        .cloned()
        .collect();
    let unentscheidbar = match &g.inkrafttretensvorschrift {
        Some(v) => v
            .absaetze
            .iter()
            .filter(|a| !matches!(a.inkrafttreten, Inkrafttreten::Stichtag(_)))
            .flat_map(|a| a.betrifft.iter().cloned())
            .collect(),
        None => g
            .artikel
            .iter()
            .filter(|a| !matches!(a.inkrafttreten, Inkrafttreten::Stichtag(_)))
            .map(|a| a.bezeichnung.clone())
            .collect(),
    };
    PatchBatch {
        stichtag: tag.to_string(),
        wirksam,
        unentscheidbar,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gii::parse_bytes;

    fn doc(slug: &str, jurabk: &str, langue: &str, norms: &str) -> crate::model::NormIndex {
        let x = format!(
            r#"<?xml version="1.0" encoding="UTF-8" ?><dokumente builddate="1" doknr="BJNR{jurabk}"><norm doknr="BJNR{jurabk}"><metadaten><jurabk>{jurabk}</jurabk><amtabk>{jurabk}</amtabk><langue>{langue}</langue></metadaten></norm>{norms}</dokumente>"#
        );
        parse_bytes(x.as_bytes(), slug, slug)
    }

    fn reg() -> GesetzRegistry {
        let mut r = GesetzRegistry::default();
        r.add_index(&doc("testg", "TestG", "Testgesetz", ""));
        r.add_index(&doc("ao_1977", "AO", "Abgabenordnung", ""));
        r.add_index(&doc(
            "schwarzarbg_2004",
            "SchwarzArbG",
            "Schwarzarbeitsbekämpfungsgesetz",
            "",
        ));
        r
    }

    const ENTWURF: &str = "# Drucksache: Test-Drs. 1/26
# Titel: Testgesetz-Änderungsgesetz

Drucksache 1/26
– 3 –
Artikel 1
Änderung des Testgesetzes
Das Testgesetz vom 1. Januar 2000 (BGBl. I S. 1), das zuletzt durch Artikel 2 des Gesetzes vom 2. Februar 2020 (BGBl. I S. 2) geändert worden ist, wird wie folgt geändert:
1.

§ 3 wird aufgehoben.
2.

§ 8 wird wie folgt geändert:
a)

Absatz 2 wird wie folgt geändert:
aa) In Nummer 3 Buchstabe a wird die Angabe „§ 5 Absatz 1“ durch die Angabe
„§ 5 Absatz 1 oder 2“ ersetzt.
bb) Nummer 6 wird gestrichen.
b)

Absatz 5 wird durch den folgenden Absatz 5 ersetzt:
„(5) Die Ordnungswidrigkeit kann mit einer Geldbuße bis zu fünftausend
Euro geahndet werden.“
c)

Absatz 6 wird aufgehoben.
d)

Nach Absatz 6 wird der folgende Absatz 6a eingefügt:
„(6a) Neu nach § 4.“
3.

In § 9 Absatz 1 Satz 2 wird die Angabe „bis zu“ gestrichen.
4.

Nach § 9 werden die folgenden §§ 9a und 9b eingefügt:
„§ 9a
Erste Neuheit
(1) Eins nach § 9.
(2) Zwei.
§ 9b
Zweite Neuheit
Text ohne Absatz.“
5.

§ 10 wird durch den folgenden § 10 ersetzt:
„§ 10
Neufassung
Ganz neu.“
6.

Die Überschrift von § 11 wird durch die folgende Überschrift ersetzt:
„§ 11
Neu“.
7.

§ 12 Absatz 1 Satz 1 wird durch den folgenden Satz ersetzt:
„Neuer Satz nach § 99.“
8.

Dem § 13 wird der folgende Absatz 4 angefügt:
„(4) Angefügt.“
9.

In § 14 werden nach dem Wort „Bund“ die Wörter „und Länder“ eingefügt.
10.
Etwas völlig Unbekanntes passiert mit § 15.
Artikel 2
Änderung der Abgabenordnung
In § 31b Absatz 3a der Abgabenordnung in der Fassung der Bekanntmachung vom 1. Oktober 2002 (BGBl. I S. 3866; 2003 I S. 61), die zuletzt durch Artikel 1 des Gesetzes vom 3. März 2026 (BGBl. 2026 I Nr. 9) geändert worden ist, wird die Angabe „§ 50c“ durch die Angabe „§ 50a“ ersetzt.
Artikel 3
Weitere Änderung des Schwarzarbeitsbekämpfungsgesetzes
Das Schwarzarbeitsbekämpfungsgesetz, das zuletzt durch Artikel 8 dieses Gesetzes geändert worden ist,
wird wie folgt geändert:
In § 11 Absatz 1 Nummer 2 Buchstabe c wird die Angabe „Absatz 2a“ durch die Angabe „Absatz 2b“ ersetzt.
Artikel 4
Inkrafttreten
(1) Dieses Gesetz tritt vorbehaltlich des Absatzes 2 am 1. Januar 2027 in Kraft.
(2) Artikel 1 Nummer 2 Buchstabe b und Artikel 2 treten am Tag nach der Verkündung in Kraft.
(3) Artikel 3 tritt am ersten Tag des sechsten auf die Verkündung folgenden Kalendermonats in Kraft.
";

    #[test]
    fn compiles_nested_hdr_commands() {
        let e = kompiliere(ENTWURF, &reg()).unwrap();
        let ops = |art: &str| -> Vec<PatchOp> {
            e.gesetz
                .artikel
                .iter()
                .filter(|a| a.bezeichnung == art)
                .flat_map(|a| a.ops.clone())
                .collect()
        };
        let a1 = ops("Art. 1");
        assert_eq!(
            a1[0],
            PatchOp::RepealParagraf {
                enbez: "§ 3".into()
            }
        );
        assert_eq!(
            a1[1],
            PatchOp::ReplaceWords {
                enbez: "§ 8".into(),
                absatz: Some("2".into()),
                alt: "§ 5 Absatz 1".into(),
                neu: "§ 5 Absatz 1 oder 2".into()
            }
        );
        assert_eq!(
            a1[2],
            PatchOp::RepealNummer {
                enbez: "§ 8".into(),
                absatz: Some("2".into()),
                nummer: "6".into()
            }
        );
        assert_eq!(
            a1[3],
            PatchOp::RepealAbsatz {
                enbez: "§ 8".into(),
                absatz: "6".into()
            }
        );
        assert_eq!(
            a1[4],
            PatchOp::InsertAbsatz {
                enbez: "§ 8".into(),
                nach: Some("6".into()),
                absatz: "6a".into(),
                text: "(6a) Neu nach § 4.".into()
            }
        );
        assert_eq!(
            a1[5],
            PatchOp::ReplaceWords {
                enbez: "§ 9".into(),
                absatz: Some("1".into()),
                alt: "bis zu".into(),
                neu: String::new()
            }
        );
        assert_eq!(
            a1[6],
            PatchOp::InsertParagraf {
                enbez: "§ 9a".into(),
                titel: Some("Erste Neuheit".into()),
                text: "(1) Eins nach § 9. (2) Zwei.".into()
            }
        );
        assert_eq!(
            a1[7],
            PatchOp::InsertParagraf {
                enbez: "§ 9b".into(),
                titel: Some("Zweite Neuheit".into()),
                text: "Text ohne Absatz.".into()
            }
        );
        assert_eq!(
            a1[8],
            PatchOp::ReplaceParagraf {
                enbez: "§ 10".into(),
                titel: Some("Neufassung".into()),
                text: "Ganz neu.".into()
            }
        );
        assert!(
            matches!(&a1[9], PatchOp::NichtUnterstuetzt { grund, .. } if grund.contains("Überschrift"))
        );
        assert!(
            matches!(&a1[10], PatchOp::NichtUnterstuetzt { grund, .. } if grund.contains("Satzebene"))
        );
        assert_eq!(
            a1[11],
            PatchOp::InsertAbsatz {
                enbez: "§ 13".into(),
                nach: None,
                absatz: "4".into(),
                text: "(4) Angefügt.".into()
            }
        );
        assert_eq!(
            a1[12],
            PatchOp::ReplaceWords {
                enbez: "§ 14".into(),
                absatz: None,
                alt: "Bund".into(),
                neu: "Bund und Länder".into()
            }
        );
        assert!(
            matches!(&a1[13], PatchOp::NichtUnterstuetzt { grund, .. } if grund.contains("nicht erkannt"))
        );
        assert_eq!(a1.len(), 14, "{a1:#?}");
        // Art. 1 Nr. 2 Buchst. b has its own date (Art. 4 Abs. 2).
        let b = ops("Art. 1 Nr. 2 Buchst. b");
        assert_eq!(
            b,
            vec![PatchOp::ReplaceAbsatz {
                enbez: "§ 8".into(),
                absatz: "5".into(),
                text: "(5) Die Ordnungswidrigkeit kann mit einer Geldbuße bis zu fünftausend Euro geahndet werden.".into()
            }]
        );
        // Single-sentence article: the law designation is stripped from the command.
        assert_eq!(
            ops("Art. 2"),
            vec![PatchOp::ReplaceWords {
                enbez: "§ 31b".into(),
                absatz: Some("3a".into()),
                alt: "§ 50c".into(),
                neu: "§ 50a".into()
            }]
        );
        assert_eq!(
            ops("Art. 3"),
            vec![PatchOp::ReplaceWords {
                enbez: "§ 11".into(),
                absatz: Some("1".into()),
                alt: "Absatz 2a".into(),
                neu: "Absatz 2b".into()
            }]
        );
        let art = |b: &str| {
            e.gesetz
                .artikel
                .iter()
                .find(|a| a.bezeichnung == b)
                .unwrap()
        };
        assert_eq!(art("Art. 1").ziel_slug, "testg");
        assert_eq!(art("Art. 2").ziel_slug, "ao_1977");
        assert_eq!(art("Art. 3").ziel_slug, "schwarzarbg_2004");
        assert_eq!(
            art("Art. 1").inkrafttreten,
            Inkrafttreten::Stichtag("1. Januar 2027".into())
        );
        assert_eq!(
            art("Art. 1 Nr. 2 Buchst. b").inkrafttreten,
            Inkrafttreten::Stichtag("Tag nach der Verkündung".into())
        );
        assert_eq!(
            art("Art. 3").inkrafttreten,
            Inkrafttreten::Stichtag(
                "ersten Tag des sechsten auf die Verkündung folgenden Kalendermonats".into()
            )
        );
        let t: Vec<TerminArt> = e.termine.iter().map(|t| t.art).collect();
        assert_eq!(
            t,
            vec![
                TerminArt::Fest,
                TerminArt::Verkuendungsabhaengig,
                TerminArt::Verkuendungsabhaengig
            ]
        );
        assert_eq!(e.gesetz.stichtag, "Tag nach der Verkündung");
        let b = e
            .befehle
            .iter()
            .find(|b| b.gliederung == "Nr. 2 Buchst. a Doppelbuchst. aa")
            .unwrap();
        assert_eq!(b.kontext, "§ 8 Abs. 2");
        assert_eq!(b.seite, Some(3));
        // "Nummer 6 wird gestrichen." is a RepealNummer now.
        assert_eq!(e.nicht_unterstuetzt().count(), 3);
    }

    #[test]
    fn event_dependent_and_unknown_dates() {
        let v = "Artikel 1\nÄnderung des Testgesetzes\n§ 1 wird aufgehoben.\nArtikel 2\nInkrafttreten\n(1) Artikel 1 tritt an dem Tag in Kraft, an dem das Register betriebsbereit ist. Das Bundesministerium des Innern gibt den Tag des Inkrafttretens im Bundesgesetzblatt bekannt.\n(2) Im Übrigen tritt dieses Gesetz irgendwann in Kraft.";
        let e = kompiliere(v, &reg()).unwrap();
        assert_eq!(
            e.gesetz.artikel[0].inkrafttreten,
            Inkrafttreten::Ereignisabhaengig(
                "Tag, an dem das Register betriebsbereit ist; Bekanntgabe durch das Bundesministerium des Innern im Bundesgesetzblatt".into()
            )
        );
        assert_eq!(e.termine[1].art, TerminArt::NichtErkannt);
        // A law that is not in the corpus: every command stays visible, none is applied.
        let v = "Artikel 1\nÄnderung des Unbekanntengesetzes\n§ 1 wird aufgehoben.\nArtikel 2\nInkrafttreten\nDieses Gesetz tritt am Tag nach der Verkündung in Kraft.";
        let e = kompiliere(v, &reg()).unwrap();
        assert!(
            matches!(&e.gesetz.artikel[0].ops[0], PatchOp::NichtUnterstuetzt { grund, .. } if grund.contains("nicht im Korpus"))
        );
        assert_eq!(e.gesetz.artikel[0].ziel_slug, "");
    }

    #[test]
    fn unlabelled_command_runs_from_editor_notes() {
        let t = "Absatz 1 Satz 1 wird durch die folgenden Sätze ersetzt: „Satz eins. Satz zwei.“ In Absatz 1 wird in dem neuen Satz 6 das Wort „verwendet“ durch das Wort „verarbeitet“ ersetzt. In Absatz 3 werden die Sätze 3 bis 5 durch die folgenden Sätze ersetzt: „A. B.“ Die Absätze 7 und 8 werden durch folgenden Absatz 7 ersetzt: „(7) Neu.“ Absatz 9 wird Absatz 8.";
        let b = kompiliere_befehlsfolge(t, "§ 29", "Hinweis");
        let ops: Vec<&PatchOp> = b.iter().map(|b| &b.op).collect();
        assert_eq!(ops.len(), 5, "{ops:#?}");
        let grund = |i: usize| match ops[i] {
            PatchOp::NichtUnterstuetzt { grund, .. } => grund.clone(),
            o => panic!("{o:?}"),
        };
        assert!(grund(0).contains("Satzebene"));
        assert_eq!(
            ops[1],
            &PatchOp::ReplaceWords {
                enbez: "§ 29".into(),
                absatz: Some("1".into()),
                alt: "verwendet".into(),
                neu: "verarbeitet".into()
            }
        );
        assert!(grund(2).contains("Satzebene"));
        assert!(grund(3).contains("mehreren Fundstellen"));
        assert_eq!(
            ops[4],
            &PatchOp::RenumberAbsaetze {
                enbez: "§ 29".into(),
                paare: vec![("9".into(), "8".into())]
            }
        );
    }

    #[test]
    fn passive_forms_number_repeal_and_location_from_eingangssatz() {
        let t = "Artikel 1
Änderung des Testgesetzes
§ 42 des Testgesetzes vom 1. Januar 2000 (BGBl. I S. 1), das zuletzt durch Artikel 2 des Gesetzes vom 2. Februar 2020 (BGBl. I S. 2) geändert worden ist, wird wie folgt geändert:
1. Die Angabe „§ 15, § 17“ wird durch die Angabe „§ 15 oder § 17“ ersetzt.
2. Die Angabe „oder entgegen § 18“ wird gestrichen.
3. In Nummer 13 wird die Angabe „, § 26“ gestrichen.
4. Die Nummern 33 und 34 werden aufgehoben.

Artikel 2
Änderung des Testgesetzes
§ 34 Nummer 11 des Testgesetzes vom 1. Januar 2000 (BGBl. I S. 1) wird aufgehoben.

Artikel 3
Inkrafttreten
Dieses Gesetz tritt am Tag nach der Verkündung in Kraft.
";
        let e = kompiliere(t, &reg()).unwrap();
        let ops: Vec<&PatchOp> = e.befehle.iter().map(|b| &b.op).collect();
        let w = |alt: &str, neu: &str| PatchOp::ReplaceWords {
            enbez: "§ 42".into(),
            absatz: None,
            alt: alt.into(),
            neu: neu.into(),
        };
        let nr = |enbez: &str, n: &str| PatchOp::RepealNummer {
            enbez: enbez.into(),
            absatz: None,
            nummer: n.into(),
        };
        assert_eq!(
            ops,
            vec![
                &w("§ 15, § 17", "§ 15 oder § 17"),
                &w("oder entgegen § 18", ""),
                &w(", § 26", ""),
                &nr("§ 42", "33"),
                &nr("§ 42", "34"),
                &nr("§ 34", "11"),
            ]
        );
        assert!(e.gesetz.artikel.iter().all(|a| a.ziel_slug == "testg"));
        assert_eq!(e.gesetz.stichtag, VERKUENDUNG);
    }

    #[test]
    fn renumbering_and_multi_paragraph_replacement() {
        let t = "Artikel 1
Änderung des Testgesetzes
Das Testgesetz vom 1. Januar 2000 (BGBl. I S. 1) wird wie folgt geändert:
1. § 335 wird wie folgt geändert:
a) Nach Absatz 6 wird folgender Absatz 7 eingefügt:
„(7) Neu.“
b) Der bisherige Absatz 7 wird Absatz 8.
2. § 1054 wird wie folgt geändert:
a) Absatz 1 wird durch die folgenden Absätze 1 und 2 ersetzt:
„(1) Eins.
(2) Zwei.“
b) Die bisherigen Absätze 2 und 3 werden zu den Absätzen 3 und 4.
c) Der bisherige Absatz 4 wird durch den folgenden Absatz 5 ersetzt:
„(5) Fünf.“
3. In § 8 werden die Absätze 3 bis 5 durch die folgenden Absätze 3 und 4 ersetzt:
„(3) Drei.
(4) Vier.“
4. Die bisherigen Absätze 4 bis 6 des § 9 werden zu den Absätzen 5 bis 7.
5. Der bisherige § 146d wird zu § 146e.
6. Der bisherige § 7 wird zu § 7b und wird wie folgt geändert:
a) In Absatz 2 wird die Angabe „alt“ durch die Angabe „neu“ ersetzt.

Artikel 2
Inkrafttreten
Dieses Gesetz tritt am Tag nach der Verkündung in Kraft.
";
        let e = kompiliere(t, &reg()).unwrap();
        let ops: Vec<&PatchOp> = e.befehle.iter().map(|b| &b.op).collect();
        let ren = |enbez: &str, p: &[(&str, &str)]| PatchOp::RenumberAbsaetze {
            enbez: enbez.into(),
            paare: p
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect(),
        };
        let rep = |enbez: &str, a: &str, text: &str| PatchOp::ReplaceAbsatz {
            enbez: enbez.into(),
            absatz: a.into(),
            text: text.into(),
        };
        let ins = |enbez: &str, nach: &str, a: &str, text: &str| PatchOp::InsertAbsatz {
            enbez: enbez.into(),
            nach: Some(nach.into()),
            absatz: a.into(),
            text: text.into(),
        };
        // Renumbering runs before the insertion that takes the old number; for § 1054 the
        // highest renumbering first.
        assert_eq!(ops[0], &ren("§ 335", &[("7", "8")]));
        assert_eq!(ops[1], &ins("§ 335", "6", "7", "(7) Neu."));
        assert_eq!(ops[2], &rep("§ 1054", "1", "(1) Eins."));
        assert_eq!(ops[3], &ren("§ 1054", &[("4", "5")]));
        assert_eq!(ops[4], &ren("§ 1054", &[("2", "3"), ("3", "4")]));
        assert_eq!(ops[5], &ins("§ 1054", "1", "2", "(2) Zwei."));
        assert_eq!(ops[6], &rep("§ 1054", "5", "(5) Fünf."));
        assert_eq!(ops[7], &rep("§ 8", "3", "(3) Drei."));
        assert_eq!(ops[8], &rep("§ 8", "4", "(4) Vier."));
        assert_eq!(
            ops[9],
            &PatchOp::RepealAbsatz {
                enbez: "§ 8".into(),
                absatz: "5".into()
            }
        );
        let grund = |o: &PatchOp| match o {
            PatchOp::NichtUnterstuetzt { grund, .. } => grund.clone(),
            o => panic!("{o:?}"),
        };
        // "des § 9" after the paragraphs is not a supported location form.
        assert!(matches!(ops[10], PatchOp::NichtUnterstuetzt { .. }));
        assert!(grund(ops[11]).contains("Umnummerierung"));
        assert!(grund(ops[12]).contains("Umnummerierung"));
        assert_eq!(
            ops[13],
            &PatchOp::ReplaceWords {
                enbez: "§ 7".into(),
                absatz: Some("2".into()),
                alt: "alt".into(),
                neu: "neu".into()
            }
        );
        assert_eq!(ops.len(), 14, "{ops:#?}");
        assert_eq!(bereich("3a", "3c"), ["3a", "3b", "3c"]);
        assert_eq!(
            liste_mit_bereich("1, 2 und 4 bis 6"),
            ["1", "2", "4", "5", "6"]
        );
    }

    #[test]
    fn list_labels_follow_their_sequence() {
        // A wrapped date line ("1. Januar 2027") is not a list label.
        assert!(label_lesen("1. Januar 2027 in Kraft").is_none());
        assert_eq!(
            label_lesen("bb) Nummer 6 wird gestrichen."),
            Some((
                Ebene::Doppel,
                "bb".into(),
                Some("Nummer 6 wird gestrichen.".into())
            ))
        );
        assert!(label_lesen("ab) x").is_none());
        assert!(folgt(Ebene::Nummer, Some("6"), "6a"));
        assert!(folgt(Ebene::Nummer, Some("6a"), "7"));
        assert!(!folgt(Ebene::Nummer, Some("6"), "8"));
        assert!(folgt(Ebene::Buchstabe, Some("a"), "b"));
        assert_eq!(
            bezuege("Die Artikel 10, 17, 19 und 23 Absatz 10").unwrap(),
            vec!["Art. 10", "Art. 17", "Art. 19", "Art. 23 Abs. 10"]
        );
        assert_eq!(
            bezuege("Artikel 13 Nummer 2 bis 4").unwrap(),
            vec!["Art. 13 Nr. 2–4"]
        );
        assert_eq!(
            bezuege("Artikel 2 Nummer 3 und 5").unwrap(),
            vec!["Art. 2 Nr. 3", "Art. 2 Nr. 5"]
        );
    }
}
