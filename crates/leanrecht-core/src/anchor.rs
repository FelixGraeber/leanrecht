//! Phase 1A anchor: AO § 31b Abs. 3a → GwG § 50c and its repair by BR-Drs. 692/26.
//!
//! Four states are checked on the real GII files: the current law, the naive application of
//! Art. 10 alone, the Stichtag-atomic batch (Art. 10 + Art. 19, Art. 26 undecidable) and a
//! truncated GwG import (partial-import guard).

use crate::citations::GesetzRegistry;
use crate::gii::{parse_bytes, sha256_hex};
use crate::lean_gen::{self, Auswahl, MARKER_ANCHOR, lean_str, pruef_status};
use crate::model::{NormIndex, PruefStatus, Verweis, pruefe_verweis_in};
use crate::patch::{
    Aenderungsartikel, Aenderungsgesetz, BatchErgebnis, Inkrafttreten, PatchOp, Rechtsstand,
    anwende_batch, anwende_op,
};
use crate::sanctions::{
    Stelle, allgemeine_funktion, extrahiere_an, korpus_aus_slugs, ohne_hinweise, verweis_aus,
};
use anyhow::{Context, Result, bail};
use serde::Serialize;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

pub const AO: &str = "ao_1977";
pub const GWG: &str = "gwg_2017";
pub const EINHEIT: &str = "§ 31b";
pub const ABSATZ: &str = "3a";

#[derive(Debug, Clone, Serialize)]
pub struct VerweisErgebnis {
    pub verweis: String,
    pub ziel: String,
    pub ziel_einheit: String,
    pub fundtext: String,
    pub status: PruefStatus,
}

#[derive(Debug, Clone, Serialize)]
pub struct Szenario {
    pub name: String,
    pub beschreibung: String,
    pub artikel: Vec<String>,
    pub batch: Option<BatchErgebnis>,
    pub gwg_vollstaendig: bool,
    pub ergebnisse: Vec<VerweisErgebnis>,
    /// What a binary checker that ignores completeness would claim (partial import only).
    pub ohne_vollstaendigkeitsschutz: Vec<VerweisErgebnis>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Quelle {
    pub gii_slug: String,
    pub datei: String,
    pub sha256: String,
    pub bytes: usize,
    pub fassung_stand: String,
    pub vollstaendig: bool,
    pub einheiten: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct AnchorBericht {
    pub werkzeug: String,
    pub drucksache: String,
    pub hinweis: String,
    pub stichtag: String,
    pub zitierende_stelle: String,
    pub zitat: String,
    pub byte_span: (usize, usize),
    pub ao: Quelle,
    pub gwg: Quelle,
    pub teilimport: Quelle,
    pub szenarien: Vec<Szenario>,
    pub zertifikat: Option<String>,
    pub dauer_ms: u128,
}

fn quelle(idx: &NormIndex) -> Quelle {
    Quelle {
        gii_slug: idx.gii_slug.clone(),
        datei: idx.source_path.clone(),
        sha256: idx.source_sha256.clone(),
        bytes: idx.source_bytes,
        fassung_stand: idx.fassung_stand.clone(),
        vollstaendig: idx.vollstaendig,
        einheiten: idx.einheiten.len(),
    }
}

/// GwG references in AO § 31b Abs. 3a (deduplicated by target, in text order).
pub fn gwg_verweise(ao: &NormIndex, reg: &GesetzRegistry) -> Result<Vec<Verweis>> {
    let out = gwg_verweise_an(ao, EINHEIT, ABSATZ, reg)?;
    if out.is_empty() {
        bail!("keine GwG-Verweise in AO {EINHEIT} Abs. {ABSATZ} erkannt");
    }
    Ok(out)
}

/// GwG references of one paragraph, its numbers included (deduplicated by target, in text
/// order).
fn gwg_verweise_an(
    idx: &NormIndex,
    enbez: &str,
    absatz: &str,
    reg: &GesetzRegistry,
) -> Result<Vec<Verweis>> {
    let e = idx
        .einheit(enbez)
        .with_context(|| format!("{enbez} fehlt in {}", idx.gii_slug))?;
    let a = e
        .gliederung
        .iter()
        .find(|a| a.label == absatz)
        .with_context(|| format!("{enbez} Abs. {absatz} fehlt in {}", idx.gii_slug))?;
    let stellen = std::iter::once(None)
        .chain(a.nummern.iter().map(Some))
        .map(|nummer| Stelle {
            einheit: e,
            absatz: a,
            nummer,
            buchstabe: None,
        });
    let mut gesehen = BTreeSet::new();
    let mut out = Vec::new();
    for st in stellen {
        let text = ohne_hinweise(st.text());
        for r in extrahiere_an(&st, &text, reg, &idx.gii_slug) {
            if r.ziel_slug.as_deref() != Some(GWG) {
                continue;
            }
            let v = verweis_aus(idx, &st, &text, &r, allgemeine_funktion(&r));
            if gesehen.insert((v.ziel_einheit.clone(), v.ziel_pfad.anzeige())) {
                out.push(v);
            }
        }
    }
    Ok(out)
}

fn ergebnisse(gwg: &NormIndex, vs: &[Verweis]) -> Vec<VerweisErgebnis> {
    vs.iter()
        .map(|v| VerweisErgebnis {
            verweis: v.quelle.anzeige(),
            ziel: v.ziel_anzeige(),
            ziel_einheit: v.ziel_einheit.clone(),
            fundtext: v.fundtext.clone(),
            status: pruefe_verweis_in(gwg, v),
        })
        .collect()
}

/// Truncates the raw GwG bytes right before the norm `§ 50` (in memory, never on disk).
fn teilimport(bytes: &[u8], path: &str) -> Result<NormIndex> {
    let s = std::str::from_utf8(bytes).context("GwG nicht UTF-8")?;
    let marke = s
        .find("<enbez>§ 50</enbez>")
        .context("GwG § 50 nicht gefunden")?;
    let schnitt = s[..marke]
        .rfind("<norm")
        .context("Normanfang nicht gefunden")?;
    let idx = parse_bytes(
        &bytes[..schnitt],
        GWG,
        &format!("{path} [abgeschnitten bei Byte {schnitt}]"),
    );
    if idx.vollstaendig {
        bail!("abgeschnittener GwG-Import wurde nicht als unvollständig erkannt");
    }
    Ok(idx)
}

/// Lean `replaceWords` ops: the effect of a text-level word replacement on the reference graph.
fn verweis_umleitungen(vorher: &[Verweis], nachher: &[Verweis]) -> Result<Vec<(String, String)>> {
    if vorher.len() != nachher.len() {
        bail!(
            "Wortersetzung ändert die Zahl der Verweise ({} → {})",
            vorher.len(),
            nachher.len()
        );
    }
    let mut out: Vec<(String, String)> = Vec::new();
    for (a, b) in vorher.iter().zip(nachher) {
        if a.ziel_pfad != b.ziel_pfad {
            bail!(
                "Wortersetzung ändert einen Zielpfad: {} → {}",
                a.ziel_anzeige(),
                b.ziel_anzeige()
            );
        }
        if a.ziel_einheit != b.ziel_einheit {
            let p = (a.ziel_einheit.clone(), b.ziel_einheit.clone());
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    Ok(out)
}

pub struct AnchorLauf {
    pub bericht: AnchorBericht,
    pub zertifikat: Option<lean_gen::Zertifikat>,
}

pub fn pruefen(data_dir: &Path, fixture: &Path, lean_dir: &Path) -> Result<AnchorLauf> {
    let t0 = std::time::Instant::now();
    let gesetz = Aenderungsgesetz::laden(fixture)?;
    let art = |b: &str| {
        gesetz
            .artikel(b)
            .with_context(|| format!("{b} fehlt in {}", fixture.display()))
    };
    let (art10, art19) = (art("Art. 10")?, art("Art. 19")?);
    let alle: Vec<&Aenderungsartikel> = gesetz.artikel.iter().collect();
    let umgekehrt: Vec<&Aenderungsartikel> = alle.iter().rev().copied().collect();
    let tag = gesetz.stichtag.as_str();

    let k = korpus_aus_slugs(data_dir, &[AO, GWG])?;
    let reg = &k.registry;
    let ao = k.get(AO).context("AO fehlt")?;
    let gwg = k.get(GWG).context("GwG fehlt")?;
    let mut stand = Rechtsstand::default();
    stand.dokumente.insert(AO.into(), ao.clone());
    stand.dokumente.insert(GWG.into(), gwg.clone());

    let ist = gwg_verweise(ao, reg)?;
    let mut szenarien = Vec::new();
    szenarien.push(Szenario {
        name: "ist_stand".into(),
        beschreibung: "Geltende Fassung: AO § 31b Abs. 3a gegen den vollständigen GwG-Index".into(),
        artikel: vec![],
        batch: None,
        gwg_vollstaendig: gwg.vollstaendig,
        ergebnisse: ergebnisse(gwg, &ist),
        ohne_vollstaendigkeitsschutz: vec![],
    });

    let zustand = |name: &str,
                   beschreibung: &str,
                   arts: &[&Aenderungsartikel]|
     -> Result<(Szenario, Vec<Verweis>)> {
        let (neu, erg) = anwende_batch(&stand, arts, tag)?;
        let ao_n = &neu.dokumente[AO];
        let gwg_n = &neu.dokumente[GWG];
        let vs = gwg_verweise(ao_n, reg)?;
        Ok((
            Szenario {
                name: name.into(),
                beschreibung: beschreibung.into(),
                artikel: arts.iter().map(|a| a.bezeichnung.clone()).collect(),
                batch: Some(erg),
                gwg_vollstaendig: gwg_n.vollstaendig,
                ergebnisse: ergebnisse(gwg_n, &vs),
                ohne_vollstaendigkeitsschutz: vec![],
            },
            vs,
        ))
    };
    let (naiv, naiv_vs) = zustand(
        "naiv_nur_art10",
        "Nur Art. 10 angewendet (AO § 31b Abs. 3a neu gefasst, GwG § 50a noch nicht eingefügt)",
        &[art10],
    )?;
    let (atomar, _) = zustand(
        "atomar_art10_art19",
        "Stichtags-atomar: Art. 10 und Art. 19 (Art. 26 Abs. 2: Tag nach der Verkündung) gemeinsam",
        &[art10, art19],
    )?;
    let (alle_sz, _) = zustand(
        "stichtag_alle_artikel",
        "Alle modellierten Artikel am Stichtag: Art. 10 und Art. 19 wirksam, ereignisabhängige Artikel unentscheidbar, spätere Stichtage nicht wirksam",
        &alle,
    )?;
    let (umgekehrt_sz, _) = zustand(
        "stichtag_alle_umgekehrt",
        "Gleicher Stichtag in umgekehrter Artikelreihenfolge (Ergebnis muss identisch sein)",
        &umgekehrt,
    )?;
    if umgekehrt_sz
        .ergebnisse
        .iter()
        .map(|e| e.status)
        .ne(alle_sz.ergebnisse.iter().map(|e| e.status))
    {
        bail!("Stichtags-Batch ist reihenfolgeabhängig");
    }
    szenarien.extend([naiv, atomar, alle_sz, umgekehrt_sz]);

    let roh = std::fs::read(&gwg.source_path).with_context(|| gwg.source_path.clone())?;
    if sha256_hex(&roh) != gwg.source_sha256 {
        bail!("GwG-Datei hat sich während des Laufs geändert");
    }
    let teil = teilimport(&roh, &gwg.source_path)?;
    let mut geschuetzt_aus = teil.clone();
    geschuetzt_aus.vollstaendig = true;
    szenarien.push(Szenario {
        name: "teilimport".into(),
        beschreibung: format!(
            "Abgeschnittener GwG-Import ({} von {} Einheiten, Grund: {}): Vollständigkeitsschutz",
            teil.einheiten.len(),
            gwg.einheiten.len(),
            teil.unvollstaendig_grund.clone().unwrap_or_default()
        ),
        artikel: vec![],
        batch: None,
        gwg_vollstaendig: teil.vollstaendig,
        ergebnisse: ergebnisse(&teil, &ist),
        ohne_vollstaendigkeitsschutz: ergebnisse(&geschuetzt_aus, &ist),
    });

    let st = ao
        .einheit(EINHEIT)
        .and_then(|e| e.gliederung.iter().find(|a| a.label == ABSATZ));
    let zitat = st.map(|a| a.eigentext.clone()).unwrap_or_default();
    let byte_span = st.map(|a| a.byte_span).unwrap_or_default();

    let ctx = LeanKontext {
        stand: &stand,
        reg,
        ist: &ist,
    };
    let zert = zertifikat(
        lean_dir, &gesetz, &ctx, ao, gwg, &teil, &naiv_vs, &szenarien, &zitat, byte_span,
    )?;

    let bericht = AnchorBericht {
        werkzeug: format!("leanrecht {}", env!("CARGO_PKG_VERSION")),
        drucksache: gesetz.drucksache.clone(),
        hinweis: gesetz.hinweis.clone(),
        stichtag: gesetz.stichtag.clone(),
        zitierende_stelle: format!("{} {EINHEIT} Abs. {ABSATZ}", ao.jurabk),
        zitat,
        byte_span,
        ao: quelle(ao),
        gwg: quelle(gwg),
        teilimport: quelle(&teil),
        szenarien,
        zertifikat: Some(zert.modul.clone()),
        dauer_ms: t0.elapsed().as_millis(),
    };
    Ok(AnchorLauf {
        bericht,
        zertifikat: Some(zert),
    })
}

fn status_liste<'a>(es: impl IntoIterator<Item = &'a VerweisErgebnis>) -> String {
    let v: Vec<&str> = es.into_iter().map(|e| pruef_status(e.status)).collect();
    format!("[{}]", v.join(", "))
}

/// What the Lean translation of a patch op needs: the unpatched documents (each op is applied
/// to a copy of its target document, so the Lean op carries exactly what Rust produced).
struct LeanKontext<'a> {
    stand: &'a Rechtsstand,
    reg: &'a GesetzRegistry,
    ist: &'a [Verweis],
}

/// Lean name of an article: "Art. 10" → `art10`, "Art. 23 Abs. 9" → `art23_abs_9`.
fn lean_name(bezeichnung: &str) -> String {
    let rest = bezeichnung.trim_start_matches("Art.").trim();
    let mut n = String::from("art");
    let mut trenner = false;
    for c in rest.chars() {
        if c.is_ascii_alphanumeric() {
            if trenner && n.len() > 3 {
                n.push('_');
            }
            trenner = false;
            n.push(c.to_ascii_lowercase());
        } else {
            trenner = true;
        }
    }
    n
}

/// Translates one patch op into Lean `PatchOp` terms. Every op is either translated faithfully
/// or rejected: an op is never silently dropped from the certificate.
fn op_lean(op: &PatchOp, art: &Aenderungsartikel, ctx: &LeanKontext) -> Result<Vec<String>> {
    let gepatcht = || -> Result<NormIndex> {
        let mut d = ctx
            .stand
            .dokumente
            .get(&art.ziel_slug)
            .with_context(|| {
                format!(
                    "{}: Zieldokument {} nicht geladen, Befehl nicht nach Lean übersetzbar",
                    art.bezeichnung, art.ziel_slug
                )
            })?
            .clone();
        anwende_op(&mut d, op).with_context(|| art.bezeichnung.clone())?;
        Ok(d)
    };
    match op {
        PatchOp::ReplaceWords { enbez, absatz, .. } => {
            if art.ziel_slug != AO || enbez != EINHEIT || absatz.as_deref() != Some(ABSATZ) {
                bail!(
                    "{}: Wortersetzung außerhalb von AO {EINHEIT} Abs. {ABSATZ} ist im Ankerzertifikat nicht übersetzbar",
                    art.bezeichnung
                );
            }
            let nachher = gwg_verweise(&gepatcht()?, ctx.reg)?;
            let umleitungen = verweis_umleitungen(ctx.ist, &nachher)?;
            if umleitungen.is_empty() {
                bail!(
                    "{}: Wortersetzung ohne Wirkung auf den Verweisgraphen ist nicht übersetzbar",
                    art.bezeichnung
                );
            }
            Ok(umleitungen
                .iter()
                .map(|(alt, neu)| {
                    format!(
                        ".replaceWords {} (some {}) {} {}",
                        lean_str(enbez),
                        lean_str(ABSATZ),
                        lean_str(alt),
                        lean_str(neu)
                    )
                })
                .collect())
        }
        PatchOp::ReplaceAbsatz { enbez, absatz, .. } => {
            let d = gepatcht()?;
            let a = d
                .einheit(enbez)
                .and_then(|e| e.gliederung.iter().find(|a| &a.label == absatz))
                .with_context(|| format!("{}: {enbez} Abs. {absatz} fehlt", art.bezeichnung))?;
            // Only GwG references are tracked by the anchor's reference graph.
            let neue = gwg_verweise_an(&d, enbez, absatz, ctx.reg)?;
            // Continuation lines must stay right of the op head (Lean's column rule).
            let neue: Vec<String> = neue
                .iter()
                .map(|v| lean_gen::verweis(v).replace('\n', "\n          "))
                .collect();
            Ok(vec![format!(
                ".replaceAbsatz {} {}\n        [{}]",
                lean_str(enbez),
                lean_gen::absatz_eintrag(a),
                neue.join(",\n         ")
            )])
        }
        PatchOp::InsertParagraf { enbez, .. } => {
            let d = gepatcht()?;
            let e = d
                .einheit(enbez)
                .with_context(|| format!("{}: {enbez} nicht eingefügt", art.bezeichnung))?;
            Ok(vec![format!(
                ".insertParagraf {}",
                lean_gen::einheit_eintrag(e, true)
            )])
        }
        PatchOp::RepealParagraf { enbez } => {
            Ok(vec![format!(".repealParagraf {}", lean_str(enbez))])
        }
        PatchOp::EventDependentUndecidable { beschreibung } => Ok(vec![format!(
            ".eventDependentUndecidable {}",
            lean_str(beschreibung)
        )]),
        PatchOp::RepealAbsatz { .. }
        | PatchOp::RepealNummer { .. }
        | PatchOp::RenumberAbsaetze { .. }
        | PatchOp::InsertAbsatz { .. }
        | PatchOp::ReplaceParagraf { .. }
        | PatchOp::NichtUnterstuetzt { .. } => bail!(
            "{}: {op:?} ist im Ankerzertifikat nicht übersetzbar (siehe ci-lint)",
            art.bezeichnung
        ),
    }
}

/// The single target unit whose citations the amendment removes and the one it adds.
fn umstellung(vorher: &[Verweis], nachher: &[Verweis]) -> Result<(String, String)> {
    let ziele = |vs: &[Verweis]| -> BTreeSet<String> {
        vs.iter().map(|v| v.ziel_einheit.clone()).collect()
    };
    let (v, n) = (ziele(vorher), ziele(nachher));
    let weg: Vec<&String> = v.difference(&n).collect();
    let neu: Vec<&String> = n.difference(&v).collect();
    match (weg.as_slice(), neu.as_slice()) {
        ([w], [z]) => Ok(((*w).clone(), (*z).clone())),
        _ => bail!("Art. 10 stellt nicht genau ein Ziel um: entfällt {weg:?}, neu {neu:?}"),
    }
}

#[allow(clippy::too_many_arguments)]
fn zertifikat(
    lean_dir: &Path,
    gesetz: &Aenderungsgesetz,
    ctx: &LeanKontext,
    ao: &NormIndex,
    gwg: &NormIndex,
    teil: &NormIndex,
    naiv_vs: &[Verweis],
    szenarien: &[Szenario],
    zitat: &str,
    byte_span: (usize, usize),
) -> Result<lean_gen::Zertifikat> {
    let modul = "Anchor_AO31b3a_GwG50c";
    let ist = ctx.ist;
    let sz = |n: &str| {
        szenarien
            .iter()
            .find(|s| s.name == n)
            .with_context(|| n.to_string())
    };
    let (alt, neu) = umstellung(ist, naiv_vs)?;
    let status_fuer = |n: &str| -> Result<String> {
        let es: Vec<&VerweisErgebnis> = sz(n)?
            .ergebnisse
            .iter()
            .filter(|e| e.ziel_einheit == neu)
            .collect();
        Ok(status_liste(es))
    };
    let refs: Vec<&Verweis> = ist.iter().chain(naiv_vs).collect();
    let auswahl = Auswahl::fuer(gwg, &refs);
    let mut s = String::new();
    let _ = writeln!(s, "{MARKER_ANCHOR} — nicht von Hand bearbeiten");
    let _ = writeln!(s, "import LeanRecht.Kernel\n");
    let _ = writeln!(
        s,
        "/-!\n# Anker: AO § 31b Abs. 3a → GwG § 50c ({})\n",
        gesetz.drucksache
    );
    if let Some(t) = &gesetz.titel {
        let _ = writeln!(s, "{}\n", t.replace("-/", "- /"));
    }
    if let Some(q) = &gesetz.quelle {
        let _ = writeln!(
            s,
            "Quelle: {} (SHA-256 `{}`, abgerufen {})\n",
            q.url, q.sha256, q.abgerufen
        );
    }
    let _ = writeln!(s, "Hinweis: {}\n", gesetz.hinweis.replace("-/", "- /"));
    if let Some(v) = &gesetz.inkrafttretensvorschrift {
        let _ = writeln!(s, "Inkrafttreten ({}, {}):", v.artikel, v.fundstelle);
        for a in &v.absaetze {
            let _ = writeln!(s, "* {}", a.wortlaut.replace("-/", "- /"));
        }
        let _ = writeln!(s);
    }
    let _ = writeln!(
        s,
        "* Zitierende Stelle: `{}` (SHA-256 `{}`), Bytes [{}, {})",
        ao.source_path, ao.source_sha256, byte_span.0, byte_span.1
    );
    let _ = writeln!(s, "* Wortlaut: „{}“", zitat.replace("-/", "- /"));
    let _ = writeln!(
        s,
        "* Ziel: `{}` (SHA-256 `{}`, {})",
        gwg.source_path, gwg.source_sha256, gwg.fassung_stand
    );
    let _ = writeln!(
        s,
        "* Teilimport: `{}` (SHA-256 `{}`)",
        teil.source_path, teil.source_sha256
    );
    let _ = writeln!(s, "-/\n");
    let _ = writeln!(s, "namespace LeanRecht.Certs.{modul}\nopen LeanRecht\n");
    let _ = writeln!(s, "def tag : String := {}\n", lean_str(&gesetz.stichtag));
    let _ = writeln!(
        s,
        "def gwgIst : DokumentIndex :=\n  {}\n",
        lean_gen::dokument_index(gwg, &auswahl, gwg.vollstaendig)
    );
    let teil_refs: Vec<&Verweis> = ist.iter().collect();
    let teil_auswahl = Auswahl::fuer(teil, &teil_refs);
    let _ = writeln!(
        s,
        "/-- Real abgeschnittener GwG-Import (alle Einheiten vor § 50). -/"
    );
    let _ = writeln!(
        s,
        "def gwgTeil : DokumentIndex :=\n  {}\n",
        lean_gen::dokument_index(teil, &teil_auswahl, teil.vollstaendig)
    );
    let mut namen = Vec::new();
    for (i, v) in ist.iter().enumerate() {
        let n = format!("v{i}");
        let _ = writeln!(s, "/-- {} -/", v.ziel_anzeige().replace("-/", "- /"));
        let _ = writeln!(s, "def {n} : Verweis :=\n  {}\n", lean_gen::verweis(v));
        namen.push(n);
    }
    let _ = writeln!(
        s,
        "def stand : Rechtsstand :=\n  {{ dokumente := [gwgIst], verweise := [{}] }}\n",
        namen.join(", ")
    );
    let mut art_namen: Vec<(String, String)> = Vec::new();
    let mut ereignis: Vec<String> = Vec::new();
    for a in &gesetz.artikel {
        let n = lean_name(&a.bezeichnung);
        if art_namen.iter().any(|(_, x)| x == &n) {
            bail!("Lean-Name {n} für {} ist nicht eindeutig", a.bezeichnung);
        }
        let ink = match &a.inkrafttreten {
            Inkrafttreten::Stichtag(t) => format!(".stichtag {}", lean_str(t)),
            Inkrafttreten::Ereignisabhaengig(e) => {
                ereignis.push(n.clone());
                format!(".ereignisabhaengig {}", lean_str(e))
            }
            Inkrafttreten::NichtErkannt(t) => {
                bail!("{}: Inkrafttreten nicht erkannt ({t})", a.bezeichnung)
            }
        };
        let mut ops: Vec<String> = Vec::new();
        for o in &a.ops {
            ops.extend(op_lean(o, a, ctx)?);
        }
        let _ = writeln!(
            s,
            "def {n} : Aenderungsartikel :=\n  {{ bezeichnung := {}, zielSlug := {}, inkrafttreten := {ink},\n    ops := [{}] }}\n",
            lean_str(&a.bezeichnung),
            lean_str(&a.ziel_slug),
            ops.join(",\n      ")
        );
        art_namen.push((a.bezeichnung.clone(), n));
    }
    let an = |b: &str| -> Result<String> {
        art_namen
            .iter()
            .find(|(x, _)| x == b)
            .map(|(_, n)| n.clone())
            .with_context(|| format!("{b} fehlt"))
    };
    let (a10, a19) = (an("Art. 10")?, an("Art. 19")?);
    let alle: Vec<&str> = art_namen.iter().map(|(_, n)| n.as_str()).collect();
    let umgekehrt: Vec<&str> = alle.iter().rev().copied().collect();
    let _ = writeln!(
        s,
        "def alle : List Aenderungsartikel := [{}]\n",
        alle.join(", ")
    );
    let _ = writeln!(
        s,
        "def alleUmgekehrt : List Aenderungsartikel := [{}]\n",
        umgekehrt.join(", ")
    );
    let unentscheidbar: Vec<String> = sz("stichtag_alle_artikel")?
        .batch
        .as_ref()
        .context("Batch fehlt")?
        .unentscheidbar
        .iter()
        .map(|b| lean_str(b))
        .collect();
    let q = format!(
        "{} {} (some {})",
        lean_str(AO),
        lean_str(EINHEIT),
        lean_str(ABSATZ)
    );
    let (alt_l, neu_l) = (lean_str(&alt), lean_str(&neu));
    let rd = "set_option maxRecDepth 200000 in";
    let _ = writeln!(
        s,
        "{rd}\n/-- Geltende Fassung: der Verweis auf {alt} GwG geht ins Leere. -/"
    );
    let _ = writeln!(
        s,
        "theorem ist_stand : pruefeAlle stand = {} := by decide\n",
        status_liste(&sz("ist_stand")?.ergebnisse)
    );
    let _ = writeln!(
        s,
        "{rd}\n/-- Art. 10 allein: AO § 31b Abs. 3a nennt danach {neu} statt {alt} GwG; {neu} fehlt\nnoch, bis Art. 19 es am selben Stichtag einfügt. -/"
    );
    let _ = writeln!(
        s,
        "theorem naiv_nur_art10 :\n    {alt_l} ∈ zieleVon stand {q} ∧\n    {neu_l} ∉ zieleVon stand {q} ∧\n    {neu_l} ∈ zieleVon (anwendeBatch stand [{a10}] tag) {q} ∧\n    {alt_l} ∉ zieleVon (anwendeBatch stand [{a10}] tag) {q} ∧\n    statusFuer (anwendeBatch stand [{a10}] tag) {neu_l} = {} ∧\n    statusFuer (anwendeBatch stand [{a10}, {a19}] tag) {neu_l} = {} ∧\n    pruefeAlle (anwendeBatch stand [{a10}] tag) = {} := by decide\n",
        status_fuer("naiv_nur_art10")?,
        status_fuer("atomar_art10_art19")?,
        status_liste(&sz("naiv_nur_art10")?.ergebnisse)
    );
    let _ = writeln!(
        s,
        "{rd}\n/-- Stichtags-atomar (Art. 26 Abs. 2): Art. 10 und Art. 19 gemeinsam – alle Ziele vorhanden. -/"
    );
    let _ = writeln!(
        s,
        "theorem atomar : pruefeAlle (anwendeBatch stand [{a10}, {a19}] tag) = {} := by decide\n",
        status_liste(&sz("atomar_art10_art19")?.ergebnisse)
    );
    let _ = writeln!(
        s,
        "{rd}\n/-- Alle modellierten Artikel am Stichtag (ereignisabhängige bleiben unangewendet). -/"
    );
    let _ = writeln!(
        s,
        "theorem stichtag_alle : pruefeAlle (anwendeBatch stand alle tag) = {} := by decide\n",
        status_liste(&sz("stichtag_alle_artikel")?.ergebnisse)
    );
    let _ = writeln!(s, "{rd}");
    let _ = writeln!(
        s,
        "theorem atomar_reihenfolgeunabhaengig :\n    pruefeAlle (anwendeBatch stand alleUmgekehrt tag) =\n      pruefeAlle (anwendeBatch stand alle tag) := by decide\n"
    );
    let _ = writeln!(
        s,
        "theorem ereignisabhaengig_unentscheidbar : unentscheidbareArtikel alle tag = [{}] := by decide\n",
        unentscheidbar.join(", ")
    );
    if !ereignis.is_empty() {
        let muster = vec!["h"; ereignis.len()].join(" | ");
        let _ = writeln!(
            s,
            "theorem ereignisabhaengige_wirkungslos : anwendeBatch stand [{e}] tag = stand :=\n  anwendeBatch_ereignis_noop stand [{e}] tag (by\n    intro a h\n    simp only [List.mem_cons, List.not_mem_nil, or_false] at h\n    rcases h with {muster}\n    all_goals (subst h; exact ⟨_, rfl⟩))\n",
            e = ereignis.join(", ")
        );
    }
    let _ = writeln!(
        s,
        "{rd}\n/-- Teilimport: ohne Vollständigkeitsnachweis bleibt jeder Verweis offen. -/"
    );
    let _ = writeln!(
        s,
        "theorem teilimport : pruefeAlle {{ stand with dokumente := [gwgTeil] }} = {} := by decide\n",
        status_liste(&sz("teilimport")?.ergebnisse)
    );
    let _ = writeln!(
        s,
        "theorem teilimport_jeder_pfad (enbez : String) (p : Pfad) : pruefePfad gwgTeil enbez p = .datenlageOffen :=\n  partial_import_pfad_open gwgTeil enbez p rfl\n"
    );
    let _ = writeln!(s, "end LeanRecht.Certs.{modul}");
    Ok(lean_gen::Zertifikat {
        datei: lean_dir
            .join("LeanRecht/Certs")
            .join(format!("{modul}.lean")),
        modul: format!("LeanRecht.Certs.{modul}"),
        inhalt: s,
    })
}

pub fn standard_fixture(repo: &Path) -> PathBuf {
    repo.join("fixtures/br_drs_692_26.json")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::patch::Inkrafttreten;

    fn artikel(slug: &str, op: PatchOp) -> Aenderungsartikel {
        Aenderungsartikel {
            bezeichnung: "Art. 99".into(),
            ziel_slug: slug.into(),
            inkrafttreten: Inkrafttreten::Stichtag("T".into()),
            ops: vec![op],
        }
    }

    #[test]
    fn lean_translation_fails_loudly() {
        let stand = Rechtsstand::default();
        let reg = GesetzRegistry::default();
        let ctx = LeanKontext {
            stand: &stand,
            reg: &reg,
            ist: &[],
        };
        // Target document not loaded: no silent empty op list.
        let op = PatchOp::ReplaceAbsatz {
            enbez: "§ 1".into(),
            absatz: "1".into(),
            text: "(1) x".into(),
        };
        assert!(op_lean(&op, &artikel("bbesg", op.clone()), &ctx).is_err());
        let op = PatchOp::InsertParagraf {
            enbez: "§ 1".into(),
            titel: None,
            text: "(1) x".into(),
        };
        assert!(op_lean(&op, &artikel("bbesg", op.clone()), &ctx).is_err());
        // Word replacement outside the anchor paragraph has no graph translation.
        let op = PatchOp::ReplaceWords {
            enbez: "§ 2".into(),
            absatz: None,
            alt: "a".into(),
            neu: "b".into(),
        };
        assert!(op_lean(&op, &artikel(AO, op.clone()), &ctx).is_err());
        // Event-dependent ops translate without a document.
        let op = PatchOp::EventDependentUndecidable {
            beschreibung: "x".into(),
        };
        assert_eq!(
            op_lean(&op, &artikel("bbesg", op.clone()), &ctx).unwrap(),
            vec![".eventDependentUndecidable \"x\"".to_string()]
        );
    }

    #[test]
    fn lean_names_are_identifiers() {
        assert_eq!(lean_name("Art. 10"), "art10");
        assert_eq!(lean_name("Art. 23 Abs. 9"), "art23_abs_9");
        assert_eq!(lean_name("Art. 13 Nr. 1 Buchst. b"), "art13_nr_1_buchst_b");
        assert_eq!(lean_name("Art. 13 Nr. 2–4"), "art13_nr_2_4");
    }
}
