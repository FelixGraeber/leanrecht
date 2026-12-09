use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use leanrecht_core::model::{EinheitStatus, PruefStatus};
use leanrecht_core::sanctions::{Korpus, ist_referenzfall, scan};
use leanrecht_core::{anchor, fetch, gii, lean_gen};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Parser)]
#[command(
    name = "leanrecht",
    version,
    about = "Stichtagsbezogene Verifikation von Bundesrecht (GII) mit Lean-4-Zertifikaten"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Lädt TOC und XML-ZIPs von gesetze-im-internet.de (HTTP/1.1, höflich, SHA-256-Manifest).
    Fetch {
        #[arg(long, default_value = "data/gii")]
        data_dir: PathBuf,
        #[arg(long, default_value = fetch::TOC_URL)]
        toc_url: String,
        /// Nur diese Slugs (kommagetrennt).
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
        #[arg(long)]
        limit: Option<usize>,
        #[arg(long, default_value_t = 4)]
        concurrency: usize,
        /// Pause je Worker nach jedem Download.
        #[arg(long, default_value_t = 250)]
        delay_ms: u64,
        #[arg(long, default_value_t = 4)]
        retries: u32,
        /// Vorhandene Dateien erneut laden.
        #[arg(long)]
        force: bool,
    },
    /// Phase 1A: AO § 31b Abs. 3a → GwG § 50c, BR-Drs. 692/26 atomar, Teilimport-Schutz.
    AnchorCheck {
        #[arg(long, default_value = "data/gii")]
        data_dir: PathBuf,
        #[arg(long, default_value = "lean")]
        lean_dir: PathBuf,
        #[arg(long, default_value = "fixtures/br_drs_692_26.json")]
        fixture: PathBuf,
        #[arg(long, default_value = "results/anchor_report.json")]
        out: PathBuf,
    },
    /// Phase 1B: Sanktionsketten, Goldlabels, Rückwärtsindex und Lean-Zertifikate.
    ScanSanctions {
        #[arg(long, default_value = "data/gii")]
        data_dir: PathBuf,
        #[arg(long, default_value = "lean")]
        lean_dir: PathBuf,
        #[arg(long, default_value = "results/sanctions_report.json")]
        out: PathBuf,
        /// Höchstzahl Zertifikate (auditierte Befunde und Referenzfälle zuerst, dann Konfidenz).
        #[arg(long, default_value_t = 40)]
        max_certs: usize,
        /// Registry einzeln geprüfter Befunde; diese erhalten zuerst ein Zertifikat.
        #[arg(long, default_value = "fixtures/audit_verifiziert.json")]
        audit: PathBuf,
        /// Nur diese Slugs scannen (kommagetrennt; Standard: gesamter Korpus).
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
    },
    /// Phase 2: GII-Goldlabels „nicht ausführbar“ gegen den Live-Index; 692/26-Prosa durch hdr.rs.
    HdrBench {
        #[arg(long, default_value = "data/gii")]
        data_dir: PathBuf,
        #[arg(long, default_value = "fixtures/br_drs_692_26_hdr.txt")]
        prosa: PathBuf,
        #[arg(long, default_value = "fixtures/br_drs_692_26.json")]
        fixture: PathBuf,
        #[arg(long, default_value = "results/hdr_bench.json")]
        out: PathBuf,
    },
    /// Phase 2: Entwurf (HdR-Prosa oder JSON) gegen alle Gesetze prüfen, stichtagsweise.
    /// Exit-Code 1, wenn der Entwurf neue Fehler einführt.
    CiLint {
        #[arg(long, default_value = "data/gii")]
        data_dir: PathBuf,
        #[arg(long)]
        bill: PathBuf,
        #[arg(long, default_value = "lean")]
        lean_dir: PathBuf,
        #[arg(long, default_value = "results/ci_report.json")]
        out: PathBuf,
        /// Kein Lean-Zertifikat schreiben.
        #[arg(long)]
        ohne_zertifikat: bool,
        /// Rückwärtsprüfung ohne Namensvorfilter (Kontrolllauf, langsamer).
        #[arg(long)]
        ohne_vorfilter: bool,
    },
    /// Statische Website für leanrecht.de aus den Live-Ergebnissen (index.html, data.json, CNAME).
    BuildSite {
        #[arg(long, default_value = "results")]
        results_dir: PathBuf,
        #[arg(long, default_value = "lean")]
        lean_dir: PathBuf,
        #[arg(long, default_value = "fixtures")]
        fixtures_dir: PathBuf,
        #[arg(long, default_value = "site")]
        out: PathBuf,
        #[arg(long, default_value = "leanrecht.de")]
        domain: String,
    },
    /// Korpusstatistik und Parse-Zeiten.
    Stats {
        #[arg(long, default_value = "data/gii")]
        data_dir: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

fn json_schreiben<T: Serialize>(pfad: &Path, wert: &T) -> Result<()> {
    if let Some(p) = pfad.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(p)?;
    }
    std::fs::write(pfad, serde_json::to_string_pretty(wert)?)
        .with_context(|| format!("{}", pfad.display()))
}

fn kurz(s: PruefStatus) -> &'static str {
    match s {
        PruefStatus::ZielVorhanden => "vorhanden",
        PruefStatus::ZielAufgehoben => "AUFGEHOBEN",
        PruefStatus::ZielFehltInVollstaendigemDokument => "FEHLT",
        PruefStatus::DatenlageOffen => "offen",
    }
}

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::Fetch {
            data_dir,
            toc_url,
            only,
            limit,
            concurrency,
            delay_ms,
            retries,
            force,
        } => {
            let b = fetch::fetch(&fetch::FetchOptionen {
                data_dir,
                toc_url,
                only,
                limit,
                concurrency,
                delay: Duration::from_millis(delay_ms),
                retries,
                force,
            })?;
            println!(
                "TOC {} | ausgewählt {} | geladen {} | übersprungen {} | Fehler {} | {:.1} MB | {} ms",
                b.toc_eintraege,
                b.ausgewaehlt,
                b.geladen,
                b.uebersprungen,
                b.fehler.len(),
                b.bytes as f64 / 1e6,
                b.dauer_ms
            );
            for (s, e) in b.fehler.iter().take(20) {
                eprintln!("  Fehler {s}: {e}");
            }
            if !b.fehler.is_empty() {
                std::process::exit(2);
            }
        }
        Cmd::AnchorCheck {
            data_dir,
            lean_dir,
            fixture,
            out,
        } => {
            let lauf = anchor::pruefen(&data_dir, &fixture, &lean_dir)?;
            let mut behalten = BTreeSet::new();
            if let Some(z) = &lauf.zertifikat {
                z.schreiben()?;
                behalten.insert(z.datei.clone());
            }
            lean_gen::alte_entfernen(&lean_dir, lean_gen::MARKER_ANCHOR, &behalten)?;
            let module = lean_gen::all_certs_schreiben(&lean_dir)?;
            json_schreiben(&out, &lauf.bericht)?;
            let b = &lauf.bericht;
            println!("{} – {}", b.drucksache, b.zitierende_stelle);
            println!(
                "  AO  {} sha256={} ({})",
                b.ao.datei, b.ao.sha256, b.ao.fassung_stand
            );
            println!(
                "  GwG {} sha256={} vollständig={}",
                b.gwg.datei, b.gwg.sha256, b.gwg.vollstaendig
            );
            for s in &b.szenarien {
                println!("  [{}] {}", s.name, s.beschreibung);
                if let Some(batch) = &s.batch {
                    println!(
                        "      angewendet={:?} unentscheidbar={:?} nicht_wirksam={:?}",
                        batch.angewendet, batch.unentscheidbar, batch.nicht_wirksam
                    );
                }
                for e in &s.ergebnisse {
                    println!(
                        "      {:<28} → {:<10} {}",
                        e.ziel,
                        kurz(e.status),
                        e.fundtext
                    );
                }
                for e in &s.ohne_vollstaendigkeitsschutz {
                    println!("      (ohne Schutz) {:<14} → {}", e.ziel, kurz(e.status));
                }
            }
            println!(
                "  Zertifikat: {} | AllCerts: {} Module | Bericht: {} | {} ms",
                b.zertifikat.as_deref().unwrap_or("-"),
                module.len(),
                out.display(),
                b.dauer_ms
            );
        }
        Cmd::ScanSanctions {
            data_dir,
            lean_dir,
            out,
            max_certs,
            audit,
            only,
        } => {
            let t0 = Instant::now();
            let auditiert = if audit.exists() {
                leanrecht_core::audit::AuditRegistry::laden(&audit)?.gemeldete_ids()
            } else {
                BTreeSet::new()
            };
            let mut dauer = BTreeMap::new();
            let t = Instant::now();
            let k = if only.is_empty() {
                Korpus::laden(&data_dir)?
            } else {
                let s: Vec<&str> = only.iter().map(String::as_str).collect();
                leanrecht_core::sanctions::korpus_aus_slugs(&data_dir, &s)?
            };
            dauer.insert("laden_parsen".to_string(), t.elapsed().as_millis());
            let mut bericht = scan(&k, &mut dauer);

            let t = Instant::now();
            let rang = |b: &leanrecht_core::sanctions::Befund| {
                (
                    !auditiert.contains(&b.id) && ist_referenzfall(b).is_none(),
                    match b.konfidenz {
                        "hoch" => 0,
                        "mittel" => 1,
                        _ => 2,
                    },
                    b.kategorie,
                    b.id.clone(),
                )
            };
            let mut kandidaten: Vec<usize> = (0..bericht.befunde.len())
                .filter(|&i| {
                    let b = &bericht.befunde[i];
                    b.status.ist_bruch()
                        && b.verweis
                            .ziel_slug
                            .as_deref()
                            .and_then(|s| k.get(s))
                            .is_some_and(|z| z.vollstaendig)
                })
                .collect();
            kandidaten.sort_by_key(|&i| rang(&bericht.befunde[i]));
            let mut behalten = BTreeSet::new();
            let mut module = Vec::new();
            for &i in kandidaten.iter().take(max_certs) {
                let b = &bericht.befunde[i];
                let quelle = k.get(&b.verweis.quelle.gii_slug).context("Quelle fehlt")?;
                let ziel = k
                    .get(b.verweis.ziel_slug.as_deref().unwrap_or_default())
                    .context("Ziel fehlt")?;
                let gesetz = b.kette.as_ref().and_then(|c| k.get(&c.gesetz_slug));
                let z = lean_gen::befund_zertifikat(&lean_dir, b, quelle, ziel, gesetz);
                z.schreiben()?;
                behalten.insert(z.datei.clone());
                module.push(z.modul.clone());
                bericht.befunde[i].zertifikat = Some(z.modul);
            }
            let entfernt = lean_gen::alte_entfernen(&lean_dir, lean_gen::MARKER_SCAN, &behalten)?;
            let alle = lean_gen::all_certs_schreiben(&lean_dir)?;
            dauer.insert("zertifikate".to_string(), t.elapsed().as_millis());
            dauer.insert("gesamt".to_string(), t0.elapsed().as_millis());
            bericht.zertifikate = module;
            bericht.dauer_ms = dauer;
            json_schreiben(&out, &bericht)?;

            let kp = &bericht.korpus;
            println!(
                "Korpus: {} Dokumente ({} vollständig), {} Einheiten, {:.1} MB, TOC {}",
                kp.dokumente,
                kp.vollstaendig,
                kp.einheiten,
                kp.bytes as f64 / 1e6,
                kp.toc_eintraege
            );
            let st = &bericht.statistik;
            println!(
                "Kataloge: {} Bußgeld-/{} Strafabsätze, {} Glieder, {} Ketten {:?}",
                st.katalog_absaetze_bussgeld,
                st.katalog_absaetze_straf,
                st.katalog_glieder,
                st.ketten,
                st.ketten_status
            );
            println!(
                "Befunde nach Kategorie: {:?}",
                bericht.befunde_nach_kategorie
            );
            println!(
                "Goldlabels: {} in {} Dokumenten {:?}",
                bericht.goldlabels.anzahl,
                bericht.goldlabels.dokumente,
                bericht.goldlabels.nach_grund
            );
            println!("Referenzfälle:");
            for r in &bericht.referenzfaelle {
                println!(
                    "  [{}] {} – {}",
                    if r.gefunden { "x" } else { " " },
                    r.fall,
                    r.befund_ids.join(" | ")
                );
            }
            for b in bericht
                .befunde
                .iter()
                .filter(|b| ist_referenzfall(b).is_some())
            {
                println!(
                    "    {} | {} | gb={:?}",
                    b.titel,
                    b.ziel_detail,
                    gegenbeleg_kurz(&b.gegenbeleg)
                );
            }
            println!(
                "Zertifikate: {} geschrieben, {} veraltete entfernt, AllCerts {} Module",
                bericht.zertifikate.len(),
                entfernt,
                alle.len()
            );
            println!("Dauer: {:?}", bericht.dauer_ms);
            println!("Bericht: {}", out.display());
        }
        Cmd::CiLint {
            data_dir,
            bill,
            lean_dir,
            out,
            ohne_zertifikat,
            ohne_vorfilter,
        } => {
            use leanrecht_core::cilint;
            let t0 = Instant::now();
            let k = Korpus::laden(&data_dir)?;
            let laden = t0.elapsed().as_millis();
            let t = Instant::now();
            let (g, info) = cilint::entwurf_laden(&bill, &k.registry)?;
            let kompilieren = t.elapsed().as_millis();
            let mut lauf = cilint::lint(&k, g, info, !ohne_vorfilter);
            if !ohne_zertifikat {
                let t = Instant::now();
                let z = cilint::zertifikat(&lauf, &lean_dir)?;
                lauf.bericht
                    .dauer_ms
                    .insert("zertifikat", t.elapsed().as_millis());
                lauf.bericht.zertifikat = Some(z);
            }
            let b = &mut lauf.bericht;
            b.dauer_ms.insert("laden_parsen", laden);
            b.dauer_ms.insert("entwurf", kompilieren);
            b.dauer_ms.insert("gesamt", t0.elapsed().as_millis());
            json_schreiben(&out, b)?;
            let e = &b.entwurf;
            println!(
                "Entwurf {} ({}, sha256={}): {} Artikel, {} Befehle, {} nicht unterstützt",
                e.drucksache,
                e.format,
                &e.sha256[..16],
                e.artikel,
                e.befehle,
                e.nicht_unterstuetzt
            );
            let r = &b.rueckwaertsindex;
            println!(
                "Rückwärtsindex: {} Zielgesetze, {} Nadeln, {}/{} Einheiten gescannt, {} Verweise",
                r.zielgesetze.len(),
                r.nadeln,
                r.einheiten_gescannt,
                r.einheiten,
                r.verweise
            );
            for s in &b.stichtage {
                println!(
                    "  Stichtag {}: {} Artikel, {} Befehle, {} Einheiten | vorwärts {}→{} | rückwärts {} Verweise aus {} Gesetzen | behoben {} neu {}",
                    s.stichtag,
                    s.artikel.len(),
                    s.befehle,
                    s.geaenderte_einheiten.len(),
                    s.vorwaerts_verweise_vorher,
                    s.vorwaerts_verweise_nachher,
                    s.rueckwaerts_verweise,
                    s.rueckwaerts_gesetze,
                    s.behoben,
                    s.neu
                );
            }
            let z = &b.zusammenfassung;
            println!(
                "behobene_bestandsfehler {} | neu_eingefuehrte_fehler {} | unentscheidbar {} → {}",
                z.behobene_bestandsfehler, z.neu_eingefuehrte_fehler, z.unentscheidbar, z.ergebnis
            );
            for f in b
                .behobene_bestandsfehler
                .iter()
                .chain(&b.neu_eingefuehrte_fehler)
                .take(12)
            {
                println!(
                    "    [{:?}] {} → {} ({:?} → {:?}) {:?}",
                    f.richtung, f.quelle, f.ziel, f.status_vorher, f.status_nachher, f.ursache
                );
            }
            for u in &b.unentscheidbar {
                println!(
                    "    unentscheidbar {} ({}): {:?}",
                    u.bezeichnung, u.art, u.artikel_im_entwurf
                );
            }
            if let Some(z) = &b.zertifikat {
                println!("Zertifikat: {z}");
            }
            println!("Dauer: {:?} | Bericht: {}", b.dauer_ms, out.display());
            if b.zusammenfassung.neu_eingefuehrte_fehler > 0 {
                std::process::exit(1);
            }
        }
        Cmd::HdrBench {
            data_dir,
            prosa,
            fixture,
            out,
        } => {
            let t0 = Instant::now();
            let k = Korpus::laden(&data_dir)?;
            let laden = t0.elapsed().as_millis();
            let mut b = leanrecht_core::hdr_bench::bench(&k, &prosa, &fixture)?;
            b.dauer_ms.insert("laden_parsen", laden);
            b.dauer_ms.insert("gesamt", t0.elapsed().as_millis());
            json_schreiben(&out, &b)?;
            let s = &b.strukturpruefung;
            println!(
                "Goldlabels: {} | Kategorien {:?}",
                b.goldlabels, b.kategorien
            );
            println!(
                "Abdeckung: Grund gelesen {}/{} ({:.1} %), mit Ziel {}",
                b.abdeckung.grund_gelesen,
                b.goldlabels,
                b.abdeckung.anteil * 100.0,
                b.abdeckung.mit_ziel
            );
            println!(
                "Strukturprüfung: positiv {} / negativ {} | TP {} FN {} FP {} TN {} | precision {:.4} recall {:.4} (über alle strukturellen {:.4}) | nicht prüfbar {:?}",
                s.positive,
                s.negative,
                s.tp,
                s.fn_,
                s.fp,
                s.tn,
                s.precision,
                s.recall,
                s.recall_ueber_alle_strukturellen,
                s.nicht_pruefbar_strukturell
            );
            for f in s.falsch_negativ.iter().chain(&s.falsch_positiv) {
                println!("    {f}");
            }
            let z = &b.zeitlogik;
            println!(
                "Zeitlogik „bereits in Kraft“: {} geprüft, {} konsistent, {} widersprüchlich, {} nicht lesbar",
                z.geprueft,
                z.konsistent,
                z.widerspruechlich.len(),
                z.nicht_lesbar.len()
            );
            for h in &b.hinweis_befehle {
                println!(
                    "Hinweisbefehle #{} {} {}: {} Befehle, ausgeführt {}, nicht ausführbar {}, nicht unterstützt {}",
                    h.nr,
                    h.gii_slug,
                    h.kontext,
                    h.befehle.len(),
                    h.ausgefuehrt,
                    h.nicht_ausfuehrbar,
                    h.nicht_unterstuetzt
                );
            }
            let p = &b.br_drs_692_26;
            println!(
                "BR-Drs. 692/26 Prosa sha256={} | {} Befehle, {} nicht unterstützt, {} Auslassungen | PatchBatch „{}“ identisch: {} | Inkrafttretensvorschrift identisch: {} | unentscheidbar {:?}",
                &p.prosa_sha256[..16],
                p.befehle,
                p.nicht_unterstuetzt,
                p.auslassungen,
                p.patch_batch.stichtag,
                p.patch_batch_identisch,
                p.inkrafttretensvorschrift_identisch,
                p.patch_batch.unentscheidbar
            );
            println!("Dauer: {:?} | Bericht: {}", b.dauer_ms, out.display());
            if !p.patch_batch_identisch || !p.inkrafttretensvorschrift_identisch {
                std::process::exit(3);
            }
        }
        Cmd::BuildSite {
            results_dir,
            lean_dir,
            fixtures_dir,
            out,
            domain,
        } => {
            let t = Instant::now();
            let quellen =
                leanrecht_core::site::Quellen::laden(&results_dir, &lean_dir, &fixtures_dir)?;
            let dateien = leanrecht_core::site::bauen(&quellen, &out, &domain)?;
            let zdir = out.join("zertifikate");
            let (zert, haupt): (Vec<_>, Vec<_>) =
                dateien.iter().partition(|(p, _)| p.starts_with(&zdir));
            for (pfad, bytes) in &haupt {
                println!("  {:<40} {:>9} Bytes", pfad.display(), bytes);
            }
            println!(
                "  {:<40} {:>9} Bytes ({} Lean-Dateien)",
                format!("{}/", zdir.display()),
                zert.iter().map(|(_, b)| b).sum::<usize>(),
                zert.len()
            );
            println!(
                "Site für {domain}: {} Dateien, {} Befunde, {} auditierte Fälle, {} Lean-Theoreme | {} ms",
                dateien.len(),
                quellen.sanktionen.befunde.len(),
                quellen.audit.eintraege.len(),
                quellen.lean.theoreme,
                t.elapsed().as_millis()
            );
        }
        Cmd::Stats { data_dir, out } => {
            let t = Instant::now();
            let files = gii::list_xml(&data_dir)?;
            let t_list = t.elapsed().as_millis();
            let t = Instant::now();
            let docs = gii::load_corpus(&data_dir)?;
            let t_parse = t.elapsed().as_millis();
            let s = statistik(&docs, files.len(), t_list, t_parse);
            println!("{}", serde_json::to_string_pretty(&s)?);
            if let Some(o) = out {
                json_schreiben(&o, &s)?;
            }
        }
    }
    Ok(())
}

fn gegenbeleg_kurz(g: &leanrecht_core::model::Gegenbeleg) -> String {
    let s = format!("{g:?}");
    s.chars().take(120).collect()
}

#[derive(Serialize)]
struct Stats {
    xml_dateien: usize,
    dokumente: usize,
    vollstaendig: usize,
    unvollstaendig: Vec<(String, String)>,
    verordnungen: usize,
    bytes: usize,
    einheiten: usize,
    einheiten_weggefallen: usize,
    einheiten_unbekannt: usize,
    einheiten_gliederung_bekannt: usize,
    absaetze: usize,
    nummern: usize,
    buchstaben: usize,
    bereiche: usize,
    goldlabels: usize,
    rueckverweisungsklauseln: usize,
    zeit_ms: BTreeMap<String, u128>,
    mb_pro_s: f64,
}

fn statistik(
    docs: &[leanrecht_core::model::NormIndex],
    files: usize,
    t_list: u128,
    t_parse: u128,
) -> Stats {
    let mut s = Stats {
        xml_dateien: files,
        dokumente: docs.len(),
        vollstaendig: docs.iter().filter(|d| d.vollstaendig).count(),
        unvollstaendig: docs
            .iter()
            .filter(|d| !d.vollstaendig)
            .map(|d| {
                (
                    d.gii_slug.clone(),
                    d.unvollstaendig_grund.clone().unwrap_or_default(),
                )
            })
            .collect(),
        verordnungen: docs.iter().filter(|d| d.ist_verordnung()).count(),
        bytes: docs.iter().map(|d| d.source_bytes).sum(),
        einheiten: 0,
        einheiten_weggefallen: 0,
        einheiten_unbekannt: 0,
        einheiten_gliederung_bekannt: 0,
        absaetze: 0,
        nummern: 0,
        buchstaben: 0,
        bereiche: docs.iter().map(|d| d.bereiche.len()).sum(),
        goldlabels: docs.iter().map(|d| d.goldlabels.len()).sum(),
        rueckverweisungsklauseln: 0,
        zeit_ms: BTreeMap::from([
            ("auflisten".into(), t_list),
            ("parsen_parallel".into(), t_parse),
        ]),
        mb_pro_s: 0.0,
    };
    for d in docs {
        for e in &d.einheiten {
            s.einheiten += 1;
            match e.status {
                EinheitStatus::Weggefallen => s.einheiten_weggefallen += 1,
                EinheitStatus::Unbekannt => s.einheiten_unbekannt += 1,
                EinheitStatus::Aktiv => {}
            }
            s.einheiten_gliederung_bekannt += usize::from(e.gliederung_bekannt);
            for a in &e.gliederung {
                s.absaetze += 1;
                s.rueckverweisungsklauseln += usize::from(a.rueckverweisungsklausel.is_some());
                for n in &a.nummern {
                    s.nummern += 1;
                    s.buchstaben += n.buchstaben.len();
                    s.rueckverweisungsklauseln += usize::from(n.rueckverweisungsklausel.is_some());
                }
            }
        }
    }
    s.mb_pro_s = s.bytes as f64 / 1e6 / (t_parse.max(1) as f64 / 1000.0);
    s
}
