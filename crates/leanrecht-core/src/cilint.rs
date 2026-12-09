//! `ci-lint`: checks a bill against the whole corpus, one Stichtag at a time.
//!
//! * **Stichtag-atomic**: all articles in force on the same day are applied together, on top of
//!   the state of the previous Stichtag; event-dependent rules are never applied.
//! * **Forward**: every citation in a unit the bill has touched so far is re-extracted from its
//!   new wording and checked against the new state.
//! * **Reverse blast radius**: every citation in an unchanged unit of any of the 6,153 laws that
//!   names a unit the batch touched is re-checked. A name/abbreviation prefilter
//!   ([`GesetzRegistry::nadeln`]) skips units that cannot cite the target laws.
//!
//! The delta between the broken citations before and after each batch gives the three buckets:
//! `behobene_bestandsfehler`, `neu_eingefuehrte_fehler` and `unentscheidbar`.

use crate::citations::GesetzRegistry;
use crate::gii::sha256_hex;
use crate::hdr::{self, VERKUENDUNG};
use crate::lean_gen;
use crate::model::{
    Absatz, EinheitStatus, NormEinheit, NormIndex, Pfad, PruefStatus, Verweis, pruefe_verweis_in,
};
use crate::patch::{
    Aenderungsartikel, Aenderungsgesetz, FixtureQuelle, Inkrafttreten, PatchOp, anwende_op,
};
use crate::sanctions::{
    Korpus, Stelle, allgemeine_funktion, extrahiere_an, ohne_hinweise, stellen_der_einheit,
    verweis_aus,
};
use anyhow::{Context, Result};
use rayon::prelude::*;
use regex::{Regex, RegexBuilder};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::time::Instant;

/// The legal state at one Stichtag: the corpus plus the documents the bill has changed so far.
#[derive(Clone)]
pub struct Stand<'a> {
    pub basis: &'a Korpus,
    pub geaendert: HashMap<String, NormIndex>,
}

impl<'a> Stand<'a> {
    pub fn neu(basis: &'a Korpus) -> Self {
        Self {
            basis,
            geaendert: HashMap::new(),
        }
    }

    pub fn get(&self, slug: &str) -> Option<&NormIndex> {
        self.geaendert.get(slug).or_else(|| self.basis.get(slug))
    }

    pub fn status(&self, v: &Verweis) -> PruefStatus {
        match v.ziel_slug.as_deref().and_then(|s| self.get(s)) {
            Some(idx) => pruefe_verweis_in(idx, v),
            None => PruefStatus::DatenlageOffen,
        }
    }
}

/// Where a citation stands and what it names.
pub type Schluessel = (String, String, String, String, String, String);

pub fn schluessel(v: &Verweis) -> Schluessel {
    (
        v.quelle.gii_slug.clone(),
        v.quelle.einheit.clone(),
        v.quelle.pfad.anzeige(),
        v.ziel_slug.clone().unwrap_or_default(),
        v.ziel_einheit.clone(),
        v.ziel_pfad.anzeige(),
    )
}

/// Resolved citations of the first active unit `enbez` (deduplicated, in text order).
pub fn verweise_der_einheit(idx: &NormIndex, enbez: &str, reg: &GesetzRegistry) -> Vec<Verweis> {
    // Same unit the patch engine edits (the first of that designation); repealed text cites nothing.
    let Some(e) = idx
        .einheit(enbez)
        .filter(|e| e.status == EinheitStatus::Aktiv)
    else {
        return Vec::new();
    };
    let mut gesehen = BTreeSet::new();
    verweise_aus(idx, e, reg, |_| true, true)
        .into_iter()
        .filter(|v| gesehen.insert(schluessel(v)))
        .collect()
}

/// Resolved citations of unit `e` whose target law passes `ziel`. Paragraphs, numbers and
/// letters first; then, if `ganz`, the whole unit text for citations of *other* laws that sit
/// outside the paragraph structure (dash lists in an Eingangsformel, for instance). The second
/// pass keeps a citation only if no structured passage already has the same target and wording,
/// and never adds same-law citations, whose relative designations need the paragraph context.
pub fn verweise_aus(
    idx: &NormIndex,
    e: &NormEinheit,
    reg: &GesetzRegistry,
    ziel: impl Fn(&str) -> bool,
    ganz: bool,
) -> Vec<Verweis> {
    let mut out = Vec::new();
    let mut gefunden = BTreeSet::new();
    for st in stellen_der_einheit(e) {
        let text = ohne_hinweise(st.text());
        for r in extrahiere_an(&st, &text, reg, &idx.gii_slug) {
            if r.ziel_slug.as_deref().is_some_and(&ziel) {
                let v = verweis_aus(idx, &st, &text, &r, allgemeine_funktion(&r));
                gefunden.insert(fund_schluessel(&v));
                out.push(v);
            }
        }
    }
    if !ganz {
        return out;
    }
    let absatz = Absatz {
        label: String::new(),
        status: EinheitStatus::Aktiv,
        text: String::new(),
        eigentext: e.text.clone(),
        byte_span: e.byte_span,
        nummern: Vec::new(),
        rueckverweisungsklausel: None,
        listen_einleitungen: Vec::new(),
    };
    let st = Stelle {
        einheit: e,
        absatz: &absatz,
        nummer: None,
        buchstabe: None,
    };
    let text = ohne_hinweise(st.text());
    for r in extrahiere_an(&st, &text, reg, &idx.gii_slug) {
        let Some(z) = r.ziel_slug.as_deref() else {
            continue;
        };
        if z == idx.gii_slug || !ziel(z) {
            continue;
        }
        let mut v = verweis_aus(idx, &st, &text, &r, allgemeine_funktion(&r));
        if gefunden.insert(fund_schluessel(&v)) {
            v.quelle.pfad = Pfad::default();
            out.push(v);
        }
    }
    out
}

fn fund_schluessel(v: &Verweis) -> (Option<String>, String, String, String) {
    (
        v.ziel_slug.clone(),
        v.ziel_einheit.clone(),
        v.ziel_pfad.anzeige(),
        v.fundtext.clone(),
    )
}

// ---------------------------------------------------------------------------------------------
// Reverse index with prefilter
// ---------------------------------------------------------------------------------------------

fn nadel_muster(n: &str) -> String {
    regex::escape(n)
        .replace(' ', r"\s+")
        .replace(r"\-", "[-–‑—]")
}

/// Prefilter for citations of `ziele`: case-insensitive law names, case-sensitive abbreviations.
pub struct Vorfilter {
    namen: Option<Regex>,
    kuerzel: Option<Regex>,
    pub nadeln: usize,
}

impl Vorfilter {
    pub fn neu(reg: &GesetzRegistry, ziele: &BTreeSet<String>) -> Self {
        let mut namen = BTreeSet::new();
        let mut kuerzel = BTreeSet::new();
        for z in ziele {
            let (n, k) = reg.nadeln(z);
            namen.extend(n);
            kuerzel.extend(k);
        }
        let bau = |ns: &BTreeSet<String>, ci: bool| {
            (!ns.is_empty()).then(|| {
                let alt: Vec<String> = ns.iter().map(|n| nadel_muster(n)).collect();
                RegexBuilder::new(&alt.join("|"))
                    .case_insensitive(ci)
                    .size_limit(64 << 20)
                    .build()
                    .expect("Vorfilter")
            })
        };
        Self {
            nadeln: namen.len() + kuerzel.len(),
            namen: bau(&namen, true),
            kuerzel: bau(&kuerzel, false),
        }
    }

    /// Number of needle occurrences (names and abbreviations counted separately).
    pub fn anzahl(&self, text: &str) -> usize {
        self.kuerzel
            .as_ref()
            .map_or(0, |r| r.find_iter(text).count())
            + self.namen.as_ref().map_or(0, |r| r.find_iter(text).count())
    }

    pub fn trifft(&self, text: &str) -> bool {
        self.kuerzel.as_ref().is_some_and(|r| r.is_match(text))
            || self.namen.as_ref().is_some_and(|r| r.is_match(text))
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct RueckInfo {
    pub zielgesetze: Vec<String>,
    pub nadeln: usize,
    pub dokumente: usize,
    pub einheiten: usize,
    /// Units that passed the prefilter (all units of the target laws included).
    pub einheiten_gescannt: usize,
    pub verweise: usize,
    pub vorfilter: bool,
}

/// Every resolved citation in the corpus whose target law is one of `ziele`.
pub fn rueck_index(
    k: &Korpus,
    ziele: &BTreeSet<String>,
    vorfilter: bool,
) -> (Vec<Verweis>, RueckInfo) {
    let f = Vorfilter::neu(&k.registry, ziele);
    let teile: Vec<(usize, usize, Vec<Verweis>)> = k
        .dokumente
        .par_iter()
        .map(|d| {
            let eigen = ziele.contains(&d.gii_slug);
            let mut n = 0;
            let mut gescannt = 0;
            let mut out = Vec::new();
            for e in d
                .einheiten
                .iter()
                .filter(|e| e.status == EinheitStatus::Aktiv)
            {
                n += 1;
                if !eigen && vorfilter && !f.trifft(&e.text) {
                    continue;
                }
                gescannt += 1;
                // Whole-text pass only where a name or abbreviation of a target law lies outside
                // the structured passages (always in the control run without prefilter).
                let ganz = !vorfilter
                    || f.anzahl(&e.text)
                        > stellen_der_einheit(e)
                            .iter()
                            .map(|st| f.anzahl(st.text()))
                            .sum::<usize>();
                out.extend(verweise_aus(d, e, &k.registry, |z| ziele.contains(z), ganz));
            }
            (n, gescannt, out)
        })
        .collect();
    let mut info = RueckInfo {
        zielgesetze: ziele.iter().cloned().collect(),
        nadeln: f.nadeln,
        dokumente: k.dokumente.len(),
        vorfilter,
        ..RueckInfo::default()
    };
    let mut verweise = Vec::new();
    let mut gesehen = BTreeSet::new();
    for (n, g, vs) in teile {
        info.einheiten += n;
        info.einheiten_gescannt += g;
        for v in vs {
            if gesehen.insert(schluessel(&v)) {
                verweise.push(v);
            }
        }
    }
    info.verweise = verweise.len();
    (verweise, info)
}

// ---------------------------------------------------------------------------------------------
// Stichtage
// ---------------------------------------------------------------------------------------------

const MONATE: [&str; 12] = [
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];

/// "1. Januar 2027" → (2027, 1, 1).
pub fn datum(s: &str) -> Option<(u32, u32, u32)> {
    let mut w = s.split_whitespace();
    let tag: u32 = w.next()?.trim_end_matches('.').parse().ok()?;
    let monat = MONATE.iter().position(|m| Some(*m) == w.next())? as u32 + 1;
    let jahr: u32 = w.next()?.parse().ok()?;
    Some((jahr, monat, tag))
}

/// Order of the Stichtage: the day after promulgation first, then other promulgation-relative
/// days in order of appearance, then fixed dates chronologically. Assumption (reported): the
/// bill is promulgated before its first fixed date.
pub fn stichtage(g: &Aenderungsgesetz) -> Vec<String> {
    let mut tage: Vec<String> = Vec::new();
    for a in &g.artikel {
        if let Inkrafttreten::Stichtag(t) = &a.inkrafttreten
            && !tage.contains(t)
        {
            tage.push(t.clone());
        }
    }
    let rang = |t: &String| -> (u8, (u32, u32, u32), usize) {
        let pos = tage.iter().position(|x| x == t).unwrap_or(0);
        if t == VERKUENDUNG {
            (0, (0, 0, 0), pos)
        } else if let Some(d) = datum(t) {
            (2, d, pos)
        } else {
            (1, (0, 0, 0), pos)
        }
    };
    let mut sortiert = tage.clone();
    sortiert.sort_by_key(|t| rang(t));
    sortiert
}

// ---------------------------------------------------------------------------------------------
// Report types
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Richtung {
    Vorwaerts,
    Rueckwaerts,
    Befehl,
}

#[derive(Debug, Clone, Serialize)]
pub struct Fehler {
    pub stichtag: String,
    pub richtung: Richtung,
    pub quelle: String,
    pub quelle_slug: String,
    pub ziel: String,
    pub ziel_slug: Option<String>,
    pub fundtext: String,
    /// `None`: the citation does not exist in that state (wording replaced or unit inserted).
    pub status_vorher: Option<PruefStatus>,
    pub status_nachher: Option<PruefStatus>,
    /// Articles whose commands touched the citing or the cited unit.
    pub ursache: Vec<String>,
    pub hinweis: String,
    #[serde(skip)]
    pub schluessel: Option<Schluessel>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Unentscheidbar {
    pub bezeichnung: String,
    pub art: &'static str,
    pub betrifft: Vec<String>,
    pub grund: String,
    pub artikel_im_entwurf: Vec<String>,
    pub befehle_im_entwurf: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct BatchBericht {
    pub stichtag: String,
    pub artikel: Vec<String>,
    pub befehle: usize,
    pub geaenderte_einheiten: Vec<String>,
    pub vorwaerts_verweise_vorher: usize,
    pub vorwaerts_verweise_nachher: usize,
    pub rueckwaerts_verweise: usize,
    pub rueckwaerts_gesetze: usize,
    pub behoben: usize,
    pub neu: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct EntwurfInfo {
    pub pfad: String,
    pub sha256: String,
    pub format: &'static str,
    pub drucksache: String,
    pub titel: Option<String>,
    pub quelle: Option<FixtureQuelle>,
    pub hinweis: String,
    pub artikel: usize,
    pub befehle: usize,
    pub nicht_unterstuetzt: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Zusammenfassung {
    pub behobene_bestandsfehler: usize,
    pub neu_eingefuehrte_fehler: usize,
    pub unentscheidbar: usize,
    pub ergebnis: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct CiBericht {
    pub werkzeug: String,
    pub entwurf: EntwurfInfo,
    pub korpus_dokumente: usize,
    pub annahmen: Vec<String>,
    pub zusammenfassung: Zusammenfassung,
    pub stichtage: Vec<BatchBericht>,
    pub behobene_bestandsfehler: Vec<Fehler>,
    pub neu_eingefuehrte_fehler: Vec<Fehler>,
    pub unentscheidbar: Vec<Unentscheidbar>,
    pub rueckwaertsindex: RueckInfo,
    pub zertifikat: Option<String>,
    pub dauer_ms: BTreeMap<&'static str, u128>,
}

// ---------------------------------------------------------------------------------------------
// Bill loading
// ---------------------------------------------------------------------------------------------

/// A `.json` fixture or HdR prose (anything else), compiled through [`hdr`].
pub fn entwurf_laden(pfad: &Path, reg: &GesetzRegistry) -> Result<(Aenderungsgesetz, EntwurfInfo)> {
    let bytes = std::fs::read(pfad).with_context(|| format!("{}", pfad.display()))?;
    let sha256 = sha256_hex(&bytes);
    let (g, format, nicht) = if pfad.extension().is_some_and(|e| e == "json") {
        let g = Aenderungsgesetz::laden(pfad)?;
        let n = g
            .artikel
            .iter()
            .flat_map(|a| &a.ops)
            .filter(|o| matches!(o, PatchOp::NichtUnterstuetzt { .. }))
            .count();
        (g, "json", n)
    } else {
        let (e, _) = hdr::kompiliere_datei(pfad, reg)?;
        let n = e.nicht_unterstuetzt().count();
        (e.gesetz, "hdr-prosa", n)
    };
    let info = EntwurfInfo {
        pfad: pfad.display().to_string(),
        sha256,
        format,
        drucksache: g.drucksache.clone(),
        titel: g.titel.clone(),
        quelle: g.quelle.clone(),
        hinweis: g.hinweis.clone(),
        artikel: g.artikel.len(),
        befehle: g.artikel.iter().map(|a| a.ops.len()).sum(),
        nicht_unterstuetzt: nicht,
    };
    Ok((g, info))
}

// ---------------------------------------------------------------------------------------------
// Lint
// ---------------------------------------------------------------------------------------------

/// One applied Stichtag batch: the states around it and the citations that were compared.
pub struct BatchLauf<'a> {
    pub stichtag: String,
    /// Designations of the articles in force on this day.
    pub artikel: Vec<String>,
    pub vorher: Stand<'a>,
    pub nachher: Stand<'a>,
    /// Units touched in this batch.
    pub beruehrt: BTreeSet<(String, String)>,
    /// Units touched up to and including this batch.
    pub beruehrt_kumuliert: BTreeSet<(String, String)>,
    pub vorwaerts_vorher: Vec<Verweis>,
    pub vorwaerts_nachher: Vec<Verweis>,
    pub rueckwaerts: Vec<Verweis>,
}

pub struct CiLauf<'a> {
    pub korpus: &'a Korpus,
    pub bericht: CiBericht,
    pub batches: Vec<BatchLauf<'a>>,
    pub gesetz: Aenderungsgesetz,
    pub rueck: Vec<Verweis>,
}

fn anzeige_einheit(stand: &Stand, slug: &str, enbez: &str) -> String {
    let jurabk = stand.get(slug).map(|d| d.jurabk.as_str()).unwrap_or(slug);
    format!("{jurabk} {enbez}")
}

fn fehler_aus(
    v: &Verweis,
    stichtag: &str,
    richtung: Richtung,
    vorher: Option<PruefStatus>,
    nachher: Option<PruefStatus>,
    ursache: Vec<String>,
    hinweis: String,
) -> Fehler {
    Fehler {
        stichtag: stichtag.to_string(),
        richtung,
        quelle: v.quelle.anzeige(),
        quelle_slug: v.quelle.gii_slug.clone(),
        ziel: v.ziel_anzeige(),
        ziel_slug: v.ziel_slug.clone(),
        fundtext: v.fundtext.clone(),
        status_vorher: vorher,
        status_nachher: nachher,
        ursache,
        hinweis,
        schluessel: Some(schluessel(v)),
    }
}

fn unentscheidbar(g: &Aenderungsgesetz) -> Vec<Unentscheidbar> {
    let offen = |i: &Inkrafttreten| !matches!(i, Inkrafttreten::Stichtag(_));
    let mut out = Vec::new();
    match &g.inkrafttretensvorschrift {
        Some(v) => {
            for a in v.absaetze.iter().filter(|a| offen(&a.inkrafttreten)) {
                let arts: Vec<&Aenderungsartikel> = g
                    .artikel
                    .iter()
                    .filter(|x| x.inkrafttreten == a.inkrafttreten)
                    .collect();
                let (art, grund) = match &a.inkrafttreten {
                    Inkrafttreten::Ereignisabhaengig(e) => ("ereignisabhaengig", e.clone()),
                    Inkrafttreten::NichtErkannt(t) => ("inkrafttreten_nicht_erkannt", t.clone()),
                    Inkrafttreten::Stichtag(_) => unreachable!(),
                };
                out.push(Unentscheidbar {
                    bezeichnung: if a.absatz.is_empty() {
                        v.artikel.clone()
                    } else {
                        format!("{} Abs. {}", v.artikel, a.absatz)
                    },
                    art,
                    betrifft: a.betrifft.clone(),
                    grund,
                    artikel_im_entwurf: arts.iter().map(|x| x.bezeichnung.clone()).collect(),
                    befehle_im_entwurf: arts.iter().map(|x| x.ops.len()).sum(),
                });
            }
            // Articles whose rule is not in the Inkrafttretensvorschrift (e.g. unreadable).
            for x in g.artikel.iter().filter(|x| {
                offen(&x.inkrafttreten)
                    && !v
                        .absaetze
                        .iter()
                        .any(|a| a.inkrafttreten == x.inkrafttreten)
            }) {
                out.push(artikel_unentscheidbar(x));
            }
        }
        None => out.extend(
            g.artikel
                .iter()
                .filter(|x| offen(&x.inkrafttreten))
                .map(artikel_unentscheidbar),
        ),
    }
    out
}

fn artikel_unentscheidbar(x: &Aenderungsartikel) -> Unentscheidbar {
    let (art, grund) = match &x.inkrafttreten {
        Inkrafttreten::Ereignisabhaengig(e) => ("ereignisabhaengig", e.clone()),
        Inkrafttreten::NichtErkannt(t) => ("inkrafttreten_nicht_erkannt", t.clone()),
        Inkrafttreten::Stichtag(t) => ("stichtag", t.clone()),
    };
    Unentscheidbar {
        bezeichnung: x.bezeichnung.clone(),
        art,
        betrifft: vec![x.bezeichnung.clone()],
        grund,
        artikel_im_entwurf: vec![x.bezeichnung.clone()],
        befehle_im_entwurf: x.ops.len(),
    }
}

pub fn lint<'a>(
    k: &'a Korpus,
    g: Aenderungsgesetz,
    entwurf: EntwurfInfo,
    vorfilter: bool,
) -> CiLauf<'a> {
    let mut dauer = BTreeMap::new();
    let t = Instant::now();
    let ziele: BTreeSet<String> = g
        .artikel
        .iter()
        .filter(|a| !a.ziel_slug.is_empty() && k.get(&a.ziel_slug).is_some())
        .map(|a| a.ziel_slug.clone())
        .collect();
    let (rueck, rueck_info) = rueck_index(k, &ziele, vorfilter);
    dauer.insert("rueckwaertsindex", t.elapsed().as_millis());

    let t = Instant::now();
    let reg = &k.registry;
    let mut stand = Stand::neu(k);
    let mut beruehrt_kum: BTreeSet<(String, String)> = BTreeSet::new();
    let mut verursacher: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    let mut behoben: Vec<Fehler> = Vec::new();
    let mut neu: Vec<Fehler> = Vec::new();
    let mut offen = unentscheidbar(&g);
    let mut batch_berichte = Vec::new();
    let mut batches = Vec::new();
    for tag in stichtage(&g) {
        let artikel: Vec<&Aenderungsartikel> = g
            .artikel
            .iter()
            .filter(|a| matches!(&a.inkrafttreten, Inkrafttreten::Stichtag(t) if *t == tag))
            .collect();
        let vorher = stand.clone();
        let mut beruehrt = BTreeSet::new();
        let mut befehle = 0;
        for a in &artikel {
            for op in &a.ops {
                befehle += 1;
                match op {
                    PatchOp::NichtUnterstuetzt { raw_text, grund } => {
                        offen.push(Unentscheidbar {
                            bezeichnung: a.bezeichnung.clone(),
                            art: "befehl_nicht_unterstuetzt",
                            betrifft: vec![a.bezeichnung.clone()],
                            grund: grund.clone(),
                            artikel_im_entwurf: vec![raw_text.clone()],
                            befehle_im_entwurf: 1,
                        });
                        continue;
                    }
                    PatchOp::EventDependentUndecidable { .. } => continue,
                    _ => {}
                }
                let Some(basis) = stand.get(&a.ziel_slug).cloned() else {
                    neu.push(Fehler {
                        stichtag: tag.clone(),
                        richtung: Richtung::Befehl,
                        quelle: a.bezeichnung.clone(),
                        quelle_slug: a.ziel_slug.clone(),
                        ziel: a.ziel_slug.clone(),
                        ziel_slug: None,
                        fundtext: format!("{op:?}"),
                        status_vorher: None,
                        status_nachher: None,
                        ursache: vec![a.bezeichnung.clone()],
                        hinweis: format!("Zielgesetz „{}“ nicht im Korpus", a.ziel_slug),
                        schluessel: None,
                    });
                    continue;
                };
                let doc = stand.geaendert.entry(a.ziel_slug.clone()).or_insert(basis);
                match anwende_op(doc, op) {
                    Ok(()) => {
                        if let Some((enbez, _)) = op.ort() {
                            let key = (a.ziel_slug.clone(), enbez.to_string());
                            let u = verursacher.entry(key.clone()).or_default();
                            if !u.contains(&a.bezeichnung) {
                                u.push(a.bezeichnung.clone());
                            }
                            beruehrt.insert(key);
                        }
                    }
                    Err(e) => neu.push(Fehler {
                        stichtag: tag.clone(),
                        richtung: Richtung::Befehl,
                        quelle: a.bezeichnung.clone(),
                        quelle_slug: a.ziel_slug.clone(),
                        ziel: op
                            .ort()
                            .map(|(e, abs)| match abs {
                                Some(x) => format!("{e} Abs. {x}"),
                                None => e.to_string(),
                            })
                            .unwrap_or_default(),
                        ziel_slug: Some(a.ziel_slug.clone()),
                        fundtext: format!("{op:?}").chars().take(240).collect(),
                        status_vorher: None,
                        status_nachher: None,
                        ursache: vec![a.bezeichnung.clone()],
                        hinweis: format!("{e:#}"),
                        schluessel: None,
                    }),
                }
            }
        }
        beruehrt_kum.extend(beruehrt.iter().cloned());

        // Forward: all units touched so far, before and after this batch.
        let vorwaerts = |s: &Stand| -> Vec<Verweis> {
            beruehrt_kum
                .iter()
                .filter_map(|(slug, enbez)| s.get(slug).map(|d| (d, enbez)))
                .flat_map(|(d, enbez)| verweise_der_einheit(d, enbez, reg))
                .collect()
        };
        let fw_vorher = vorwaerts(&vorher);
        let fw_nachher = vorwaerts(&stand);
        // Reverse: unchanged units citing a unit touched in this batch.
        let rw: Vec<Verweis> = rueck
            .iter()
            .filter(|v| {
                beruehrt.contains(&(
                    v.ziel_slug.clone().unwrap_or_default(),
                    v.ziel_einheit.clone(),
                )) && !beruehrt_kum.contains(&(v.quelle.gii_slug.clone(), v.quelle.einheit.clone()))
            })
            .cloned()
            .collect();
        let gebrochen = |s: &Stand,
                         vs: &[(&Verweis, Richtung)]|
         -> BTreeMap<Schluessel, (Verweis, Richtung, PruefStatus)> {
            vs.iter()
                .filter_map(|(v, r)| {
                    let st = s.status(v);
                    st.ist_bruch()
                        .then(|| (schluessel(v), ((*v).clone(), *r, st)))
                })
                .collect()
        };
        fn alle<'v>(fw: &'v [Verweis], rw: &'v [Verweis]) -> Vec<(&'v Verweis, Richtung)> {
            fw.iter()
                .map(|v| (v, Richtung::Vorwaerts))
                .chain(rw.iter().map(|v| (v, Richtung::Rueckwaerts)))
                .collect()
        }
        let fw_v = alle(&fw_vorher, &rw);
        let fw_n = alle(&fw_nachher, &rw);
        let vor = gebrochen(&vorher, &fw_v);
        let nach = gebrochen(&stand, &fw_n);
        let status_in = |s: &Stand, liste: &[(&Verweis, Richtung)], key: &Schluessel| {
            liste
                .iter()
                .find(|(v, _)| schluessel(v) == *key)
                .map(|(v, _)| s.status(v))
        };
        let ursache = |v: &Verweis, r: Richtung| -> Vec<String> {
            let key = match r {
                Richtung::Rueckwaerts => (
                    v.ziel_slug.clone().unwrap_or_default(),
                    v.ziel_einheit.clone(),
                ),
                _ => (v.quelle.gii_slug.clone(), v.quelle.einheit.clone()),
            };
            verursacher.get(&key).cloned().unwrap_or_default()
        };
        let mut n_behoben = 0;
        let mut n_neu = 0;
        for (key, (v, r, st)) in &vor {
            if nach.contains_key(key) {
                continue;
            }
            let danach = status_in(&stand, &fw_n, key);
            let hinweis = match danach {
                None => {
                    // What the new wording at the same place cites in the same law instead.
                    let ersatz: Vec<String> = fw_nachher
                        .iter()
                        .filter(|w| {
                            w.quelle.gii_slug == v.quelle.gii_slug
                                && w.quelle.einheit == v.quelle.einheit
                                && w.quelle.pfad == v.quelle.pfad
                                && w.ziel_slug == v.ziel_slug
                        })
                        .map(|w| format!("{} ({:?})", w.ziel_anzeige(), stand.status(w)))
                        .collect();
                    if ersatz.is_empty() {
                        "Verweis entfällt mit der Neufassung der zitierenden Stelle".into()
                    } else {
                        format!(
                            "Verweis entfällt mit der Neufassung; die Stelle zitiert jetzt {}",
                            ersatz.join(", ")
                        )
                    }
                }
                Some(s) => format!("Ziel nach dem Stichtag: {s:?}"),
            };
            n_behoben += 1;
            behoben.push(fehler_aus(
                v,
                &tag,
                *r,
                Some(*st),
                danach,
                ursache(v, *r),
                hinweis,
            ));
        }
        for (key, (v, r, st)) in &nach {
            if vor.contains_key(key) {
                continue;
            }
            let davor = status_in(&vorher, &fw_v, key);
            let hinweis = match (r, davor) {
                (Richtung::Rueckwaerts, _) => format!(
                    "unveränderte Vorschrift zitiert eine vom Entwurf geänderte Stelle; Ziel jetzt {st:?}"
                ),
                (_, None) => format!("neuer Verweis im Entwurfswortlaut; Ziel {st:?}"),
                (_, Some(s)) => format!("Ziel vorher {s:?}, jetzt {st:?}"),
            };
            n_neu += 1;
            neu.push(fehler_aus(
                v,
                &tag,
                *r,
                davor,
                Some(*st),
                ursache(v, *r),
                hinweis,
            ));
        }
        let rueck_gesetze: BTreeSet<&str> = rw.iter().map(|v| v.quelle.gii_slug.as_str()).collect();
        batch_berichte.push(BatchBericht {
            stichtag: tag.clone(),
            artikel: artikel.iter().map(|a| a.bezeichnung.clone()).collect(),
            befehle,
            geaenderte_einheiten: beruehrt
                .iter()
                .map(|(s, e)| anzeige_einheit(&stand, s, e))
                .collect(),
            vorwaerts_verweise_vorher: fw_vorher.len(),
            vorwaerts_verweise_nachher: fw_nachher.len(),
            rueckwaerts_verweise: rw.len(),
            rueckwaerts_gesetze: rueck_gesetze.len(),
            behoben: n_behoben,
            neu: n_neu,
        });
        batches.push(BatchLauf {
            stichtag: tag.clone(),
            artikel: artikel.iter().map(|a| a.bezeichnung.clone()).collect(),
            vorher,
            nachher: stand.clone(),
            beruehrt,
            beruehrt_kumuliert: beruehrt_kum.clone(),
            vorwaerts_vorher: fw_vorher,
            vorwaerts_nachher: fw_nachher,
            rueckwaerts: rw,
        });
    }
    dauer.insert("stichtage", t.elapsed().as_millis());

    let zusammenfassung = Zusammenfassung {
        behobene_bestandsfehler: behoben.len(),
        neu_eingefuehrte_fehler: neu.len(),
        unentscheidbar: offen.len(),
        ergebnis: if neu.is_empty() {
            "bestanden"
        } else {
            "fehlgeschlagen"
        },
    };
    let bericht = CiBericht {
        werkzeug: format!("leanrecht {}", env!("CARGO_PKG_VERSION")),
        entwurf,
        korpus_dokumente: k.dokumente.len(),
        annahmen: vec![
            "Stichtage: „Tag nach der Verkündung“ zuerst, dann weitere verkündungsabhängige Tage in Textreihenfolge, dann feste Daten chronologisch (Annahme: Verkündung vor dem ersten festen Datum).".into(),
            "Alle Artikel desselben Stichtags werden gemeinsam angewendet, bevor geprüft wird; ereignisabhängige oder unlesbare Inkrafttretensregeln werden nie angewendet (unentscheidbar).".into(),
            "Fehler sind Verweise mit Status ZielFehlt oder ZielAufgehoben; Datenlage offen (unvollständige Dokumente, statische Verweise, Satzebene) zählt nie als Fehler.".into(),
            "Rückwärtsprüfung: Vorfilter über alle Namen und Abkürzungen der Zielgesetze aus der Registry; Einheiten ohne Treffer können die Zielgesetze nicht zitieren.".into(),
        ],
        zusammenfassung,
        stichtage: batch_berichte,
        behobene_bestandsfehler: behoben,
        neu_eingefuehrte_fehler: neu,
        unentscheidbar: offen,
        rueckwaertsindex: rueck_info,
        zertifikat: None,
        dauer_ms: dauer,
    };
    CiLauf {
        korpus: k,
        bericht,
        batches,
        gesetz: g,
        rueck,
    }
}

// ---------------------------------------------------------------------------------------------
// Lean certificate
// ---------------------------------------------------------------------------------------------

pub const MARKER_CI: &str = "-- leanrecht:generated (ci-lint)";

/// Lean's list semantics for `Rechtsstand.verweise` (mirrors `anwendeAufVerweise`).
fn ohne_einheit(l: &mut Vec<Verweis>, slug: &str, enbez: &str) {
    l.retain(|v| !(v.quelle.gii_slug == slug && v.quelle.einheit == enbez));
}

/// Mirrors Lean's `gebrochen`, `behoben` and `neuGebrochen` for one batch.
fn lean_delta(
    l0: &[Verweis],
    s0: &Stand,
    l1: &[Verweis],
    s1: &Stand,
) -> (Vec<Verweis>, Vec<Verweis>) {
    let geb = |l: &[Verweis], s: &Stand| -> Vec<Verweis> {
        l.iter()
            .filter(|v| s.status(v).ist_bruch())
            .cloned()
            .collect()
    };
    let g0 = geb(l0, s0);
    let g1 = geb(l1, s1);
    let fehlt_in = |v: &Verweis, l: &[Verweis]| !l.iter().any(|w| schluessel(w) == schluessel(v));
    (
        g0.iter().filter(|v| fehlt_in(v, &g1)).cloned().collect(),
        g1.iter().filter(|v| fehlt_in(v, &g0)).cloned().collect(),
    )
}

fn stelle_lean(l: &[Verweis]) -> String {
    let paare: Vec<String> = l
        .iter()
        .map(|v| {
            format!(
                "({}, {})",
                lean_gen::lean_str(&format!("{} {}", v.quelle.gii_slug, v.quelle.einheit)),
                lean_gen::lean_str(&format!(
                    "{} {}",
                    v.ziel_slug.as_deref().unwrap_or(""),
                    v.ziel_einheit
                ))
            )
        })
        .collect();
    format!("[{}]", paare.join(",\n      "))
}

fn lean_ident(s: &str) -> String {
    let mut out: String = s
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    while out.contains("__") {
        out = out.replace("__", "_");
    }
    out.trim_matches('_').to_string()
}

fn inkrafttreten_lean(i: &Inkrafttreten) -> String {
    match i {
        Inkrafttreten::Stichtag(t) => format!(".stichtag {}", lean_gen::lean_str(t)),
        Inkrafttreten::Ereignisabhaengig(e) => {
            format!(".ereignisabhaengig {}", lean_gen::lean_str(e))
        }
        Inkrafttreten::NichtErkannt(t) => {
            format!(
                ".ereignisabhaengig {}",
                lean_gen::lean_str(&format!("nicht erkannt: {t}"))
            )
        }
    }
}

/// Writes `LeanRecht/Certs/CI_<Drucksache>.lean`: the pre-state, every applied command translated
/// to the kernel, and per Stichtag the fixed and the new errors computed by Lean itself.
pub fn zertifikat(lauf: &CiLauf, lean_dir: &Path) -> Result<String> {
    use crate::lean_gen::{self, Auswahl, lean_str};
    use std::fmt::Write as _;
    let k = lauf.korpus;
    let reg = &k.registry;
    let g = &lauf.gesetz;
    let b = &lauf.bericht;

    // Laws the Lean state needs: every law a batch changed, and the target of every finding.
    let mut slugs: BTreeSet<String> = lauf
        .batches
        .iter()
        .flat_map(|x| x.beruehrt.iter().map(|(s, _)| s.clone()))
        .collect();
    for f in b
        .behobene_bestandsfehler
        .iter()
        .chain(&b.neu_eingefuehrte_fehler)
    {
        if f.schluessel.is_some()
            && let Some(z) = &f.ziel_slug
        {
            slugs.insert(z.clone());
        }
    }
    slugs.retain(|s| k.get(s).is_some());
    let verfolgt = |v: &Verweis| v.ziel_slug.as_ref().is_some_and(|z| slugs.contains(z));

    // Pre-state: original citations of every unit the bill touches, and every reverse citation.
    let alle_beruehrt: BTreeSet<(String, String)> = lauf
        .batches
        .last()
        .map(|x| x.beruehrt_kumuliert.clone())
        .unwrap_or_default();
    let mut l0: Vec<Verweis> = Vec::new();
    let mut gesehen = BTreeSet::new();
    let kandidaten = alle_beruehrt
        .iter()
        .filter_map(|(s, e)| k.get(s).map(|d| verweise_der_einheit(d, e, reg)))
        .flatten()
        .chain(
            lauf.batches
                .iter()
                .flat_map(|x| x.rueckwaerts.iter().cloned()),
        );
    for v in kandidaten {
        if verfolgt(&v) && gesehen.insert(schluessel(&v)) {
            l0.push(v);
        }
    }

    // Replay every batch exactly like `lint`, translating each applied command.
    let mut defs_neu = String::new();
    let mut artikel_defs = String::new();
    let mut artikel_namen: Vec<String> = Vec::new();
    let mut theoreme = String::new();
    let mut alle_verweise: Vec<Verweis> = l0.clone();
    let mut stand = Stand::neu(k);
    let mut l = l0.clone();
    let mut n_neu = 0;
    let mut n_eintrag = 0;
    let mut tage_defs = String::new();
    let mut stand_defs = String::new();
    for (i, x) in lauf.batches.iter().enumerate() {
        let tag_name = format!("tag{}", i + 1);
        let _ = writeln!(
            tage_defs,
            "def {tag_name} : String := {}",
            lean_str(&x.stichtag)
        );
        let vorher = stand.clone();
        let l_vorher = l.clone();
        for a in g
            .artikel
            .iter()
            .filter(|a| x.artikel.contains(&a.bezeichnung))
        {
            let mut ops: Vec<String> = Vec::new();
            let mut ausgelassen: Vec<String> = Vec::new();
            for op in &a.ops {
                let Some(basis) = stand.get(&a.ziel_slug).cloned() else {
                    ausgelassen.push(format!("Zielgesetz nicht im Korpus: {op:?}"));
                    continue;
                };
                if matches!(
                    op,
                    PatchOp::NichtUnterstuetzt { .. } | PatchOp::EventDependentUndecidable { .. }
                ) {
                    ausgelassen.push("nicht unterstützter Befehl (unentscheidbar)".into());
                    continue;
                }
                let doc = stand.geaendert.entry(a.ziel_slug.clone()).or_insert(basis);
                if let Err(e) = anwende_op(doc, op) {
                    ausgelassen.push(format!("{e:#}"));
                    continue;
                }
                let Some((enbez, _)) = op.ort() else { continue };
                ohne_einheit(&mut l, &a.ziel_slug, enbez);
                if matches!(op, PatchOp::RepealParagraf { .. }) {
                    ops.push(format!(".repealParagraf {}", lean_str(enbez)));
                    continue;
                }
                let e = doc.einheit(enbez).context("geänderte Einheit fehlt")?;
                let ename = format!("e{n_eintrag}");
                n_eintrag += 1;
                let _ = writeln!(
                    defs_neu,
                    "/-- {} {enbez} in der Fassung von {} -/\ndef {ename} : EinheitEintrag :=\n  {}\n",
                    doc.jurabk,
                    a.bezeichnung,
                    lean_gen::einheit_eintrag(e, true)
                );
                let mut namen = Vec::new();
                for v in verweise_der_einheit(doc, enbez, reg)
                    .into_iter()
                    .filter(|v| verfolgt(v))
                {
                    let vname = format!("w{n_neu}");
                    n_neu += 1;
                    let _ = writeln!(
                        defs_neu,
                        "/-- {} → {} -/\ndef {vname} : Verweis :=\n  {}\n",
                        v.quelle.anzeige(),
                        v.ziel_anzeige(),
                        lean_gen::verweis(&v)
                    );
                    namen.push(vname);
                    alle_verweise.push(v.clone());
                    l.push(v);
                }
                ops.push(format!(".insertParagrafMit {ename} [{}]", namen.join(", ")));
            }
            let id = lean_ident(&a.bezeichnung);
            let name = if id.starts_with("art_") {
                id
            } else {
                format!("art_{id}")
            };
            let mut doku = format!(
                "{} → {} ({:?})",
                a.bezeichnung, a.ziel_slug, a.inkrafttreten
            );
            for x in &ausgelassen {
                doku.push_str(&format!("\n  nicht übersetzt: {x}"));
            }
            let _ = writeln!(
                artikel_defs,
                "/-- {} -/\ndef {name} : Aenderungsartikel :=\n  {{ bezeichnung := {}, zielSlug := {},\n    inkrafttreten := {},\n    ops := [{}] }}\n",
                doku.replace("-/", "- /"),
                lean_str(&a.bezeichnung),
                lean_str(&a.ziel_slug),
                inkrafttreten_lean(&a.inkrafttreten),
                ops.join(",\n      ")
            );
            artikel_namen.push(name);
        }
        let (beh, neu) = lean_delta(&l_vorher, &vorher, &l, &stand);
        let bb = &b.stichtage[i];
        if beh.len() != bb.behoben || neu.len() != bb.neu {
            anyhow::bail!(
                "Stichtag {}: Lean-Spiegel ergibt behoben {} / neu {}, ci-lint {} / {}",
                x.stichtag,
                beh.len(),
                neu.len(),
                bb.behoben,
                bb.neu
            );
        }
        let _ = writeln!(
            stand_defs,
            "/-- Rechtsstand nach Stichtag {} ({}). -/\ndef stand{} : Rechtsstand := anwendeBatch stand{i} alle {tag_name}\n",
            i + 1,
            x.stichtag,
            i + 1
        );
        let _ = writeln!(
            theoreme,
            "set_option maxRecDepth 200000 in\n/-- Stichtag {} („{}“): behobene Bestandsfehler. -/\ntheorem stichtag{}_behoben :\n    (behoben stand{i} stand{}).map Verweis.stelle =\n      {} := by decide +kernel\n",
            i + 1,
            x.stichtag,
            i + 1,
            i + 1,
            stelle_lean(&beh)
        );
        let _ = writeln!(
            theoreme,
            "set_option maxRecDepth 200000 in\n/-- Stichtag {} („{}“): neu eingeführte Fehler (vorwärts und rückwärts). -/\ntheorem stichtag{}_neu :\n    (neuGebrochen stand{i} stand{}).map Verweis.stelle =\n      {} := by decide +kernel\n",
            i + 1,
            x.stichtag,
            i + 1,
            i + 1,
            stelle_lean(&neu)
        );
    }

    // Event-dependent or unreadable rules: pseudo-articles without commands, never applied.
    let mut offen_namen = Vec::new();
    for u in b
        .unentscheidbar
        .iter()
        .filter(|u| u.art == "ereignisabhaengig" || u.art == "inkrafttreten_nicht_erkannt")
    {
        let name = format!("offen_{}", lean_ident(&u.bezeichnung));
        let grund = if u.art == "ereignisabhaengig" {
            u.grund.clone()
        } else {
            format!("nicht erkannt: {}", u.grund)
        };
        let _ = writeln!(
            artikel_defs,
            "/-- {} (betrifft {}): Inkrafttreten ereignisabhängig bzw. nicht lesbar – nie angewendet. -/\ndef {name} : Aenderungsartikel :=\n  {{ bezeichnung := {}, zielSlug := \"\",\n    inkrafttreten := .ereignisabhaengig {},\n    ops := [] }}\n",
            u.bezeichnung,
            u.betrifft.join(", "),
            lean_str(&u.bezeichnung),
            lean_str(&grund)
        );
        offen_namen.push(name);
    }
    if !offen_namen.is_empty() {
        let liste: Vec<String> = b
            .unentscheidbar
            .iter()
            .filter(|u| u.art == "ereignisabhaengig" || u.art == "inkrafttreten_nicht_erkannt")
            .map(|u| lean_str(&u.bezeichnung))
            .collect();
        for (i, x) in lauf.batches.iter().enumerate() {
            let _ = writeln!(
                theoreme,
                "/-- Am Stichtag {} („{}“) unentscheidbar: ereignisabhängige Inkrafttretensregeln. -/\ntheorem stichtag{}_unentscheidbar : unentscheidbareArtikel alle tag{} = [{}] := by decide\n",
                i + 1,
                x.stichtag,
                i + 1,
                i + 1,
                liste.join(", ")
            );
        }
        if !lauf.batches.is_empty() {
            let muster = vec!["h"; offen_namen.len()].join(" | ");
            let _ = writeln!(
                theoreme,
                "/-- Die unentscheidbaren Regeln verändern den Rechtsstand an keinem Stichtag. -/\ntheorem unentscheidbare_wirkungslos : anwendeBatch stand0 [{l}] tag1 = stand0 :=\n  anwendeBatch_ereignis_noop stand0 [{l}] tag1 (by\n    intro a h\n    simp only [List.mem_cons, List.not_mem_nil, or_false] at h\n    rcases h with {muster}\n    all_goals (subst h; exact ⟨_, rfl⟩))\n",
                l = offen_namen.join(", ")
            );
        }
    }
    artikel_namen.extend(offen_namen);

    // Documents: every unit key, detail for every cited or changed unit.
    let mut dok_defs = String::new();
    let mut dok_namen = Vec::new();
    for s in &slugs {
        let d = k.get(s).context("Dokument fehlt")?;
        let refs: Vec<&Verweis> = alle_verweise.iter().collect();
        let mut auswahl = Auswahl::fuer(d, &refs);
        for (ss, e) in &alle_beruehrt {
            if ss == s {
                auswahl.detail.insert(e.clone());
            }
        }
        let name = format!("dok_{}", lean_ident(s));
        let _ = writeln!(
            dok_defs,
            "/-- {} ({}, SHA-256 `{}`, Stand: {}) -/\ndef {name} : DokumentIndex :=\n  {}\n",
            d.jurabk,
            d.source_path,
            d.source_sha256,
            d.fassung_stand,
            lean_gen::dokument_index(d, &auswahl, d.vollstaendig)
        );
        dok_namen.push(name);
    }
    let mut v_defs = String::new();
    let mut v_namen = Vec::new();
    for (i, v) in l0.iter().enumerate() {
        let _ = writeln!(
            v_defs,
            "/-- {} → {} -/\ndef v{i} : Verweis :=\n  {}\n",
            v.quelle.anzeige(),
            v.ziel_anzeige(),
            lean_gen::verweis(v)
        );
        v_namen.push(format!("v{i}"));
    }

    let modul = lean_gen::modulname("CI", &g.drucksache);
    let e = &b.entwurf;
    let z = &b.zusammenfassung;
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{MARKER_CI} — nicht von Hand bearbeiten\nimport LeanRecht.Kernel\n"
    );
    let _ = writeln!(out, "/-!\n# CI-Lint: {}\n", g.drucksache);
    if let Some(t) = &g.titel {
        let _ = writeln!(out, "{t}\n");
    }
    let _ = writeln!(
        out,
        "* Entwurf: `{}` ({}, SHA-256 `{}`)",
        e.pfad, e.format, e.sha256
    );
    if let Some(q) = &g.quelle {
        let _ = writeln!(
            out,
            "* Quelle: {} (SHA-256 `{}`, abgerufen {})",
            q.url, q.sha256, q.abgerufen
        );
    }
    let _ = writeln!(out, "* Hinweis: {}", g.hinweis);
    let _ = writeln!(
        out,
        "* Korpus: {} Dokumente; Lean-Stand: {} Gesetze, {} verfolgte Verweise",
        b.korpus_dokumente,
        slugs.len(),
        l0.len()
    );
    let _ = writeln!(
        out,
        "* Ergebnis ci-lint: {} behobene Bestandsfehler, {} neu eingeführte Fehler, {} unentscheidbar → {}",
        z.behobene_bestandsfehler, z.neu_eingefuehrte_fehler, z.unentscheidbar, z.ergebnis
    );
    for a in &b.annahmen {
        let _ = writeln!(out, "* Annahme: {a}");
    }
    let _ = writeln!(
        out,
        "\nDie Sätze `stichtagN_behoben` / `stichtagN_neu` lässt Lean selbst ausrechnen: \
         `anwendeBatch` wendet die Befehle stichtagsweise an, `behoben`/`neuGebrochen` vergleichen \
         die gebrochenen Verweise vor und nach dem Stichtag. `decide +kernel` lässt allein den \
         Lean-Kernel auswerten (keine Compiler-Auswertung, keine zusätzlichen Axiome).\n-/\n"
    );
    let _ = writeln!(out, "namespace LeanRecht.Certs.{modul}\nopen LeanRecht\n");
    out.push_str(&tage_defs);
    out.push('\n');
    out.push_str(&dok_defs);
    out.push_str(&v_defs);
    let _ = writeln!(
        out,
        "def stand0 : Rechtsstand :=\n  {{ dokumente := [{}],\n    verweise := [{}] }}\n",
        dok_namen.join(", "),
        v_namen.join(", ")
    );
    out.push_str(&defs_neu);
    out.push_str(&artikel_defs);
    let _ = writeln!(
        out,
        "def alle : List Aenderungsartikel :=\n  [{}]\n",
        artikel_namen.join(", ")
    );
    out.push_str(&stand_defs);
    out.push_str(&theoreme);
    let _ = writeln!(out, "end LeanRecht.Certs.{modul}");

    let z = lean_gen::Zertifikat {
        datei: lean_dir
            .join("LeanRecht/Certs")
            .join(format!("{modul}.lean")),
        modul: format!("LeanRecht.Certs.{modul}"),
        inhalt: out,
    };
    z.schreiben()?;
    lean_gen::all_certs_schreiben(lean_dir)?;
    Ok(z.modul)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gii::parse_bytes;

    fn doc(slug: &str, jurabk: &str, langue: &str, normen: &[(&str, &str)]) -> NormIndex {
        let normen: String = normen
            .iter()
            .map(|(enbez, text)| {
                format!(
                    r#"<norm doknr="x"><metadaten><jurabk>{jurabk}</jurabk><enbez>{enbez}</enbez></metadaten><textdaten><text format="XML"><Content><P>{text}</P></Content></text><fussnoten/></textdaten></norm>"#
                )
            })
            .collect();
        let xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8" ?><dokumente builddate="1" doknr="BJNR{slug}"><norm doknr="BJNR{slug}"><metadaten><jurabk>{jurabk}</jurabk><amtabk>{jurabk}</amtabk><langue>{langue}</langue></metadaten></norm>{normen}</dokumente>"#
        );
        parse_bytes(xml.as_bytes(), slug, &format!("{slug}.xml"))
    }

    /// Target law, two laws citing it, one that does not.
    fn korpus() -> Korpus {
        Korpus::neu(
            vec![
                doc(
                    "zielg",
                    "ZielG",
                    "Zielgesetz",
                    &[
                        ("§ 1", "Allgemeines."),
                        (
                            "§ 2",
                            "(1) Zuständig ist die Behörde.</P><P>(2) Sie entscheidet.",
                        ),
                        ("§ 3", "Weiteres."),
                    ],
                ),
                doc(
                    "ag",
                    "AG",
                    "A-Gesetz",
                    &[(
                        "§ 1",
                        "Verwaltungsbehörde ist die Behörde nach § 2 Absatz 1 des Zielgesetzes.",
                    )],
                ),
                doc(
                    "bg",
                    "BG",
                    "B-Gesetz",
                    &[("§ 1", "Es gilt § 3 des Zielgesetzes.")],
                ),
                doc("cg", "CG", "C-Gesetz", &[("§ 1", "Keine Verweise.")]),
            ],
            None,
        )
    }

    fn gesetz(artikel: Vec<(&str, &str, &str, Vec<PatchOp>)>) -> Aenderungsgesetz {
        Aenderungsgesetz {
            drucksache: "TEST".into(),
            titel: None,
            quelle: None,
            hinweis: "Test".into(),
            stichtag: VERKUENDUNG.into(),
            inkrafttretensvorschrift: None,
            artikel: artikel
                .into_iter()
                .map(|(b, slug, tag, ops)| Aenderungsartikel {
                    bezeichnung: b.into(),
                    ziel_slug: slug.into(),
                    inkrafttreten: Inkrafttreten::Stichtag(tag.into()),
                    ops,
                })
                .collect(),
        }
    }

    fn info(g: &Aenderungsgesetz) -> EntwurfInfo {
        EntwurfInfo {
            pfad: "test".into(),
            sha256: String::new(),
            format: "json",
            drucksache: g.drucksache.clone(),
            titel: None,
            quelle: None,
            hinweis: String::new(),
            artikel: g.artikel.len(),
            befehle: 0,
            nicht_unterstuetzt: 0,
        }
    }

    #[test]
    fn reverse_check_flags_exactly_the_laws_citing_the_repealed_unit() {
        let k = korpus();
        let g = gesetz(vec![(
            "Art. 1",
            "zielg",
            VERKUENDUNG,
            vec![PatchOp::RepealParagraf {
                enbez: "§ 2".into(),
            }],
        )]);
        for vorfilter in [true, false] {
            let lauf = lint(&k, g.clone(), info(&g), vorfilter);
            let b = &lauf.bericht;
            // Both citations of the target law are indexed; only the one naming § 2 breaks.
            assert_eq!(lauf.rueck.len(), 2, "vorfilter={vorfilter}");
            assert_eq!(b.neu_eingefuehrte_fehler.len(), 1);
            let f = &b.neu_eingefuehrte_fehler[0];
            assert_eq!(
                (f.richtung, f.quelle.as_str(), f.ziel_slug.as_deref()),
                (Richtung::Rueckwaerts, "AG § 1", Some("zielg"))
            );
            assert_eq!(f.status_vorher, Some(PruefStatus::ZielVorhanden));
            assert_eq!(f.status_nachher, Some(PruefStatus::ZielAufgehoben));
            assert_eq!(f.ursache, vec!["Art. 1".to_string()]);
            assert!(b.behobene_bestandsfehler.is_empty() && b.unentscheidbar.is_empty());
            assert_eq!(b.zusammenfassung.ergebnis, "fehlgeschlagen");
        }
        // The prefilter skips the law that cannot cite the target.
        let (_, info) = rueck_index(&k, &BTreeSet::from(["zielg".to_string()]), true);
        assert_eq!((info.einheiten, info.einheiten_gescannt), (6, 5));
    }

    #[test]
    fn stichtag_bundling_decides_whether_a_new_reference_breaks() {
        let k = korpus();
        let neu_in_a = PatchOp::ReplaceParagraf {
            enbez: "§ 1".into(),
            titel: None,
            text: "Verwaltungsbehörde ist die Behörde nach § 4 des Zielgesetzes.".into(),
        };
        let einfuegen = PatchOp::InsertParagraf {
            enbez: "§ 4".into(),
            titel: None,
            text: "Neue Behörde.".into(),
        };
        // Same Stichtag: the reference to the inserted § 4 resolves.
        let g = gesetz(vec![
            ("Art. 1", "ag", VERKUENDUNG, vec![neu_in_a.clone()]),
            ("Art. 2", "zielg", VERKUENDUNG, vec![einfuegen.clone()]),
        ]);
        let b = lint(&k, g.clone(), info(&g), true).bericht;
        assert_eq!(b.stichtage.len(), 1);
        assert!(
            b.neu_eingefuehrte_fehler.is_empty(),
            "{:?}",
            b.neu_eingefuehrte_fehler
        );
        assert_eq!(
            b.stichtage[0].geaenderte_einheiten,
            vec!["AG § 1", "ZielG § 4"]
        );

        // § 4 only a year later: the first Stichtag introduces an error, the second repairs it.
        let g = gesetz(vec![
            ("Art. 1", "ag", VERKUENDUNG, vec![neu_in_a]),
            ("Art. 2", "zielg", "1. Januar 2030", vec![einfuegen]),
        ]);
        let b = lint(&k, g.clone(), info(&g), true).bericht;
        let tage: Vec<(&str, usize, usize)> = b
            .stichtage
            .iter()
            .map(|s| (s.stichtag.as_str(), s.neu, s.behoben))
            .collect();
        assert_eq!(tage, vec![(VERKUENDUNG, 1, 0), ("1. Januar 2030", 0, 1)]);
        let f = &b.neu_eingefuehrte_fehler[0];
        assert_eq!((f.richtung, f.status_vorher), (Richtung::Vorwaerts, None));
        assert_eq!(
            f.status_nachher,
            Some(PruefStatus::ZielFehltInVollstaendigemDokument)
        );
        assert_eq!(b.behobene_bestandsfehler[0].ziel, f.ziel);
    }

    #[test]
    fn failing_and_unsupported_commands_are_reported_never_dropped() {
        let k = korpus();
        let mut g = gesetz(vec![(
            "Art. 1",
            "zielg",
            VERKUENDUNG,
            vec![
                PatchOp::RepealParagraf {
                    enbez: "§ 9".into(),
                },
                PatchOp::NichtUnterstuetzt {
                    raw_text: "In § 1 Satz 2 wird …".into(),
                    grund: "Satzebene".into(),
                },
            ],
        )]);
        g.artikel.push(Aenderungsartikel {
            bezeichnung: "Art. 2".into(),
            ziel_slug: "bg".into(),
            inkrafttreten: Inkrafttreten::Ereignisabhaengig("Tag X".into()),
            ops: vec![PatchOp::RepealParagraf {
                enbez: "§ 1".into(),
            }],
        });
        let b = lint(&k, g.clone(), info(&g), true).bericht;
        assert_eq!(b.neu_eingefuehrte_fehler.len(), 1);
        assert_eq!(b.neu_eingefuehrte_fehler[0].richtung, Richtung::Befehl);
        assert!(
            b.neu_eingefuehrte_fehler[0]
                .hinweis
                .contains("nicht ausführbar")
        );
        let arten: Vec<&str> = b.unentscheidbar.iter().map(|u| u.art).collect();
        assert_eq!(
            arten,
            vec!["ereignisabhaengig", "befehl_nicht_unterstuetzt"]
        );
        // The event-dependent repeal is never applied: BG's citation is untouched.
        assert_eq!(b.stichtage.len(), 1);
    }

    #[test]
    fn stichtage_order_promulgation_first_then_dates() {
        let g = gesetz(vec![
            ("A", "x", "1. Januar 2028", vec![]),
            ("B", "x", "1. Juli 2027", vec![]),
            ("C", "x", VERKUENDUNG, vec![]),
            ("D", "x", "1. Januar 2028", vec![]),
        ]);
        assert_eq!(
            stichtage(&g),
            vec![VERKUENDUNG, "1. Juli 2027", "1. Januar 2028"]
        );
        assert_eq!(datum("1. Januar 2027"), Some((2027, 1, 1)));
        assert_eq!(datum("Tag X"), None);
    }
}
