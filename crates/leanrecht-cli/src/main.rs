use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use leanrecht_core::model::{EinheitStatus, PruefStatus};
use leanrecht_core::sanctions::{Korpus, ist_referenzfall, scan};
use leanrecht_core::{anchor, dip, fetch, gii, graph, lean_gen, mcp, meldungen};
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
    /// Statische Website für leanrecht.de aus den Live-Ergebnissen (index.html, data.json, CNAME, zertifikate/, meldungen/).
    BuildSite {
        #[arg(long, default_value = "results")]
        results_dir: PathBuf,
        #[arg(long, default_value = "lean")]
        lean_dir: PathBuf,
        #[arg(long, default_value = "fixtures")]
        fixtures_dir: PathBuf,
        /// Normfehler-Meldungen (Markdown), die die Seite unter meldungen/ verlinkt.
        #[arg(long, default_value = "meldungen")]
        meldungen_dir: PathBuf,
        #[arg(long, default_value = "site")]
        out: PathBuf,
        #[arg(long, default_value = "leanrecht.de")]
        domain: String,
    },
    /// Welle 1: Normfehler-Meldungen je verifiziertem Befund (Entwurf, kein Versand) und
    /// Fix-Tracker; jede HdR-Reparatur wird per ci-lint gegen alle Gesetze gegengeprüft.
    Meldungen {
        #[arg(long, default_value = "data/gii")]
        data_dir: PathBuf,
        #[arg(long, default_value = "results")]
        results_dir: PathBuf,
        #[arg(long, default_value = "fixtures")]
        fixtures_dir: PathBuf,
        #[arg(long, default_value = "meldungen")]
        out: PathBuf,
        #[arg(long, default_value = "results/meldungen_index.json")]
        index: PathBuf,
        /// Manuell gepflegter Status (z. B. „Gemeldet“); Standard: <out>/status.json.
        #[arg(long)]
        status: Option<PathBuf>,
        /// Reparaturen nicht per ci-lint gegenprüfen (schneller).
        #[arg(long)]
        ohne_gegenprobe: bool,
    },
    /// Welle 2: neueste Gesetzentwürfe live aus der DIP-API (drucksache-text), durch hdr.rs
    /// kompiliert und per ci-lint gegen alle Gesetze geprüft (vorwärts und rückwärts).
    /// API-Schlüssel aus `DIP_API_KEY`, sonst der öffentliche DIP-Schlüssel.
    DipWatch {
        #[arg(long, default_value = "data/gii")]
        data_dir: PathBuf,
        #[arg(long, default_value_t = 20)]
        limit: usize,
        #[arg(long, default_value_t = 21)]
        wahlperiode: u32,
        #[arg(long, default_value = "results/dip_ci_live.json")]
        out: PathBuf,
        /// Rohdokumente und HdR-Fixtures (nicht versioniert).
        #[arg(long, default_value = "data/dip")]
        cache_dir: PathBuf,
        /// Nur den Cache lesen, kein Netzwerk.
        #[arg(long)]
        offline: bool,
        #[arg(long, default_value_t = 10)]
        max_seiten: usize,
        /// Exit-Code 1, wenn ein Entwurf neue Fehler einführt.
        #[arg(long)]
        streng: bool,
    },
    /// Welle 4: Verweis- und EU-Graph über das ganze Korpus (alle aufgelösten Verweise,
    /// CELEX-Bezüge aus GII-Hinweisen und Inline-Zitaten, Entsprechungsklauseln).
    GraphExport {
        #[arg(long, default_value = "data/gii")]
        data_dir: PathBuf,
        /// Vollständiger Graph (~15 MB, nicht eingecheckt).
        #[arg(long, default_value = "results/blast_graph.json")]
        out: PathBuf,
        /// Kompakte Zusammenfassung für Website und CI (eingecheckt).
        #[arg(long, default_value = "results/blast_graph_summary.json")]
        summary: PathBuf,
    },
    /// Wirkungsbereich einer Einheit: wer sie zitiert (1. und 2. Grad) und welche EU-Akte an
    /// ihr hängen. Liest den exportierten Graphen; ohne Graph wird er aus dem Korpus gebaut.
    Impact {
        #[arg(long, default_value = "data/gii")]
        data_dir: PathBuf,
        #[arg(long)]
        slug: String,
        #[arg(long)]
        einheit: String,
        #[arg(long, default_value = "results/blast_graph.json")]
        graph: PathBuf,
        /// Graph immer frisch aus dem Korpus bauen.
        #[arg(long)]
        live: bool,
        /// JSON statt Text ausgeben.
        #[arg(long)]
        json: bool,
        #[arg(long, default_value_t = 25)]
        max_gesetze: usize,
    },
    /// MCP-Server (Model Context Protocol) über stdio: JSON-RPC 2.0, ein Objekt pro Zeile.
    /// Werkzeuge: search_law, get_norm, what_cites, eu_transposition, list_verified_bugs,
    /// lint_hdr_text, berechne_frist, transfer_2026_check. Korpus und Graph werden beim ersten
    /// Bedarf geladen; Fristen- und Transferrechner brauchen beides nicht.
    Mcp {
        #[arg(long, default_value = "data/gii")]
        data_dir: PathBuf,
        #[arg(long, default_value = "results")]
        results_dir: PathBuf,
        #[arg(long, default_value = "fixtures")]
        fixtures_dir: PathBuf,
    },
    /// Dreistufige Prüfung des Münchner Stadtrechts (München → Freistaat Bayern → Bund):
    /// interne Verweise und Bußgeldvorschriften, Verweise ins Landes- und Bundesrecht,
    /// aufgehobene Gesetze, DM-Altbeträge, Blast-Radius und Lean-4-Zertifikate.
    MuenchenScan {
        #[arg(long, default_value = "data/muenchen")]
        muenchen_dir: PathBuf,
        #[arg(long, default_value = "data/bayern")]
        bayern_dir: PathBuf,
        /// Bundesrecht (GII): Verzeichnis mit `xml/` und `gii-toc.xml`.
        #[arg(long, default_value = "data/gii")]
        bund_dir: PathBuf,
        /// Lean-Projekt; Zertifikate landen unter `LeanRecht/Muenchen/Certs/`.
        #[arg(long)]
        lean_dir: Option<PathBuf>,
        /// Höchstzahl der Zertifikate; jede Fundstelle des Live-Registers wird immer zertifiziert.
        #[arg(long, default_value_t = 32)]
        max_zertifikate: usize,
        /// Register der live geprüften Befunde; leer lassen mit `--audit-register ""`.
        #[arg(long, default_value = "fixtures/muenchen_audit_verifiziert.json")]
        audit_register: PathBuf,
        #[arg(long, default_value = "results/muenchen_report.json")]
        out: PathBuf,
    },
    /// Live-Abgleich: aktuelle Stadtratsvorlagen (OParl, muenchen-transparent.de) gegen das
    /// Register der Münchner Satzungen und Verordnungen.
    MuenchenOparl {
        #[arg(long, default_value = "data/muenchen")]
        muenchen_dir: PathBuf,
        #[arg(long, default_value = leanrecht_muenchen::oparl::BASIS)]
        basis: String,
        /// Nur Papiere, die in den letzten N Tagen angelegt wurden.
        #[arg(long, default_value_t = 120)]
        tage: i64,
        #[arg(long, default_value_t = 40)]
        max_seiten: usize,
        #[arg(long, default_value_t = 250)]
        pause_ms: u64,
        #[arg(long, default_value = "results/muenchen_oparl_live.json")]
        out: PathBuf,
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
            meldungen_dir,
            out,
            domain,
        } => {
            let t = Instant::now();
            let quellen = leanrecht_core::site::Quellen::laden(
                &results_dir,
                &lean_dir,
                &fixtures_dir,
                &meldungen_dir,
            )?;
            let dateien = leanrecht_core::site::bauen(&quellen, &out, &domain)?;
            let zdir = out.join("zertifikate");
            let mdir = out.join("meldungen");
            let (unter, haupt): (Vec<_>, Vec<_>) = dateien
                .iter()
                .partition(|(p, _)| p.starts_with(&zdir) || p.starts_with(&mdir));
            for (pfad, bytes) in &haupt {
                println!("  {:<40} {:>9} Bytes", pfad.display(), bytes);
            }
            for (dir, art) in [(&zdir, "Lean-Dateien"), (&mdir, "Meldungen")] {
                let teil: Vec<_> = unter.iter().filter(|(p, _)| p.starts_with(dir)).collect();
                println!(
                    "  {:<40} {:>9} Bytes ({} {art})",
                    format!("{}/", dir.display()),
                    teil.iter().map(|(_, b)| b).sum::<usize>(),
                    teil.len()
                );
            }
            println!(
                "Site für {domain}: {} Dateien, {} Befunde, {} auditierte Fälle, {} Lean-Theoreme | {} ms",
                dateien.len(),
                quellen.sanktionen.befunde.len(),
                quellen.audit.eintraege.len(),
                quellen.lean.theoreme,
                t.elapsed().as_millis()
            );
            // München: nur versionierte Eingaben (Bericht, OParl-Lauf, Live-Register, Lean).
            let t = Instant::now();
            let mdir = out.join("muenchen");
            let dateien = leanrecht_muenchen::site::bauen(
                &results_dir,
                &lean_dir,
                &fixtures_dir,
                &mdir,
                &domain,
            )?;
            let zdir = mdir.join("zertifikate");
            let (lean, haupt): (Vec<_>, Vec<_>) =
                dateien.iter().partition(|(p, _)| p.starts_with(&zdir));
            for (pfad, bytes) in &haupt {
                println!("  {:<40} {:>9} Bytes", pfad.display(), bytes);
            }
            println!(
                "  {:<40} {:>9} Bytes ({} Lean-Dateien)",
                format!("{}/", zdir.display()),
                lean.iter().map(|(_, b)| b).sum::<usize>(),
                lean.len()
            );
            println!(
                "Site für {domain}/muenchen: {} Dateien | {} ms",
                dateien.len(),
                t.elapsed().as_millis()
            );
        }
        Cmd::Meldungen {
            data_dir,
            results_dir,
            fixtures_dir,
            out,
            index,
            status,
            ohne_gegenprobe,
        } => {
            let t = Instant::now();
            let k = Korpus::laden(&data_dir)?;
            let status = status.unwrap_or_else(|| out.join("status.json"));
            let q = meldungen::Quellen::laden(&results_dir, &fixtures_dir, Some(&status))?;
            let stand = q.audit.stand.clone();
            let m = meldungen::erstellen(&k, &data_dir, &q, !ohne_gegenprobe)?;
            let idx = meldungen::schreiben(m, &out, &stand)?;
            json_schreiben(&index, &idx)?;
            for e in &idx.eintraege {
                println!(
                    "{:<24} {:<6} {:<9} Gegenprobe: {}",
                    e.id,
                    e.ministerium.kurz,
                    format!("{:?}", e.status),
                    e.gegenprobe
                        .as_ref()
                        .map(|g| format!(
                            "{} (behoben {}/{}, neu {}, nicht unterstützt {})",
                            g.ergebnis,
                            g.befund_verweise_behoben,
                            g.befund_verweise,
                            g.neu_eingefuehrte_fehler,
                            g.nicht_unterstuetzt
                        ))
                        .unwrap_or_else(|| "–".into())
                );
            }
            println!(
                "{} Meldungen ({} Befunde) → {}/, Index {}; Status {:?}; Gegenprobe {:?}; {} ms",
                idx.meldungen,
                idx.befunde,
                out.display(),
                index.display(),
                idx.nach_status,
                idx.gegenprobe,
                t.elapsed().as_millis()
            );
        }
        Cmd::DipWatch {
            data_dir,
            limit,
            wahlperiode,
            out,
            cache_dir,
            offline,
            max_seiten,
            streng,
        } => {
            let t = Instant::now();
            let k = Korpus::laden(&data_dir)?;
            let o = dip::AbrufOptionen {
                limit,
                wahlperiode,
                cache_dir,
                offline,
                max_seiten,
                api_key: std::env::var("DIP_API_KEY").ok(),
            };
            let b = dip::watch(&k, &o)?;
            json_schreiben(&out, &b)?;
            for e in &b.entwuerfe {
                println!(
                    "{:<8} {} {:<26} Art. {:>2} (Änd. {:>2}) Befehle {:>3} (n. u. {:>3}) behoben {:>2} neu {:>2} (Befehl {:>2}) unentsch. {:>2}  {}",
                    e.dokumentnummer,
                    e.datum,
                    serde_json::to_value(e.status)?.as_str().unwrap_or_default(),
                    e.erkannte_artikel,
                    e.aenderungsartikel,
                    e.erkannte_befehle,
                    e.nicht_unterstuetzte_befehle,
                    e.behobene_bestandsfehler,
                    e.neu_eingefuehrte_fehler.gesamt,
                    e.neu_eingefuehrte_fehler.befehl_nicht_ausfuehrbar,
                    e.unentscheidbar,
                    e.titel.chars().take(70).collect::<String>()
                );
            }
            let z = &b.zusammenfassung;
            println!(
                "{} Entwürfe ({} via {}, {} Seiten, Schlüssel {}): {:?}; Befehle {} (Abdeckung {:.1} %), behoben {}, neu {} (Verweis {}, Befehl {}), unentscheidbar {}; {} → {} ms",
                z.entwuerfe,
                b.abruf.dokumente_geladen,
                b.abruf.modus,
                b.abruf.seiten,
                b.abruf.schluessel,
                z.nach_status,
                z.erkannte_befehle,
                z.abdeckung * 100.0,
                z.behobene_bestandsfehler,
                z.neu_eingefuehrte_fehler,
                z.davon_verweisfehler,
                z.davon_befehl_nicht_ausfuehrbar,
                z.unentscheidbar,
                out.display(),
                t.elapsed().as_millis()
            );
            if streng && z.neu_eingefuehrte_fehler > 0 {
                std::process::exit(1);
            }
        }
        Cmd::GraphExport {
            data_dir,
            out,
            summary,
        } => {
            let t = Instant::now();
            let k = Korpus::laden(&data_dir)?;
            let t_laden = t.elapsed().as_millis();
            let mut g = graph::Graph::bauen(&k);
            g.dauer_ms.insert("laden_parsen".into(), t_laden);
            let t_schreiben = Instant::now();
            let bytes = g.schreiben(&out)?;
            let st = &g.statistik;
            println!(
                "Verweise {} (intern {}, gesetzesübergreifend {}) aus {} von {} aktiven Einheiten auf {} Normen; {} Gesetzespaare",
                st.verweise,
                st.verweise_intern,
                st.verweise_gesetzesuebergreifend,
                st.zitierende_normen,
                st.einheiten_aktiv,
                st.zitierte_normen,
                st.gesetzespaare
            );
            println!(
                "EU: {} Akte, {} Verknüpfungen (Fußnoten {}, Zitate {}) in {} Gesetzen; Umsetzungs-/Durchführungsgesetze {}; nach Beziehung {:?}; nach Typ {:?}; CELEX unklar {}; Entsprechungsklauseln {} Gesetze",
                st.eu_akte,
                st.eu_verknuepfungen,
                st.eu_aus_fussnoten,
                st.eu_aus_zitaten,
                st.eu_gesetze,
                st.eu_umsetzungsgesetze,
                st.eu_nach_beziehung,
                st.eu_nach_typ,
                st.celex_unklar.len(),
                st.entsprechungen_angewandt
            );
            for r in g.meistzitiert.iter().take(5) {
                println!(
                    "  meistzitiert: {} {} — {} Normen, {} andere Gesetze",
                    r.jurabk, r.einheit, r.normen, r.gesetze
                );
            }
            for r in g.eu_meistzitiert.iter().take(5) {
                println!(
                    "  EU: {} {} — {} Gesetze, {} Umsetzungsgesetze",
                    r.celex,
                    r.bezeichnung,
                    r.gesetze,
                    r.umsetzungsgesetze.len()
                );
            }
            let z_bytes = g.zusammenfassung().schreiben(&summary)?;
            println!(
                "{} ({:.1} MB), {} ({:.0} KB) in {} ms (laden {} ms, {:?}, schreiben {} ms)",
                out.display(),
                bytes as f64 / 1e6,
                summary.display(),
                z_bytes as f64 / 1e3,
                t.elapsed().as_millis(),
                t_laden,
                g.dauer_ms,
                t_schreiben.elapsed().as_millis()
            );
        }
        Cmd::Impact {
            data_dir,
            slug,
            einheit,
            graph: pfad,
            live,
            json,
            max_gesetze,
        } => {
            let t = Instant::now();
            let (g, quelle) = if !live && pfad.exists() {
                (graph::Graph::laden(&pfad)?, "graph")
            } else {
                (graph::Graph::bauen(&Korpus::laden(&data_dir)?), "live")
            };
            let t_laden = t.elapsed().as_millis();
            let t = Instant::now();
            let mut imp = g.impact(&slug, &einheit);
            imp.dauer_ms.insert(format!("laden_{quelle}"), t_laden);
            imp.dauer_ms
                .insert("abfrage".into(), t.elapsed().as_millis());
            if json {
                println!("{}", serde_json::to_string_pretty(&imp)?);
            } else {
                print!("{}", imp.text(max_gesetze));
            }
            if !imp.gesetz_bekannt {
                std::process::exit(2);
            }
        }
        Cmd::Mcp {
            data_dir,
            results_dir,
            fixtures_dir,
        } => {
            let server = mcp::Server::neu(&data_dir, &results_dir, &fixtures_dir);
            server.serve(std::io::stdin().lock(), std::io::stdout().lock())?;
        }
        Cmd::MuenchenScan {
            muenchen_dir,
            bayern_dir,
            bund_dir,
            lean_dir,
            max_zertifikate,
            audit_register,
            out,
        } => {
            let b = leanrecht_muenchen::muenchen_scan(&leanrecht_muenchen::ScanOptionen {
                muenchen_dir,
                bayern_dir,
                bund_dir,
                lean_dir,
                max_zertifikate,
                audit_register: (!audit_register.as_os_str().is_empty()).then_some(audit_register),
            })?;
            json_schreiben(&out, &b)?;
            muenchen_zusammenfassung(&b);
            eprintln!("Bericht: {}", out.display());
        }
        Cmd::MuenchenOparl {
            muenchen_dir,
            basis,
            tage,
            max_seiten,
            pause_ms,
            out,
        } => {
            let satzungen = leanrecht_muenchen::register_laden(&muenchen_dir)?;
            let opt = leanrecht_muenchen::oparl::OparlOptionen {
                basis,
                created_since: leanrecht_muenchen::oparl::datum_heute_minus(tage),
                max_seiten,
                pause: Duration::from_millis(pause_ms),
            };
            let b = leanrecht_muenchen::oparl::abgleich(&opt, &satzungen)?;
            json_schreiben(&out, &b)?;
            println!(
                "OParl live={} | Seiten {}/{} | Papiere {} | relevant {} | zugeordnet {} | Register {}",
                b.live,
                b.seiten_geladen,
                b.gesamtseiten_laut_server
                    .map(|x| x.to_string())
                    .unwrap_or_else(|| "?".into()),
                b.papiere_geladen,
                b.papiere_relevant,
                b.papiere_zugeordnet,
                b.satzungen_im_register
            );
            println!("Endpunkt: {}", b.endpunkt.hinweis);
            for t in b.treffer.iter().take(20) {
                let z: Vec<String> = t
                    .zuordnungen
                    .iter()
                    .map(|z| format!("Nr. {} {} ({})", z.stadtrecht_nr, z.kurztitel, z.staerke))
                    .collect();
                println!(
                    "  {} {} → {}",
                    t.papier.reference.as_deref().unwrap_or("–"),
                    t.papier.name.chars().take(90).collect::<String>(),
                    z.join(", ")
                );
            }
            eprintln!("Bericht: {}", out.display());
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

fn muenchen_zusammenfassung(b: &leanrecht_muenchen::Bericht) {
    let m = &b.muenchen;
    println!(
        "München: {}/{} Dateien geparst ({} vollständig), {} Einheiten ({} aktiv, {} weggefallen, {} unbekannt), {} Bußgeldvorschriften in {} Satzungen",
        m.geparst,
        m.dateien,
        m.vollstaendig,
        m.einheiten,
        m.einheiten_aktiv,
        m.einheiten_weggefallen,
        m.einheiten_unbekannt,
        m.bussgeldvorschriften,
        m.mit_bussgeldvorschrift
    );
    println!(
        "Bayern: {} Gesetze ({} vollständig), {} Einheiten | Bund: {} Dokumente",
        b.bayern.gesetze, b.bayern.vollstaendig, b.bayern.einheiten, b.bund.dokumente
    );
    let v = &b.verweise;
    println!(
        "Verweise: {} gesamt | intern {} | Bayern {} ({} Satzungen, {} Gesetze) | Bund {} ({} Satzungen, {} Gesetze) | EU {} | unaufgelöst {}",
        v.gesamt,
        v.muenchen_intern.gesamt,
        v.bayern.gesamt,
        v.bayern.satzungen,
        v.bayern.ziel_gesetze,
        v.bund.gesamt,
        v.bund.satzungen,
        v.bund.ziel_gesetze,
        v.eu.gesamt,
        v.unaufgeloest.gesamt
    );
    let s = &b.befunde_statistik;
    println!(
        "Befunde: {} | hoch+plausibel {} | durch Gegenprobe abgewertet {} | {:?}",
        s.gesamt, s.hoch_plausibel, s.verworfen_durch_gegenprobe, s.nach_kategorie
    );
    for x in b.top_befunde.iter().take(20) {
        println!(
            "  [{}] Nr. {} {} {} — {:?} — „{}“",
            kurz(x.status),
            x.satzung_nr,
            x.satzung_kurztitel,
            x.stelle,
            x.kategorie,
            x.fundtext
        );
    }
    if let Some(a) = &b.audit {
        println!(
            "Live-Register: {} Seiten, {} Fundstellen, {} im Bericht, {:?}, fehlend {:?}, Widersprüche {:?}",
            a.eintraege, a.fundstellen, a.im_bericht, a.nach_urteil, a.fehlend, a.widersprueche
        );
    }
    println!(
        "DM-Beträge: {} | Nennungen aufgehobener Gesetze: {:?} | Lean-Zertifikate: {} | {} ms",
        b.dm_betraege.len(),
        b.nennungen_nach_art,
        b.lean_zertifikate.len(),
        b.zeiten.gesamt_ms
    );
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
