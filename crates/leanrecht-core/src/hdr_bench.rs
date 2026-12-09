//! `hdr-bench`: the GII editor notes "nicht ausführbar" as gold labels for the structural
//! command check, and the BR-Drs. 692/26 prose round trip through [`crate::hdr`].
//!
//! For every note the claim is read (category, claimed target, reason) and checked against the
//! live parsed index with the same `pruefe_pfad` the Lean kernel mirrors:
//!
//! * **Positives**: notes that claim the target is missing or repealed (`zielFehlt`,
//!   `absatzFehlt`). The engine predicts "nicht ausführbar" when the target status is
//!   `ist_bruch()`.
//! * **Negatives**: notes that blame the wording (`wortlautAbweichung`) and name a target. Its
//!   target exists by the editor's own account, so a structural "Ziel fehlt" there is a false
//!   positive.
//! * Satz-level claims, incomplete documents and notes without a target are reported as not
//!   checkable, never guessed.

use crate::gii::sha256_hex;
use crate::hdr::{self, HdrBefehl, VERKUENDUNG};
use crate::model::{GoldLabel, GoldLabelOrt, NormIndex, Pfad, PruefStatus, pruefe_pfad};
use crate::patch::{Aenderungsgesetz, PatchOp, anwende_op};
use crate::sanctions::Korpus;
use anyhow::{Context, Result};
use regex::Regex;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::LazyLock;
use std::time::Instant;

fn re(p: &str) -> Regex {
    Regex::new(p).unwrap()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kategorie {
    ZielFehlt,
    AbsatzFehlt,
    WortlautAbweichung,
    Andere,
}

impl Kategorie {
    pub fn name(self) -> &'static str {
        match self {
            Kategorie::ZielFehlt => "zielFehlt",
            Kategorie::AbsatzFehlt => "absatzFehlt",
            Kategorie::WortlautAbweichung => "wortlautAbweichung",
            Kategorie::Andere => "andere",
        }
    }
}

/// The location a note names: unit, optional paragraph and sentence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ziel {
    pub enbez: String,
    pub absatz: Option<String>,
    pub satz: Option<String>,
}

impl Ziel {
    pub fn anzeige(&self) -> String {
        let mut s = self.enbez.clone();
        if let Some(a) = &self.absatz {
            s.push_str(&format!(" Abs. {a}"));
        }
        if let Some(x) = &self.satz {
            s.push_str(&format!(" Satz {x}"));
        }
        s
    }
}

#[derive(Debug, Clone)]
pub struct Behauptung {
    pub kategorie: Kategorie,
    pub unterkategorie: &'static str,
    pub ziel: Option<Ziel>,
}

static STELLE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"^(§ \d+[a-z]*|Art\. \d+[a-z]*|Anlage(?: \d+[a-z]*)?|Inhaltsübersicht)(?: Abs\. (\d+[a-z]*))?(?: Satz (\d+(?: (?:bis|u\.) \d+)?))?",
    )
});
static KEIN_SATZ: LazyLock<Regex> =
    LazyLock::new(|| re(r"keine[n]? (?:Satz|Sätze) (\d+(?: bis \d+)?)"));
static ZU_ABS: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:zu |da )(?:§ \d+[a-z]* )?Abs\. (\d+[a-z]*)"));
static KEIN_ABS: LazyLock<Regex> =
    LazyLock::new(|| re(r"da (§ \d+[a-z]*) keinen Abs\. (\d+[a-z]*) hat"));
static ABS_AUFGEH: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:Früherer )?Abs\. (\d+[a-z]*) aufgeh\."));
static NICHT_VORHANDEN: LazyLock<Regex> = LazyLock::new(|| re(r"da (§ \d+[a-z]*) nicht vorhanden"));
static AUFHEBUNG_BEREICH: LazyLock<Regex> =
    LazyLock::new(|| re(r"Aufhebung der §§ \d+[a-z]* bis \d+[a-z]*"));
static AENDERUNG_DES: LazyLock<Regex> = LazyLock::new(|| re(r"Änderung des (§ \d+[a-z]*)"));

/// "§ 33b Abs. 1 Satz 4" → target.
pub fn stelle_lesen(s: &str) -> Option<Ziel> {
    let c = STELLE.captures(s.trim())?;
    Some(Ziel {
        enbez: c[1].to_string(),
        absatz: c.get(2).map(|m| m.as_str().to_string()),
        satz: c.get(3).map(|m| m.as_str().to_string()),
    })
}

/// The location the note sits at: its "(+++ § 13 Abs. 1b: …" prefix, else the footnote's unit.
fn notizort(g: &GoldLabel) -> Option<Ziel> {
    g.betroffene_stelle
        .as_deref()
        .and_then(stelle_lesen)
        .or_else(|| g.einheit.as_deref().and_then(stelle_lesen))
}

/// Reads category, reason and claimed target from a note. Order matters: the specific reasons
/// ("Bestimmtheit", "Eingangsformel") win over words that also occur in them ("aufgehoben").
pub fn behauptung(g: &GoldLabel) -> Behauptung {
    let z = g.zitat.as_str();
    let ort = notizort(g);
    let b = |kategorie, unterkategorie, ziel| Behauptung {
        kategorie,
        unterkategorie,
        ziel,
    };
    if z.contains("Eingangsformel") {
        return b(Kategorie::Andere, "eingangsformel", ort);
    }
    if z.contains("Bestimmtheit") {
        return b(Kategorie::Andere, "unbestimmt", ort);
    }
    if z.contains("keine amtliche Inhaltsübersicht") {
        let ziel = Ziel {
            enbez: "Inhaltsübersicht".into(),
            absatz: None,
            satz: None,
        };
        return b(Kategorie::ZielFehlt, "keine_inhaltsuebersicht", Some(ziel));
    }
    if z.contains("sinngemäß") {
        return b(
            Kategorie::WortlautAbweichung,
            "sinngemaess_konsolidiert",
            ort,
        );
    }
    if z.contains("Unstimmigkeit") {
        return b(
            Kategorie::WortlautAbweichung,
            "textliche_unstimmigkeit",
            ort,
        );
    }
    if z.contains("umgesetzt wurde") {
        return b(Kategorie::WortlautAbweichung, "bereits_umgesetzt", ort);
    }
    if z.contains("in Kraft getreten") {
        return b(Kategorie::Andere, "bereits_in_kraft", None);
    }
    if let Some(c) = KEIN_SATZ.captures(z) {
        let absatz = ZU_ABS
            .captures(z)
            .map(|a| a[1].to_string())
            .or_else(|| ort.as_ref().and_then(|o| o.absatz.clone()));
        let ziel = ort.map(|o| Ziel {
            enbez: o.enbez,
            absatz,
            satz: Some(c[1].to_string()),
        });
        return b(Kategorie::AbsatzFehlt, "satz_nicht_vorhanden", ziel);
    }
    if let Some(c) = KEIN_ABS.captures(z) {
        let ziel = Ziel {
            enbez: c[1].to_string(),
            absatz: Some(c[2].to_string()),
            satz: None,
        };
        return b(Kategorie::AbsatzFehlt, "absatz_nicht_vorhanden", Some(ziel));
    }
    if let Some(c) = ABS_AUFGEH.captures(z) {
        let ziel = ort.map(|o| Ziel {
            enbez: o.enbez,
            absatz: Some(c[1].to_string()),
            satz: None,
        });
        return b(Kategorie::AbsatzFehlt, "absatz_aufgehoben", ziel);
    }
    if let Some(c) = NICHT_VORHANDEN.captures(z) {
        let ziel = Ziel {
            enbez: c[1].to_string(),
            absatz: None,
            satz: None,
        };
        return b(Kategorie::ZielFehlt, "ziel_nicht_vorhanden", Some(ziel));
    }
    if AUFHEBUNG_BEREICH.is_match(z) {
        let ziel = AENDERUNG_DES.captures(z).map(|c| Ziel {
            enbez: c[1].to_string(),
            absatz: None,
            satz: None,
        });
        return b(Kategorie::ZielFehlt, "ziel_aufgehoben", ziel);
    }
    b(Kategorie::Andere, "unbekannt", ort)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Rolle {
    /// Gold: target missing or repealed.
    Positiv,
    /// Gold: target exists, the wording failed.
    Negativ,
    /// Gold makes no structural claim (temporal, form, unknown).
    Keine,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Urteil {
    Tp,
    Fn,
    Fp,
    Tn,
    NichtPruefbar,
}

#[derive(Debug, Clone, Serialize)]
pub struct LabelErgebnis {
    pub nr: usize,
    pub gii_slug: String,
    pub ort: GoldLabelOrt,
    pub einheit: Option<String>,
    pub kategorie: Kategorie,
    pub unterkategorie: &'static str,
    pub ziel: Option<Ziel>,
    pub rolle: Rolle,
    /// Status of the claimed target (paragraph level; sentences are never checked).
    pub status: Option<PruefStatus>,
    pub urteil: Urteil,
    pub begruendung: String,
    pub aenderungsbefehl: Option<String>,
    pub zitat: String,
}

fn status_von(idx: &NormIndex, z: &Ziel) -> PruefStatus {
    let p = Pfad {
        absatz: z.absatz.clone(),
        ..Pfad::default()
    };
    pruefe_pfad(idx, &z.enbez, &p)
}

pub fn bewerte(nr: usize, g: &GoldLabel, k: &Korpus) -> LabelErgebnis {
    let b = behauptung(g);
    let rolle = match b.kategorie {
        Kategorie::ZielFehlt | Kategorie::AbsatzFehlt => Rolle::Positiv,
        Kategorie::WortlautAbweichung if b.ziel.is_some() => Rolle::Negativ,
        _ => Rolle::Keine,
    };
    let idx = k.get(&g.gii_slug);
    let (status, urteil, begruendung) = match (rolle, &b.ziel, idx) {
        (Rolle::Keine, _, _) => (
            None,
            Urteil::NichtPruefbar,
            match b.unterkategorie {
                "bereits_in_kraft" => {
                    "zeitlich: Ziel ist ein Artikel eines Änderungsgesetzes, nicht im Korpus".into()
                }
                "eingangsformel" => "rechtsförmlich: Eingangsformel nicht änderbar".into(),
                "unbestimmt" => "unbestimmter Befehl: kein strukturelles Ziel".into(),
                "unbekannt" => "Grund nicht angegeben".into(),
                _ => "Wortlautabweichung ohne benannte Stelle".to_string(),
            },
        ),
        (_, None, _) => (
            None,
            Urteil::NichtPruefbar,
            "Ziel aus der Notiz nicht bestimmbar".into(),
        ),
        (_, _, None) => (
            None,
            Urteil::NichtPruefbar,
            "Dokument nicht im Korpus".into(),
        ),
        (_, Some(z), Some(idx)) => {
            let s = status_von(idx, z);
            let satz_only = rolle == Rolle::Positiv && z.satz.is_some();
            if s == PruefStatus::DatenlageOffen {
                (Some(s), Urteil::NichtPruefbar, "Datenlage offen".into())
            } else if satz_only {
                (
                    Some(s),
                    Urteil::NichtPruefbar,
                    format!(
                        "Satzebene: Sätze werden nie geprüft (Absatzebene: {})",
                        status_text(s)
                    ),
                )
            } else {
                let bruch = s.ist_bruch();
                let u = match (rolle, bruch) {
                    (Rolle::Positiv, true) => Urteil::Tp,
                    (Rolle::Positiv, false) => Urteil::Fn,
                    (_, true) => Urteil::Fp,
                    (_, false) => Urteil::Tn,
                };
                let warum = match u {
                    Urteil::Tp => format!("{} im Live-Index: {}", z.anzeige(), status_text(s)),
                    Urteil::Fn => format!(
                        "{} im Live-Index vorhanden{}",
                        z.anzeige(),
                        if g.zitat.contains("Früher") {
                            " (Notiz: Stelle inzwischen neu belegt)"
                        } else {
                            ""
                        }
                    ),
                    Urteil::Tn => format!("{} vorhanden; Fehler liegt im Wortlaut", z.anzeige()),
                    _ => {
                        let einheit = idx.einheit(&z.enbez);
                        let ohne_absaetze = einheit.is_some_and(|e| e.absaetze.is_empty());
                        format!(
                            "{} im Live-Index: {}{}",
                            z.anzeige(),
                            status_text(s),
                            if ohne_absaetze {
                                format!(
                                    " ({} ist vorhanden, aber nicht in Absätze gegliedert; die Notiz führt die fehlende Stelle als textliche Unstimmigkeit)",
                                    z.enbez
                                )
                            } else {
                                String::new()
                            }
                        )
                    }
                };
                (Some(s), u, warum)
            }
        }
    };
    LabelErgebnis {
        nr,
        gii_slug: g.gii_slug.clone(),
        ort: g.ort,
        einheit: g.einheit.clone(),
        kategorie: b.kategorie,
        unterkategorie: b.unterkategorie,
        ziel: b.ziel,
        rolle,
        status,
        urteil,
        begruendung,
        aenderungsbefehl: g.aenderungsbefehl.clone(),
        zitat: g.zitat.clone(),
    }
}

fn status_text(s: PruefStatus) -> &'static str {
    match s {
        PruefStatus::ZielVorhanden => "vorhanden",
        PruefStatus::ZielAufgehoben => "aufgehoben",
        PruefStatus::ZielFehltInVollstaendigemDokument => "fehlt",
        PruefStatus::DatenlageOffen => "Datenlage offen",
    }
}

// ---------------------------------------------------------------------------------------------
// Temporal logic of "bereits in Kraft getreten" notes
// ---------------------------------------------------------------------------------------------

static DATUM: &str = r"(\d{1,2})\.(\d{1,2})\.(\d{4})";
static ZIEL_IN_KRAFT: LazyLock<Regex> =
    LazyLock::new(|| re(&format!(r"bereits (?:zum|mWv|am) {DATUM}")));
static AENDERNDES_G: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"durch Art\. [^()]*?G v\. {DATUM}[^()]*?(?:mWv {DATUM})?(?: |\(|$)"
    ))
});

fn tag(c: &regex::Captures, i: usize) -> Option<(u32, u32, u32)> {
    Some((
        c.get(i + 2)?.as_str().parse().ok()?,
        c.get(i + 1)?.as_str().parse().ok()?,
        c.get(i)?.as_str().parse().ok()?,
    ))
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Zeitlogik {
    pub hinweis: &'static str,
    pub geprueft: usize,
    pub konsistent: usize,
    pub widerspruechlich: Vec<usize>,
    pub nicht_lesbar: Vec<usize>,
}

/// "bereits in Kraft": the amending law's Inkrafttreten (its "mWv" date, at the earliest its
/// Ausfertigung) lies after the amended provision's Inkrafttreten — a same-rule check as the
/// Stichtag logic of `ci-lint`, read from the note, not from the index.
fn zeitlogik(ergebnisse: &[LabelErgebnis]) -> Zeitlogik {
    let mut z = Zeitlogik {
        hinweis: "Datumslogik aus dem Notiztext (nicht aus dem Index): Inkrafttreten des ändernden Gesetzes (mWv, sonst frühestens Ausfertigung) liegt nach dem Inkrafttreten der geänderten Vorschrift",
        ..Zeitlogik::default()
    };
    for e in ergebnisse
        .iter()
        .filter(|e| e.unterkategorie == "bereits_in_kraft")
    {
        let ziel = ZIEL_IN_KRAFT.captures(&e.zitat).and_then(|c| tag(&c, 1));
        let aendernd = AENDERNDES_G
            .captures(&e.zitat)
            .and_then(|c| tag(&c, 4).or_else(|| tag(&c, 1)));
        match (ziel, aendernd) {
            (Some(zt), Some(at)) => {
                z.geprueft += 1;
                if zt < at {
                    z.konsistent += 1;
                } else {
                    z.widerspruechlich.push(e.nr);
                }
            }
            _ => z.nicht_lesbar.push(e.nr),
        }
    }
    z
}

// ---------------------------------------------------------------------------------------------
// Commands quoted in notes, compiled by hdr.rs and applied to the live index
// ---------------------------------------------------------------------------------------------

static WIE_FOLGT: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(§ \d+[a-z]*) wird (?:gem\. [^:]*? )?wie folgt geändert: (.*?)(?: Die Änderungsanweisung(?:en)? (?:ist|sind) [^+]*)?\s*\+\+\+\)?$",
    )
});

#[derive(Debug, Clone, Serialize)]
pub struct BefehlsAnwendung {
    pub gliederung: String,
    pub wortlaut: String,
    pub op: PatchOp,
    /// "ausgefuehrt", "nicht_ausfuehrbar: …" or "nicht_unterstuetzt: …".
    pub ergebnis: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HinweisBefehle {
    pub nr: usize,
    pub gii_slug: String,
    pub kontext: String,
    pub befehle: Vec<BefehlsAnwendung>,
    pub ausgefuehrt: usize,
    pub nicht_ausfuehrbar: usize,
    pub nicht_unterstuetzt: usize,
}

fn hinweis_befehle(nr: usize, g: &GoldLabel, k: &Korpus) -> Option<HinweisBefehle> {
    let c = WIE_FOLGT.captures(&g.zitat)?;
    let idx = k.get(&g.gii_slug)?;
    let befehle: Vec<HdrBefehl> =
        hdr::kompiliere_befehlsfolge(&c[2], &c[1], &format!("GII-Hinweis {}", g.gii_slug));
    let mut stand = idx.clone();
    let mut out = Vec::new();
    for b in befehle {
        let ergebnis = match &b.op {
            PatchOp::NichtUnterstuetzt { grund, .. } => format!("nicht_unterstuetzt: {grund}"),
            op => match anwende_op(&mut stand, op) {
                Ok(()) => "ausgefuehrt".to_string(),
                Err(e) => format!("nicht_ausfuehrbar: {e}"),
            },
        };
        out.push(BefehlsAnwendung {
            gliederung: b.gliederung,
            wortlaut: b.wortlaut,
            op: b.op,
            ergebnis,
        });
    }
    let zaehle = |p: &str| out.iter().filter(|b| b.ergebnis.starts_with(p)).count();
    Some(HinweisBefehle {
        nr,
        gii_slug: g.gii_slug.clone(),
        kontext: c[1].to_string(),
        ausgefuehrt: zaehle("ausgefuehrt"),
        nicht_ausfuehrbar: zaehle("nicht_ausfuehrbar"),
        nicht_unterstuetzt: zaehle("nicht_unterstuetzt"),
        befehle: out,
    })
}

// ---------------------------------------------------------------------------------------------
// BR-Drs. 692/26 prose round trip
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct ProsaAbgleich {
    pub prosa: String,
    pub prosa_sha256: String,
    pub fixture: String,
    pub fixture_sha256: String,
    pub artikel: Vec<hdr::HdrArtikel>,
    pub befehle: usize,
    pub nicht_unterstuetzt: usize,
    pub auslassungen: usize,
    pub termine: Vec<hdr::Termin>,
    pub stichtag: String,
    pub patch_batch: hdr::PatchBatch,
    pub patch_batch_identisch: bool,
    pub inkrafttretensvorschrift_identisch: bool,
}

pub fn prosa_abgleich(prosa: &Path, fixture: &Path, k: &Korpus) -> Result<ProsaAbgleich> {
    let (e, prosa_sha256) = hdr::kompiliere_datei(prosa, &k.registry)?;
    let bytes = std::fs::read(fixture).with_context(|| format!("{}", fixture.display()))?;
    let json = Aenderungsgesetz::laden(fixture)?;
    let batch = hdr::patch_batch(&e.gesetz, VERKUENDUNG);
    let erwartet = hdr::patch_batch(&json, VERKUENDUNG);
    Ok(ProsaAbgleich {
        prosa: prosa.display().to_string(),
        prosa_sha256,
        fixture: fixture.display().to_string(),
        fixture_sha256: sha256_hex(&bytes),
        befehle: e.befehle.len(),
        nicht_unterstuetzt: e.nicht_unterstuetzt().count(),
        auslassungen: e.auslassungen,
        termine: e.termine.clone(),
        stichtag: e.gesetz.stichtag.clone(),
        patch_batch_identisch: batch == erwartet,
        inkrafttretensvorschrift_identisch: e.gesetz.inkrafttretensvorschrift
            == json.inkrafttretensvorschrift,
        patch_batch: batch,
        artikel: e.artikel,
    })
}

// ---------------------------------------------------------------------------------------------
// Report
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct Struktur {
    pub positive: usize,
    pub negative: usize,
    pub tp: usize,
    #[serde(rename = "fn")]
    pub fn_: usize,
    pub fp: usize,
    pub tn: usize,
    pub precision: f64,
    pub recall: f64,
    /// TP over all structural claims, including those the engine abstains on (Satz level, no
    /// target, document missing).
    pub recall_ueber_alle_strukturellen: f64,
    pub nicht_pruefbar_strukturell: BTreeMap<String, usize>,
    pub falsch_negativ: Vec<String>,
    pub falsch_positiv: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Abdeckung {
    /// Notes whose reason was read (category other than "unbekannt").
    pub grund_gelesen: usize,
    pub anteil: f64,
    pub mit_ziel: usize,
    pub unbekannt: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HdrBenchBericht {
    pub werkzeug: String,
    pub definitionen: Vec<&'static str>,
    pub korpus_dokumente: usize,
    pub goldlabels: usize,
    pub kategorien: BTreeMap<&'static str, usize>,
    pub unterkategorien: BTreeMap<&'static str, usize>,
    pub abdeckung: Abdeckung,
    pub strukturpruefung: Struktur,
    pub zeitlogik: Zeitlogik,
    pub hinweis_befehle: Vec<HinweisBefehle>,
    pub br_drs_692_26: ProsaAbgleich,
    pub eintraege: Vec<LabelErgebnis>,
    pub dauer_ms: BTreeMap<&'static str, u128>,
}

fn quote(a: usize, b: usize) -> f64 {
    if b == 0 {
        0.0
    } else {
        (a as f64 / b as f64 * 10000.0).round() / 10000.0
    }
}

pub fn bench(k: &Korpus, prosa: &Path, fixture: &Path) -> Result<HdrBenchBericht> {
    let t = Instant::now();
    let labels: Vec<&GoldLabel> = k.dokumente.iter().flat_map(|d| &d.goldlabels).collect();
    let eintraege: Vec<LabelErgebnis> = labels
        .iter()
        .enumerate()
        .map(|(i, g)| bewerte(i + 1, g, k))
        .collect();
    let hinweise: Vec<HinweisBefehle> = labels
        .iter()
        .enumerate()
        .filter_map(|(i, g)| hinweis_befehle(i + 1, g, k))
        .collect();
    let mut dauer = BTreeMap::new();
    dauer.insert("goldlabels", t.elapsed().as_millis());

    let mut kategorien = BTreeMap::new();
    let mut unterkategorien = BTreeMap::new();
    for e in &eintraege {
        *kategorien.entry(e.kategorie.name()).or_insert(0) += 1;
        *unterkategorien.entry(e.unterkategorie).or_insert(0) += 1;
    }
    let n = |u: Urteil| eintraege.iter().filter(|e| e.urteil == u).count();
    let (tp, fn_, fp, tn) = (n(Urteil::Tp), n(Urteil::Fn), n(Urteil::Fp), n(Urteil::Tn));
    let strukturell: Vec<&LabelErgebnis> = eintraege
        .iter()
        .filter(|e| e.rolle == Rolle::Positiv)
        .collect();
    let mut nicht_pruefbar = BTreeMap::new();
    for e in strukturell
        .iter()
        .filter(|e| e.urteil == Urteil::NichtPruefbar)
    {
        let grund = e.begruendung.split(':').next().unwrap_or("").to_string();
        *nicht_pruefbar.entry(grund).or_insert(0) += 1;
    }
    let liste = |u: Urteil| {
        eintraege
            .iter()
            .filter(|e| e.urteil == u)
            .map(|e| format!("#{} {}: {}", e.nr, e.gii_slug, e.begruendung))
            .collect::<Vec<_>>()
    };
    let struktur = Struktur {
        positive: strukturell.len(),
        negative: eintraege
            .iter()
            .filter(|e| e.rolle == Rolle::Negativ)
            .count(),
        tp,
        fn_,
        fp,
        tn,
        precision: quote(tp, tp + fp),
        recall: quote(tp, tp + fn_),
        recall_ueber_alle_strukturellen: quote(tp, strukturell.len()),
        nicht_pruefbar_strukturell: nicht_pruefbar,
        falsch_negativ: liste(Urteil::Fn),
        falsch_positiv: liste(Urteil::Fp),
    };
    let unbekannt: Vec<String> = eintraege
        .iter()
        .filter(|e| e.unterkategorie == "unbekannt")
        .map(|e| format!("#{} {}: {}", e.nr, e.gii_slug, e.zitat))
        .collect();
    let abdeckung = Abdeckung {
        grund_gelesen: eintraege.len() - unbekannt.len(),
        anteil: quote(eintraege.len() - unbekannt.len(), eintraege.len()),
        mit_ziel: eintraege.iter().filter(|e| e.ziel.is_some()).count(),
        unbekannt,
    };
    let t = Instant::now();
    let br = prosa_abgleich(prosa, fixture, k)?;
    dauer.insert("hdr_692", t.elapsed().as_millis());
    Ok(HdrBenchBericht {
        werkzeug: format!("leanrecht {}", env!("CARGO_PKG_VERSION")),
        definitionen: vec![
            "Positiv: Notiz behauptet, das Ziel (Einheit/Absatz/Inhaltsübersicht) fehle oder sei aufgehoben (zielFehlt, absatzFehlt).",
            "Negativ: Notiz nennt eine Stelle und führt das Scheitern auf den Wortlaut zurück (wortlautAbweichung); die Stelle besteht nach Angabe der Dokumentationsstelle.",
            "Vorhersage „nicht ausführbar“: pruefe_pfad liefert ZielFehlt oder ZielAufgehoben im heutigen Live-Index.",
            "precision = TP/(TP+FP), recall = TP/(TP+FN) über prüfbare Labels; recall_ueber_alle_strukturellen zählt Enthaltungen (Satzebene, kein Ziel) als verfehlt.",
            "Sätze werden nie geprüft; unvollständige Dokumente sind Datenlage offen; beides wird nicht geraten.",
            "Abdeckung = Notizen, deren Grund gelesen wurde (Unterkategorie ≠ unbekannt).",
        ],
        korpus_dokumente: k.dokumente.len(),
        goldlabels: eintraege.len(),
        kategorien,
        unterkategorien,
        abdeckung,
        strukturpruefung: struktur,
        zeitlogik: zeitlogik(&eintraege),
        hinweis_befehle: hinweise,
        br_drs_692_26: br,
        eintraege,
        dauer_ms: dauer,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn label(einheit: Option<&str>, stelle: Option<&str>, zitat: &str) -> GoldLabel {
        GoldLabel {
            gii_slug: "x".into(),
            bjnr_doknr: String::new(),
            jurabk: String::new(),
            ort: GoldLabelOrt::Fussnote,
            einheit: einheit.map(Into::into),
            betroffene_stelle: stelle.map(Into::into),
            aenderungsbefehl: None,
            grund: String::new(),
            zitat: zitat.into(),
            byte_span: (0, 0),
            source_sha256: String::new(),
        }
    }

    fn ziel(e: &str, a: Option<&str>, s: Option<&str>) -> Option<Ziel> {
        Some(Ziel {
            enbez: e.into(),
            absatz: a.map(Into::into),
            satz: s.map(Into::into),
        })
    }

    #[test]
    fn reads_claims_from_real_note_wordings() {
        let f = |e, s, z| {
            let b = behauptung(&label(e, s, z));
            (b.kategorie, b.unterkategorie, b.ziel)
        };
        assert_eq!(
            f(
                None,
                Some("§ 50c"),
                "Änderung durch Art. 41 Nr. 1 G v. 2.12.2024 I Nr. 387 mWv 6.12.2024 ist nicht ausführbar, da § 50c nicht vorhanden ist"
            ),
            (
                Kategorie::ZielFehlt,
                "ziel_nicht_vorhanden",
                ziel("§ 50c", None, None)
            )
        );
        assert_eq!(
            f(
                Some("§ 22"),
                Some("§ 22"),
                "(+++ § 22: Die Änderungsanweisung gem. Art. 13 G v. 4.5.2021 I 882 mWv 1.1.2023 ist nicht ausführbar, da § 22 keinen Abs. 5 hat; Art. 13 aufgeh. durch Art. 15 Nr. 1 G v. 24.6.2022 I 959 mWv 1.1.2023 +++)"
            ),
            (
                Kategorie::AbsatzFehlt,
                "absatz_nicht_vorhanden",
                ziel("§ 22", Some("5"), None)
            )
        );
        assert_eq!(
            f(
                Some("§ 13"),
                Some("§ 13 Abs. 1b Nr. 1"),
                "(+++ § 13 Abs. 1b Nr. 1: Früherer Abs. 1b aufgeh. durch Art. 1 Nr. 2 G v. 8.7.2022 I 1054 mWv 12.7.2022, dadurch Änderungsanweisung des Art. 1 Nr. 9 Buchst. a G v. 19.7.2022 I 1214 mWv 29.7.2022 nicht ausführbar +++)"
            ),
            (
                Kategorie::AbsatzFehlt,
                "absatz_aufgehoben",
                ziel("§ 13", Some("1b"), None)
            )
        );
        assert_eq!(
            f(
                Some("§ 251"),
                Some("§ 251"),
                "(+++ § 251: Änderungsanweisung zu Abs. 5 Satz 8 durch Art. 123 Nr. 27 Buchst. c G v. 20.11.2019 I 1626 mWv 26.11.2019 nicht ausführbar, da Abs. 5 aufgrund der Änderungsanweisung des Art. 123 Nr. 27 Buchst. b G v. 20.11.2019 I 1626 mWv 26.11.2019 keinen Satz 8 hat +++)"
            ),
            (
                Kategorie::AbsatzFehlt,
                "satz_nicht_vorhanden",
                ziel("§ 251", Some("5"), Some("8"))
            )
        );
        // "aufgehoben" inside an indefiniteness note is not a repeal claim.
        assert_eq!(
            f(Some("§ 4"), None, "(+++ Hinweis: Durch Art. 1 Nr. 4 G v. 19.4.2021 I 771 wird § 4 Satz 4 mWv 1.1.2022 aufgehoben; der Änderungsbefehl ist mangels hinreichender Bestimmtheit nicht ausführbar +++)").1,
            "unbestimmt"
        );
        assert_eq!(
            f(
                None,
                None,
                "Änderung des § 8 (bezeichnet als Art. 2 § 8) durch Art. 10 Abs. 1 G v. 30.10.2017 I 3618 ist aufgrund bereits erfolgter Aufhebung der §§ 8 bis 10 durch Art. 1 Nr. 10 G v. 23.6.2017 I 1882 gegenstandslos und mithin nicht ausführbar."
            ),
            (
                Kategorie::ZielFehlt,
                "ziel_aufgehoben",
                ziel("§ 8", None, None)
            )
        );
        assert_eq!(
            f(
                Some("§ 33b"),
                Some("§ 33b Abs. 1 Satz 4"),
                "(+++ § 33b Abs. 1 Satz 4: Änderungsanweisung durch Art. 11 Nr. 2 G v. 23.4.2026 I Nr. 111 mWv 12.6.2026 wegen textlicher Unstimmigkeit nicht ausführbar +++)"
            ),
            (
                Kategorie::WortlautAbweichung,
                "textliche_unstimmigkeit",
                ziel("§ 33b", Some("1"), Some("4"))
            )
        );
    }

    #[test]
    fn temporal_notes_are_checked_for_date_order() {
        let mut e = bewerte(
            1,
            &label(
                Some("§ 46f"),
                None,
                "(+++ Hinweis: Die Änderung d. Art. 6 Abs. 1 G v. 21.6.2019 I 846 (Verschiebung d. Inkrafttretens zum 1.11.2020) durch Art. 154a Nr. 3 Buchst. a G v. 20.11.2019 I 1626 mWv 26.11.2019 ist nicht ausführbar, da Art. 5 d. G v. 21.6.2019 I 846 zum Zeitpunkt d. Inkrafttretens d. G v. 20.11.2019 I 1626 bereits mWv 1.11.2019 in Kraft getreten war +++)",
            ),
            &Korpus::neu(Vec::new(), None),
        );
        assert_eq!(e.unterkategorie, "bereits_in_kraft");
        let z = zeitlogik(std::slice::from_ref(&e));
        assert_eq!((z.geprueft, z.konsistent), (1, 1));
        // A note whose dates contradict its own reasoning is flagged.
        e.zitat = e
            .zitat
            .replace("bereits mWv 1.11.2019", "bereits mWv 1.12.2019");
        let z = zeitlogik(std::slice::from_ref(&e));
        assert_eq!(z.widerspruechlich, vec![1]);
    }
}
