//! Phase 1A anchor: AO § 31b Abs. 3a → GwG § 50c and its repair by BR-Drs. 692/26.
//!
//! Four states are checked on the real GII files: the current law, the naive application of
//! Art. 10 alone, the Stichtag-atomic batch (Art. 10 + Art. 19, Art. 26 undecidable) and a
//! truncated GwG import (partial-import guard).

use crate::citations::GesetzRegistry;
use crate::gii::{parse_bytes, sha256_hex};
use crate::lean_gen::{self, Auswahl, MARKER_ANCHOR, lean_str, pruef_status};
use crate::model::{NormIndex, PruefStatus, Verweis, pruefe_verweis_in};
use crate::patch::{Aenderungsgesetz, BatchErgebnis, PatchOp, Rechtsstand, anwende_batch};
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
    let e = ao
        .einheit(EINHEIT)
        .with_context(|| format!("{EINHEIT} fehlt in {AO}"))?;
    let a = e
        .gliederung
        .iter()
        .find(|a| a.label == ABSATZ)
        .with_context(|| format!("{EINHEIT} Abs. {ABSATZ} fehlt in {AO}"))?;
    let st = Stelle {
        einheit: e,
        absatz: a,
        nummer: None,
        buchstabe: None,
    };
    let text = ohne_hinweise(st.text());
    let mut gesehen = BTreeSet::new();
    let mut out = Vec::new();
    for r in extrahiere_an(&st, &text, reg, AO) {
        if r.ziel_slug.as_deref() != Some(GWG) {
            continue;
        }
        let v = verweis_aus(ao, &st, &text, &r, allgemeine_funktion(&r));
        if gesehen.insert((v.ziel_einheit.clone(), v.ziel_pfad.anzeige())) {
            out.push(v);
        }
    }
    if out.is_empty() {
        bail!("keine GwG-Verweise in AO {EINHEIT} Abs. {ABSATZ} erkannt");
    }
    Ok(out)
}

fn ergebnisse(gwg: &NormIndex, vs: &[Verweis]) -> Vec<VerweisErgebnis> {
    vs.iter()
        .map(|v| VerweisErgebnis {
            verweis: v.quelle.anzeige(),
            ziel: v.ziel_anzeige(),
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

/// Lean `replaceWords` ops: the effect of a text-level Art. 10 on the reference graph.
fn verweis_umleitungen(vorher: &[Verweis], nachher: &[Verweis]) -> Result<Vec<(String, String)>> {
    if vorher.len() != nachher.len() {
        bail!(
            "Art. 10 ändert die Zahl der Verweise ({} → {})",
            vorher.len(),
            nachher.len()
        );
    }
    let mut out: Vec<(String, String)> = Vec::new();
    for (a, b) in vorher.iter().zip(nachher) {
        if a.ziel_pfad != b.ziel_pfad {
            bail!(
                "Art. 10 ändert einen Zielpfad: {} → {}",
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
    let (art10, art19, art26) = (art("Art. 10")?, art("Art. 19")?, art("Art. 26")?);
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
                   arts: &[&crate::patch::Aenderungsartikel]|
     -> Result<(Szenario, Vec<Verweis>, Rechtsstand)> {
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
            neu,
        ))
    };
    let (naiv, naiv_vs, _) = zustand(
        "naiv_nur_art10",
        "Nur Art. 10 angewendet (AO-Verweis umgestellt, GwG § 50a noch nicht eingefügt)",
        &[art10],
    )?;
    let (atomar, _, atomar_stand) = zustand(
        "atomar_art10_art19_art26",
        "Stichtags-atomar: Art. 10 und Art. 19 gemeinsam, Art. 26 ereignisabhängig (unentscheidbar)",
        &[art10, art19, art26],
    )?;
    let (umgekehrt, _, _) = zustand(
        "atomar_umgekehrte_reihenfolge",
        "Gleicher Stichtag in umgekehrter Artikelreihenfolge (Ergebnis muss identisch sein)",
        &[art26, art19, art10],
    )?;
    if umgekehrt
        .ergebnisse
        .iter()
        .map(|e| e.status)
        .ne(atomar.ergebnisse.iter().map(|e| e.status))
    {
        bail!("Stichtags-Batch ist reihenfolgeabhängig");
    }
    szenarien.extend([naiv, atomar, umgekehrt]);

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

    let umleitungen = verweis_umleitungen(&ist, &naiv_vs)?;
    let eingefuegt = atomar_stand.dokumente[GWG]
        .einheiten
        .iter()
        .filter(|e| gwg.einheit(&e.enbez).is_none())
        .cloned()
        .collect::<Vec<_>>();
    let zert = zertifikat(
        lean_dir,
        &gesetz,
        ao,
        gwg,
        &teil,
        &ist,
        &szenarien,
        &umleitungen,
        &eingefuegt,
        &zitat,
        byte_span,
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

fn status_liste(s: &Szenario) -> String {
    let v: Vec<&str> = s
        .ergebnisse
        .iter()
        .map(|e| pruef_status(e.status))
        .collect();
    format!("[{}]", v.join(", "))
}

fn op_lean(
    op: &PatchOp,
    umleitungen: &[(String, String)],
    eingefuegt: &[crate::model::NormEinheit],
) -> Vec<String> {
    match op {
        PatchOp::ReplaceWords { enbez, absatz, .. } => umleitungen
            .iter()
            .map(|(alt, neu)| {
                format!(
                    ".replaceWords {} {} {} {}",
                    lean_str(enbez),
                    absatz
                        .as_ref()
                        .map(|a| format!("(some {})", lean_str(a)))
                        .unwrap_or("none".into()),
                    lean_str(alt),
                    lean_str(neu)
                )
            })
            .collect(),
        PatchOp::InsertParagraf { enbez, .. } => eingefuegt
            .iter()
            .filter(|e| &e.enbez == enbez)
            .map(|e| format!(".insertParagraf {}", lean_gen::einheit_eintrag(e, true)))
            .collect(),
        PatchOp::RepealParagraf { enbez } => vec![format!(".repealParagraf {}", lean_str(enbez))],
        PatchOp::EventDependentUndecidable { beschreibung } => {
            vec![format!(
                ".eventDependentUndecidable {}",
                lean_str(beschreibung)
            )]
        }
        PatchOp::ReplaceAbsatz { .. } => vec![],
    }
}

#[allow(clippy::too_many_arguments)]
fn zertifikat(
    lean_dir: &Path,
    gesetz: &Aenderungsgesetz,
    ao: &NormIndex,
    gwg: &NormIndex,
    teil: &NormIndex,
    ist: &[Verweis],
    szenarien: &[Szenario],
    umleitungen: &[(String, String)],
    eingefuegt: &[crate::model::NormEinheit],
    zitat: &str,
    byte_span: (usize, usize),
) -> Result<lean_gen::Zertifikat> {
    let modul = "Anchor_AO31b3a_GwG50c";
    let sz = |n: &str| {
        szenarien
            .iter()
            .find(|s| s.name == n)
            .with_context(|| n.to_string())
    };
    let refs: Vec<&Verweis> = ist.iter().collect();
    let mut auswahl = Auswahl::fuer(gwg, &refs);
    for (_, neu) in umleitungen {
        auswahl.detail.insert(neu.clone());
    }
    let mut s = String::new();
    let _ = writeln!(s, "{MARKER_ANCHOR} — nicht von Hand bearbeiten");
    let _ = writeln!(s, "import LeanRecht.Kernel\n");
    let _ = writeln!(
        s,
        "/-!\n# Anker: AO § 31b Abs. 3a → GwG § 50c ({})\n",
        gesetz.drucksache
    );
    let _ = writeln!(s, "Hinweis: {}\n", gesetz.hinweis.replace("-/", "- /"));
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
    let teil_auswahl = Auswahl::fuer(teil, &refs);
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
    let mut art_namen = Vec::new();
    for a in &gesetz.artikel {
        let n = format!(
            "art{}",
            a.bezeichnung
                .chars()
                .filter(|c| c.is_ascii_digit())
                .collect::<String>()
        );
        let ink = match &a.inkrafttreten {
            crate::patch::Inkrafttreten::Stichtag(t) => format!(".stichtag {}", lean_str(t)),
            crate::patch::Inkrafttreten::Ereignisabhaengig(e) => {
                format!(".ereignisabhaengig {}", lean_str(e))
            }
        };
        let ops: Vec<String> = a
            .ops
            .iter()
            .flat_map(|o| op_lean(o, umleitungen, eingefuegt))
            .collect();
        let _ = writeln!(
            s,
            "def {n} : Aenderungsartikel :=\n  {{ bezeichnung := {}, zielSlug := {}, inkrafttreten := {ink},\n    ops := [{}] }}\n",
            lean_str(&a.bezeichnung),
            lean_str(&a.ziel_slug),
            ops.join(",\n      ")
        );
        art_namen.push((a.bezeichnung.clone(), n));
    }
    let an = |b: &str| {
        art_namen
            .iter()
            .find(|(x, _)| x == b)
            .map(|(_, n)| n.clone())
            .unwrap_or_default()
    };
    let (a10, a19, a26) = (an("Art. 10"), an("Art. 19"), an("Art. 26"));
    let rd = "set_option maxRecDepth 200000 in";
    let _ = writeln!(
        s,
        "{rd}\n/-- Geltende Fassung: der Verweis auf § 50c GwG geht ins Leere. -/"
    );
    let _ = writeln!(
        s,
        "theorem ist_stand : pruefeAlle stand = {} := by decide\n",
        status_liste(sz("ist_stand")?)
    );
    let _ = writeln!(
        s,
        "{rd}\n/-- Art. 10 allein: der umgestellte Verweis zeigt auf das noch fehlende § 50a GwG. -/"
    );
    let _ = writeln!(
        s,
        "theorem naiv_nur_art10 : pruefeAlle (anwendeBatch stand [{a10}] tag) = {} := by decide\n",
        status_liste(sz("naiv_nur_art10")?)
    );
    let _ = writeln!(
        s,
        "{rd}\n/-- Stichtags-atomar (Art. 10 + Art. 19; Art. 26 nicht angewendet): alle Ziele vorhanden. -/"
    );
    let _ = writeln!(
        s,
        "theorem atomar : pruefeAlle (anwendeBatch stand [{a10}, {a19}, {a26}] tag) = {} := by decide\n",
        status_liste(sz("atomar_art10_art19_art26")?)
    );
    let _ = writeln!(s, "{rd}");
    let _ = writeln!(
        s,
        "theorem atomar_reihenfolgeunabhaengig :\n    pruefeAlle (anwendeBatch stand [{a26}, {a19}, {a10}] tag) =\n      pruefeAlle (anwendeBatch stand [{a10}, {a19}, {a26}] tag) := by decide\n"
    );
    let _ = writeln!(
        s,
        "theorem art26_unentscheidbar : unentscheidbareArtikel [{a10}, {a19}, {a26}] tag = [{}] := by decide\n",
        lean_str("Art. 26")
    );
    let _ = writeln!(
        s,
        "theorem art26_allein_wirkungslos : anwendeBatch stand [{a26}] tag = stand :=\n  anwendeBatch_ereignis_noop stand [{a26}] tag (by\n    intro a h\n    simp only [List.mem_singleton] at h\n    subst h\n    exact ⟨_, rfl⟩)\n"
    );
    let _ = writeln!(
        s,
        "{rd}\n/-- Teilimport: ohne Vollständigkeitsnachweis bleibt jeder Verweis offen. -/"
    );
    let _ = writeln!(
        s,
        "theorem teilimport : pruefeAlle {{ stand with dokumente := [gwgTeil] }} = {} := by decide\n",
        status_liste(sz("teilimport")?)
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
