//! Dreistufige Prüfmaschine für das Münchner Stadtrecht:
//! München (Satzungen und Verordnungen, ARS 091620000000) → Freistaat Bayern → Bund.
//!
//! Die Prüfung ist vierwertig (`PruefStatus`) und nie binär. Jeder Befund trägt SHA-256 der
//! Quelle, Byte-Span, Fassungsstand und einen ausdrücklichen Gegenbeleg; die stärksten
//! Befunde werden als Lean-4-Zertifikate unter `lean/LeanRecht/Muenchen/Certs/` bewiesen.

pub mod audit;
pub mod bayern;
pub mod erlasse;
pub mod gliederung;
pub mod kollisionen;
pub mod lean;
pub mod oparl;
pub mod register;
pub mod scan;
pub mod site;
pub mod stadtrecht;
pub mod text;
pub mod zweitwohnungsteuer;

use anyhow::{Context, Result};
use leanrecht_core::model::{EinheitStatus, NormIndex, PruefStatus};
use leanrecht_core::sanctions::Korpus;
use scan::{Befund, BlastRadius, DmEintrag, Kategorie, Konfidenz, Kontext, Nennung, Stufe};
use serde::Serialize;
use stadtrecht::Satzung;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::time::Instant;

pub struct ScanOptionen {
    pub muenchen_dir: PathBuf,
    pub bayern_dir: PathBuf,
    pub bund_dir: PathBuf,
    pub lean_dir: Option<PathBuf>,
    /// Höchstzahl der Zertifikate insgesamt; Register-Fundstellen werden immer zertifiziert.
    pub max_zertifikate: usize,
    /// Register der live geprüften Befunde (`fixtures/muenchen_audit_verifiziert.json`).
    pub audit_register: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MuenchenKorpus {
    pub dateien: usize,
    pub geparst: usize,
    pub fehler: Vec<String>,
    pub vollstaendig: usize,
    pub unvollstaendig: Vec<(String, String)>,
    pub einheiten: usize,
    pub einheiten_aktiv: usize,
    pub einheiten_weggefallen: usize,
    pub einheiten_unbekannt: usize,
    pub absaetze: usize,
    pub mit_eingangsformel: usize,
    pub mit_bussgeldvorschrift: usize,
    pub bussgeldvorschriften: usize,
    pub mueabl_eintraege: usize,
    pub verordnungen: usize,
    pub bytes: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct BayernKorpus {
    pub gesetze: usize,
    pub vollstaendig: usize,
    pub einheiten: usize,
    pub weggefallen: usize,
    pub liste: Vec<BayernZeile>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BayernZeile {
    pub slug: String,
    pub kuerzel: Option<String>,
    pub titel: String,
    pub einheiten: usize,
    pub weggefallen: usize,
    pub vollstaendig: bool,
    pub fassung_stand: String,
    pub quelle_url: Option<String>,
    pub source_sha256: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BundKorpus {
    pub dokumente: usize,
    pub vollstaendig: usize,
    pub toc_eintraege: usize,
    pub registry_namen: usize,
    pub registry_kuerzel: usize,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Zaehlung {
    pub gesamt: usize,
    pub normtext: usize,
    pub eingangsformel_oder_vorspann: usize,
    pub statisch: usize,
    pub dynamisch_oder_unbekannt: usize,
    pub bussgeld: usize,
    pub satzungen: usize,
    pub ziel_gesetze: usize,
    pub nach_status: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Verweisstatistik {
    pub gesamt: usize,
    pub muenchen_intern: Zaehlung,
    pub bayern: Zaehlung,
    pub bund: Zaehlung,
    pub eu: Zaehlung,
    pub unaufgeloest: Zaehlung,
}

#[derive(Debug, Clone, Serialize)]
pub struct Befundstatistik {
    pub gesamt: usize,
    pub nach_kategorie: BTreeMap<String, usize>,
    pub nach_konfidenz: BTreeMap<String, usize>,
    pub nach_status: BTreeMap<String, usize>,
    pub hoch_plausibel: usize,
    pub verworfen_durch_gegenprobe: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Zeiten {
    pub muenchen_ms: u128,
    pub bayern_ms: u128,
    pub bund_ms: u128,
    pub scan_ms: u128,
    pub gesamt_ms: u128,
}

#[derive(Debug, Clone, Serialize)]
pub struct Bericht {
    pub schema: &'static str,
    pub stichtag: u32,
    pub ars: &'static str,
    pub pruefstatus_werte: [&'static str; 4],
    pub muenchen: MuenchenKorpus,
    pub bayern: BayernKorpus,
    pub bund: BundKorpus,
    pub verweise: Verweisstatistik,
    pub befunde_statistik: Befundstatistik,
    pub top_befunde: Vec<Befund>,
    pub befunde: Vec<Befund>,
    pub aufgehobene_gesetze_nennungen: Vec<Nennung>,
    pub nennungen_nach_art: BTreeMap<String, usize>,
    pub dm_betraege: Vec<DmEintrag>,
    pub blast_radius: BlastRadius,
    pub unaufgeloeste_bezeichnungen: Vec<(String, usize)>,
    pub zweitwohnungsteuer_wortlaut: Vec<zweitwohnungsteuer::Wortlautbeleg>,
    pub erlassregister: Vec<RegisterZeile>,
    /// Abgleich mit dem Register live geprüfter Befunde (falls geladen).
    pub audit: Option<audit::Abgleich>,
    /// Normenhierarchie- und Kollisionsprüfung (Stufe B + Pilot Stufe C).
    pub kollisionen: kollisionen::KollisionsBericht,
    pub lean_zertifikate: Vec<String>,
    pub zeiten: Zeiten,
}

#[derive(Debug, Clone, Serialize)]
pub struct RegisterZeile {
    pub id: &'static str,
    pub name: &'static str,
    pub aufgehoben_ab: u32,
    pub nachfolger: &'static str,
    pub beleg: &'static str,
    pub hinweis: &'static str,
}

pub fn status_name(s: PruefStatus) -> &'static str {
    match s {
        PruefStatus::ZielVorhanden => "zielVorhanden",
        PruefStatus::ZielAufgehoben => "zielAufgehoben",
        PruefStatus::ZielFehltInVollstaendigemDokument => "zielFehltInVollstaendigemDokument",
        PruefStatus::DatenlageOffen => "datenlageOffen",
    }
}

fn muenchen_korpus(dateien: usize, s: &[Satzung], fehler: Vec<String>) -> MuenchenKorpus {
    let einh = s.iter().flat_map(|x| &x.einheiten);
    let zaehle = |st: EinheitStatus| {
        s.iter()
            .flat_map(|x| &x.einheiten)
            .filter(|e| e.status == st)
            .count()
    };
    MuenchenKorpus {
        dateien,
        geparst: s.len(),
        fehler,
        vollstaendig: s.iter().filter(|x| x.vollstaendig).count(),
        unvollstaendig: s
            .iter()
            .filter(|x| !x.vollstaendig)
            .map(|x| {
                (
                    x.nr.clone(),
                    x.unvollstaendig_grund.clone().unwrap_or_default(),
                )
            })
            .collect(),
        einheiten: einh.clone().count(),
        einheiten_aktiv: zaehle(EinheitStatus::Aktiv),
        einheiten_weggefallen: zaehle(EinheitStatus::Weggefallen),
        einheiten_unbekannt: zaehle(EinheitStatus::Unbekannt),
        absaetze: einh.map(|e| e.absaetze).sum(),
        mit_eingangsformel: s.iter().filter(|x| x.eingangsformel.is_some()).count(),
        mit_bussgeldvorschrift: s
            .iter()
            .filter(|x| !x.bussgeldvorschriften.is_empty())
            .count(),
        bussgeldvorschriften: s.iter().map(|x| x.bussgeldvorschriften.len()).sum(),
        mueabl_eintraege: s.iter().map(|x| x.mueabl_historie.len()).sum(),
        verordnungen: s.iter().filter(|x| x.ist_verordnung()).count(),
        bytes: s.iter().map(|x| x.bytes).sum(),
    }
}

fn zaehlung(v: &[&scan::VerweisEintrag]) -> Zaehlung {
    let mut z = Zaehlung {
        gesamt: v.len(),
        ..Default::default()
    };
    let mut satzungen = BTreeSet::new();
    let mut ziele = BTreeSet::new();
    for e in v {
        if matches!(
            e.bereich,
            stadtrecht::Bereich::Eingangsformel | stadtrecht::Bereich::Vorspann
        ) {
            z.eingangsformel_oder_vorspann += 1;
        } else {
            z.normtext += 1;
        }
        if e.statisch {
            z.statisch += 1;
        } else {
            z.dynamisch_oder_unbekannt += 1;
        }
        if e.bussgeld {
            z.bussgeld += 1;
        }
        satzungen.insert(e.satzung.clone());
        if let Some(sl) = &e.ziel_slug {
            ziele.insert(sl.clone());
        }
        *z.nach_status
            .entry(status_name(e.status).to_string())
            .or_default() += 1;
    }
    z.satzungen = satzungen.len();
    z.ziel_gesetze = ziele.len();
    z
}

fn kat_name(k: Kategorie) -> String {
    format!("{k:?}")
}

/// Führt den vollständigen dreistufigen Scan aus und schreibt optional Lean-Zertifikate.
pub fn muenchen_scan(opt: &ScanOptionen) -> Result<Bericht> {
    let t0 = Instant::now();
    let dateien = stadtrecht::dateien(&opt.muenchen_dir)?.len();
    let (satzungen, fehler) = stadtrecht::laden(&opt.muenchen_dir)
        .with_context(|| format!("Münchner Korpus {}", opt.muenchen_dir.display()))?;
    let t_muc = t0.elapsed().as_millis();

    let t1 = Instant::now();
    let bayern = bayern::laden(&opt.bayern_dir)
        .with_context(|| format!("Bayerischer Korpus {}", opt.bayern_dir.display()))?;
    let t_by = t1.elapsed().as_millis();

    let t2 = Instant::now();
    let korpus = if opt.bund_dir.join("xml").is_dir() {
        Korpus::laden(&opt.bund_dir)?
    } else {
        Korpus::neu(Vec::new(), None)
    };
    let t_bund = t2.elapsed().as_millis();

    let t3 = Instant::now();
    let mut reg = register::muenchen_register(&korpus.registry, &bayern);
    register::muenchen_namen(&mut reg, &satzungen);
    let bund_get = |slug: &str| korpus.get(slug);
    let kx = Kontext {
        reg: &reg,
        bayern: bayern
            .iter()
            .map(|g| (g.index.gii_slug.clone(), g))
            .collect::<HashMap<_, _>>(),
        muenchen: satzungen
            .iter()
            .map(|s| (s.index.gii_slug.clone(), &s.index))
            .collect(),
        bund: &bund_get,
    };
    let mut erg = scan::scannen(&satzungen, &kx);
    let t_scan = t3.elapsed().as_millis();

    let register = opt
        .audit_register
        .as_deref()
        .map(audit::Register::laden)
        .transpose()?;
    if let Some(r) = &register {
        for b in &mut erg.befunde {
            b.audit = r.vermerk(&b.id);
        }
    }

    // Lean-Zertifikate: zuerst jede Fundstelle des Live-Registers (gleich welches Urteil), dann
    // die stärksten gegengeprüften Befunde (höchstens zwei je Satzung) bis `max_zertifikate`.
    let mut module = Vec::new();
    if let Some(lean_dir) = &opt.lean_dir {
        let nach_slug: HashMap<&str, &Satzung> =
            satzungen.iter().map(|s| (s.slug.as_str(), s)).collect();
        let mut behalten = BTreeSet::new();
        let mut je_satzung: HashMap<String, usize> = HashMap::new();
        let mut reihenfolge: Vec<usize> = (0..erg.befunde.len())
            .filter(|&i| erg.befunde[i].audit.is_some())
            .collect();
        reihenfolge.extend((0..erg.befunde.len()).filter(|&i| {
            let b = &erg.befunde[i];
            b.audit.is_none()
                && b.konfidenz == Konfidenz::Hoch
                && b.gegenprobe.as_ref().is_some_and(|g| g.plausibel)
        }));
        for i in reihenfolge {
            let b = &mut erg.befunde[i];
            let aus_register = b.audit.is_some();
            if !b.status.ist_bruch() {
                continue;
            }
            let zaehler = je_satzung.entry(b.satzung_slug.clone()).or_default();
            if !aus_register && (behalten.len() >= opt.max_zertifikate || *zaehler >= 2) {
                continue;
            }
            let Some(quelle) = nach_slug.get(b.satzung_slug.as_str()) else {
                continue;
            };
            let z = if b.erlass.is_some() {
                lean::erlass_zertifikat(lean_dir, b, &quelle.index)
            } else {
                let ziel: Option<&NormIndex> = b.ziel.as_ref().and_then(|zi| match zi.stufe {
                    Stufe::Muenchen => kx.muenchen.get(&zi.slug).copied(),
                    Stufe::Bayern => kx.bayern.get(&zi.slug).map(|g| &g.index),
                    Stufe::Bund => korpus.get(&zi.slug),
                    _ => None,
                });
                ziel.and_then(|ziel| lean::verweis_zertifikat(lean_dir, b, ziel))
            };
            if let Some(z) = z {
                z.schreiben()?;
                b.lean_modul = Some(z.modul.clone());
                behalten.insert(z.datei.clone());
                *zaehler += 1;
            }
        }
        lean::alte_entfernen(lean_dir, &behalten)?;
        module = lean::all_certs_schreiben(lean_dir)?;
    }

    let daten_dir = opt
        .muenchen_dir
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("data"));
    let wortlaut = zweitwohnungsteuer::belege(&daten_dir);

    let alle: Vec<&scan::VerweisEintrag> = erg.verweise.iter().collect();
    let filt = |st: Stufe| -> Vec<&scan::VerweisEintrag> {
        alle.iter().copied().filter(|v| v.stufe == st).collect()
    };
    let verweise = Verweisstatistik {
        gesamt: alle.len(),
        muenchen_intern: zaehlung(&filt(Stufe::Muenchen)),
        bayern: zaehlung(&filt(Stufe::Bayern)),
        bund: zaehlung(&filt(Stufe::Bund)),
        eu: zaehlung(&filt(Stufe::Eu)),
        unaufgeloest: zaehlung(&filt(Stufe::Unaufgeloest)),
    };

    let mut nach_kategorie = BTreeMap::new();
    let mut nach_konfidenz = BTreeMap::new();
    let mut nach_status = BTreeMap::new();
    for b in &erg.befunde {
        *nach_kategorie.entry(kat_name(b.kategorie)).or_default() += 1;
        *nach_konfidenz
            .entry(format!("{:?}", b.konfidenz))
            .or_default() += 1;
        *nach_status
            .entry(status_name(b.status).to_string())
            .or_default() += 1;
    }
    let ist_top = |b: &Befund| {
        b.konfidenz == Konfidenz::Hoch && b.gegenprobe.as_ref().is_some_and(|g| g.plausibel)
    };
    let befunde_statistik = Befundstatistik {
        gesamt: erg.befunde.len(),
        nach_kategorie,
        nach_konfidenz,
        nach_status,
        hoch_plausibel: erg.befunde.iter().filter(|b| ist_top(b)).count(),
        verworfen_durch_gegenprobe: erg
            .befunde
            .iter()
            .filter(|b| b.gegenprobe.as_ref().is_some_and(|g| !g.plausibel))
            .count(),
    };
    let top_befunde: Vec<Befund> = erg
        .befunde
        .iter()
        .filter(|b| ist_top(b))
        .take(25)
        .cloned()
        .collect();
    let mut nennungen_nach_art = BTreeMap::new();
    for n in &erg.nennungen {
        *nennungen_nach_art
            .entry(format!("{:?}", n.art))
            .or_default() += 1;
    }

    let bund_info = BundKorpus {
        dokumente: korpus.dokumente.len(),
        vollstaendig: korpus.dokumente.iter().filter(|d| d.vollstaendig).count(),
        toc_eintraege: korpus.toc_eintraege,
        registry_namen: korpus.registry.namen.len(),
        registry_kuerzel: korpus.registry.kuerzel.len(),
    };
    let bayern_info = BayernKorpus {
        gesetze: bayern.len(),
        vollstaendig: bayern.iter().filter(|g| g.vollstaendig).count(),
        einheiten: bayern.iter().map(|g| g.einheiten).sum(),
        weggefallen: bayern.iter().map(|g| g.weggefallen).sum(),
        liste: bayern
            .iter()
            .map(|g| BayernZeile {
                slug: g.index.gii_slug.clone(),
                kuerzel: g.kuerzel.clone(),
                titel: g.titel.clone(),
                einheiten: g.einheiten,
                weggefallen: g.weggefallen,
                vollstaendig: g.vollstaendig,
                fassung_stand: g.fassung_stand.clone(),
                quelle_url: g.quelle_url.clone(),
                source_sha256: g.source_sha256.clone(),
            })
            .collect(),
    };
    let erlassregister = erlasse::TOTE_ERLASSE
        .iter()
        .map(|e| RegisterZeile {
            id: e.id,
            name: e.name,
            aufgehoben_ab: e.aufgehoben_ab,
            nachfolger: e.nachfolger,
            beleg: e.beleg,
            hinweis: "kuratiert; vor Veröffentlichung extern gegen die amtliche Quelle prüfen",
        })
        .collect();

    let audit_abgleich = register.as_ref().map(|r| r.abgleichen(&erg.befunde));
    let kollisionen = kollisionen::pruefen(&satzungen, kollisionen::Datum::neu(2026, 12, 14));
    Ok(Bericht {
        schema: "leanrecht.muenchen.v1",
        stichtag: erlasse::STICHTAG,
        ars: stadtrecht::ARS_MUENCHEN,
        pruefstatus_werte: [
            "zielVorhanden",
            "zielAufgehoben",
            "zielFehltInVollstaendigemDokument",
            "datenlageOffen",
        ],
        muenchen: muenchen_korpus(dateien, &satzungen, fehler),
        bayern: bayern_info,
        bund: bund_info,
        verweise,
        befunde_statistik,
        top_befunde,
        befunde: std::mem::take(&mut erg.befunde),
        aufgehobene_gesetze_nennungen: std::mem::take(&mut erg.nennungen),
        nennungen_nach_art,
        dm_betraege: std::mem::take(&mut erg.dm),
        blast_radius: std::mem::take(&mut erg.blast),
        unaufgeloeste_bezeichnungen: erg.unaufgeloest.into_iter().take(60).collect(),
        zweitwohnungsteuer_wortlaut: wortlaut,
        erlassregister,
        audit: audit_abgleich,
        kollisionen,
        lean_zertifikate: module,
        zeiten: Zeiten {
            muenchen_ms: t_muc,
            bayern_ms: t_by,
            bund_ms: t_bund,
            scan_ms: t_scan,
            gesamt_ms: t0.elapsed().as_millis(),
        },
    })
}

/// Lädt nur das Münchner Register (für den OParl-Abgleich).
pub fn register_laden(muenchen_dir: &Path) -> Result<Vec<Satzung>> {
    Ok(stadtrecht::laden(muenchen_dir)?.0)
}
