//! Model Context Protocol server over stdio: newline-delimited JSON-RPC 2.0 with the methods
//! `initialize`, `notifications/initialized`, `ping`, `tools/list` and `tools/call`. The corpus
//! and the blast-radius graph load lazily on the first tool call that needs them; every tool is
//! read-only. `berechne_frist` and `transfer_2026_check` need neither: they run the Rust mirrors
//! of the Lean models in [`crate::rechner`].

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};

use crate::audit::{AuditRegistry, Urteil};
use crate::cilint::{self, EntwurfInfo};
use crate::gii::{kanonisch_enbez, sha256_hex};
use crate::graph::{self, Graph};
use crate::hdr;
use crate::model::{EinheitStatus, NormIndex};
use crate::patch::PatchOp;
use crate::rechner;
use crate::sanctions::Korpus;

/// Newest protocol revision this server implements.
pub const PROTOKOLL: &str = "2025-06-18";
const PROTOKOLLE: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];
const MAX_LISTE: usize = 50;

pub struct Server {
    data_dir: PathBuf,
    results_dir: PathBuf,
    fixtures_dir: PathBuf,
    korpus: OnceLock<std::result::Result<Korpus, String>>,
    graph: OnceLock<std::result::Result<Graph, String>>,
}

impl Server {
    pub fn neu(data_dir: &Path, results_dir: &Path, fixtures_dir: &Path) -> Self {
        Self {
            data_dir: data_dir.to_path_buf(),
            results_dir: results_dir.to_path_buf(),
            fixtures_dir: fixtures_dir.to_path_buf(),
            korpus: OnceLock::new(),
            graph: OnceLock::new(),
        }
    }

    /// Server over an already loaded corpus (tests, embedding).
    pub fn mit_korpus(k: Korpus, results_dir: &Path, fixtures_dir: &Path) -> Self {
        let s = Self::neu(Path::new(""), results_dir, fixtures_dir);
        let _ = s.korpus.set(Ok(k));
        s
    }

    fn korpus(&self) -> Result<&Korpus> {
        self.korpus
            .get_or_init(|| Korpus::laden(&self.data_dir).map_err(|e| format!("{e:#}")))
            .as_ref()
            .map_err(|e| anyhow!("Korpus nicht ladbar: {e}"))
    }

    /// The exported graph when present, else built from the corpus.
    fn graph(&self) -> Result<&Graph> {
        self.graph
            .get_or_init(|| {
                let pfad = self.results_dir.join("blast_graph.json");
                if pfad.exists() {
                    return Graph::laden(&pfad).map_err(|e| format!("{e:#}"));
                }
                self.korpus()
                    .map(Graph::bauen)
                    .map_err(|e| format!("{e:#}"))
            })
            .as_ref()
            .map_err(|e| anyhow!("Graph nicht ladbar: {e}"))
    }

    /// Reads requests line by line and writes one response line per request (none for
    /// notifications) until the input ends.
    pub fn serve<R: BufRead, W: Write>(&self, eingabe: R, mut ausgabe: W) -> Result<()> {
        for zeile in eingabe.lines() {
            let zeile = zeile.context("stdin lesen")?;
            if zeile.trim().is_empty() {
                continue;
            }
            if let Some(a) = self.zeile(&zeile) {
                writeln!(ausgabe, "{a}")?;
                ausgabe.flush()?;
            }
        }
        Ok(())
    }

    /// Response to one raw message line, `None` for notifications and client responses.
    pub fn zeile(&self, zeile: &str) -> Option<Value> {
        match serde_json::from_str::<Value>(zeile) {
            Ok(v) => self.nachricht(&v),
            Err(e) => Some(fehler(Value::Null, -32700, &format!("Parse error: {e}"))),
        }
    }

    pub fn nachricht(&self, v: &Value) -> Option<Value> {
        let id = v.get("id").cloned();
        let Some(methode) = v.get("method").and_then(Value::as_str) else {
            // A response from the client, or garbage with an id.
            return match (id, v.get("result").or(v.get("error"))) {
                (Some(id), None) => Some(fehler(id, -32600, "Invalid Request")),
                _ => None,
            };
        };
        let id = id?;
        let params = v.get("params").cloned().unwrap_or(Value::Null);
        Some(match methode {
            "initialize" => ergebnis(id, initialisieren(&params)),
            "ping" => ergebnis(id, json!({})),
            "tools/list" => ergebnis(id, json!({ "tools": werkzeuge() })),
            "tools/call" => {
                let Some(name) = params.get("name").and_then(Value::as_str) else {
                    return Some(fehler(id, -32602, "tools/call ohne name"));
                };
                if !werkzeuge().iter().any(|w| w["name"] == name) {
                    return Some(fehler(id, -32602, &format!("Unbekanntes Werkzeug: {name}")));
                }
                let args = params.get("arguments").cloned().unwrap_or(json!({}));
                ergebnis(id, self.aufruf(name, &args))
            }
            m => fehler(id, -32601, &format!("Method not found: {m}")),
        })
    }

    /// `tools/call` result; tool failures are reported in-band with `isError`.
    fn aufruf(&self, name: &str, args: &Value) -> Value {
        let r = match name {
            "search_law" => self.search_law(args),
            "get_norm" => self.get_norm(args),
            "what_cites" => self.what_cites(args),
            "eu_transposition" => self.eu_transposition(args),
            "list_verified_bugs" => self.list_verified_bugs(args),
            "lint_hdr_text" => self.lint_hdr_text(args),
            "berechne_frist" => rechner::berechne_frist(args).map(|(z, v)| (Some(z), v)),
            "transfer_2026_check" => rechner::transfer_2026_check(args).map(|(z, v)| (Some(z), v)),
            _ => Err(anyhow!("Unbekanntes Werkzeug: {name}")),
        };
        match r {
            Ok((zusammenfassung, daten)) => {
                let mut content = Vec::new();
                if let Some(z) = zusammenfassung {
                    content.push(json!({ "type": "text", "text": z }));
                }
                content.push(json!({
                    "type": "text",
                    "text": serde_json::to_string_pretty(&daten).unwrap_or_default()
                }));
                json!({ "content": content, "structuredContent": daten, "isError": false })
            }
            Err(e) => json!({
                "content": [{ "type": "text", "text": format!("{e:#}") }],
                "isError": true
            }),
        }
    }

    // -----------------------------------------------------------------------------------------
    // Tools
    // -----------------------------------------------------------------------------------------

    fn search_law(&self, a: &Value) -> Werkzeugergebnis {
        let anfrage = text_arg(a, "query")?;
        let limit = zahl_arg(a, "limit", 10).clamp(1, MAX_LISTE);
        let normen = a.get("normen").and_then(Value::as_bool).unwrap_or(false);
        let k = self.korpus()?;
        let q = anfrage.trim().to_lowercase();
        let woerter: Vec<&str> = q.split_whitespace().collect();
        let mut treffer: Vec<(u32, &NormIndex)> = k
            .dokumente
            .iter()
            .filter_map(|d| bewertung(d, &q, &woerter).map(|s| (s, d)))
            .collect();
        treffer.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| titel(a.1).len().cmp(&titel(b.1).len()))
                .then_with(|| a.1.gii_slug.cmp(&b.1.gii_slug))
        });
        let gesamt = treffer.len();
        let gesetze: Vec<Value> = treffer
            .iter()
            .take(limit)
            .map(|(s, d)| {
                json!({
                    "slug": d.gii_slug,
                    "jurabk": d.jurabk,
                    "amtabk": d.amtabk,
                    "titel": titel(d),
                    "ausfertigung": d.ausfertigung_datum,
                    "stand": d.fassung_stand,
                    "einheiten_aktiv": d.einheiten.iter().filter(|e| e.status == EinheitStatus::Aktiv).count(),
                    "vollstaendig": d.vollstaendig,
                    "url": format!("https://www.gesetze-im-internet.de/{}/", d.gii_slug),
                    "relevanz": s,
                })
            })
            .collect();
        let mut out = json!({ "anfrage": anfrage, "treffer": gesamt, "gesetze": gesetze });
        if normen {
            let einheiten: Vec<Value> = k
                .dokumente
                .iter()
                .flat_map(|d| d.einheiten.iter().map(move |e| (d, e)))
                .filter(|(_, e)| e.status == EinheitStatus::Aktiv)
                .filter(|(_, e)| {
                    e.titel.as_deref().is_some_and(|t| {
                        let t = t.to_lowercase();
                        woerter.iter().all(|w| t.contains(w))
                    })
                })
                .take(limit)
                .map(|(d, e)| {
                    json!({
                        "slug": d.gii_slug, "jurabk": d.jurabk, "einheit": e.enbez,
                        "titel": e.titel, "url": graph::gii_url(&d.gii_slug, &e.enbez)
                    })
                })
                .collect();
            out["normen"] = json!(einheiten);
        }
        Ok((None, out))
    }

    fn get_norm(&self, a: &Value) -> Werkzeugergebnis {
        let k = self.korpus()?;
        let d = gesetz_finden(k, text_arg(a, "slug")?)?;
        let roh = text_arg(a, "einheit")?;
        let enbez = kanonisch_enbez(roh);
        let Some(e) = d.einheiten.iter().find(|e| e.enbez == enbez) else {
            let aehnlich: Vec<&str> = d
                .einheiten
                .iter()
                .map(|e| e.enbez.as_str())
                .filter(|x| {
                    x.split(' ')
                        .nth(1)
                        .map(|n| n.trim_end_matches(char::is_alphabetic))
                        == enbez
                            .split(' ')
                            .nth(1)
                            .map(|n| n.trim_end_matches(char::is_alphabetic))
                })
                .take(10)
                .collect();
            bail!(
                "{} hat keine Einheit „{enbez}“{}",
                d.jurabk,
                if aehnlich.is_empty() {
                    String::new()
                } else {
                    format!(" (ähnlich: {})", aehnlich.join(", "))
                }
            );
        };
        let absaetze: Vec<Value> = e
            .gliederung
            .iter()
            .map(|a| json!({ "label": a.label, "status": a.status, "text": a.text }))
            .collect();
        Ok((
            None,
            json!({
                "slug": d.gii_slug,
                "jurabk": d.jurabk,
                "gesetz": titel(d),
                "einheit": e.enbez,
                "titel": e.titel,
                "status": e.status,
                "text": e.text,
                "absaetze": absaetze,
                "fussnoten": (!e.fussnoten.is_empty()).then_some(&e.fussnoten),
                "fassung": d.fassung_stand,
                "quelldatei": d.source_path,
                "source_sha256": d.source_sha256,
                "byte_span": [e.byte_span.0, e.byte_span.1],
                "url": graph::gii_url(&d.gii_slug, &e.enbez),
            }),
        ))
    }

    fn what_cites(&self, a: &Value) -> Werkzeugergebnis {
        let g = self.graph()?;
        let slug = graph_slug(g, text_arg(a, "slug")?)?;
        let einheit = text_arg(a, "einheit")?;
        let max = zahl_arg(a, "max_gesetze", 25).clamp(1, 500);
        let mut imp = g.impact(&slug, einheit);
        let text = imp.text(max.min(25));
        let weitere = imp.zitierende.len().saturating_sub(max);
        imp.zitierende.truncate(max);
        let mut v = serde_json::to_value(&imp)?;
        v["weitere_gesetze"] = json!(weitere);
        Ok((Some(text), v))
    }

    fn eu_transposition(&self, a: &Value) -> Werkzeugergebnis {
        let g = self.graph()?;
        if let Some(s) = a.get("slug").and_then(Value::as_str) {
            let slug = graph_slug(g, s)?;
            let bezuege = g.eu_des_gesetzes(&slug, None);
            return Ok((
                None,
                json!({ "slug": slug, "jurabk": g.gesetz(&slug).map(|k| k.jurabk.clone()), "eu_bezuege": bezuege }),
            ));
        }
        let celex = if let Some(c) = a.get("celex").and_then(Value::as_str) {
            graph::celex_normalisieren(c).ok_or_else(|| anyhow!("keine CELEX-Nummer: {c}"))?
        } else if let Some(b) = a.get("bezeichnung").and_then(Value::as_str) {
            graph::eu_zitate(b)
                .into_iter()
                .next()
                .map(|z| z.celex)
                .ok_or_else(|| anyhow!("kein EU-Rechtsakt erkannt in „{b}“"))?
        } else {
            bail!("celex, bezeichnung oder slug angeben");
        };
        let r = g.eu_rang(&celex);
        let text = format!(
            "{} {} ({}): {} deutsche Gesetze, {} Umsetzungs-/Durchführungsgesetze{}{}",
            r.celex,
            r.bezeichnung,
            r.typ,
            r.gesetze,
            r.umsetzungsgesetze.len(),
            r.ersetzt_durch
                .as_ref()
                .map(|e| format!(
                    "; aufgehoben, Verweise gelten als Verweise auf {} ({})",
                    e.neu, e.grundlage
                ))
                .unwrap_or_default(),
            if r.ueber_entsprechung.is_empty() {
                String::new()
            } else {
                format!(
                    "; zusätzlich {} Gesetze über Entsprechungsklausel (Zitat des Vorgängerakts)",
                    r.ueber_entsprechung.len()
                )
            }
        );
        Ok((Some(text), serde_json::to_value(&r)?))
    }

    fn list_verified_bugs(&self, a: &Value) -> Werkzeugergebnis {
        let status = a.get("status").and_then(Value::as_str);
        let ministerium = a.get("ministerium").and_then(Value::as_str);
        let index = self.results_dir.join("meldungen_index.json");
        if index.exists() {
            let text = std::fs::read_to_string(&index)?;
            let v: Value =
                serde_json::from_str(&text).with_context(|| format!("{}", index.display()))?;
            let eintraege: Vec<Value> = v["eintraege"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|m| status.is_none_or(|s| m["status"].as_str().is_some_and(|x| x.eq_ignore_ascii_case(s))))
                .filter(|m| {
                    ministerium.is_none_or(|s| m["ministerium"]["kurz"].as_str().is_some_and(|x| x.eq_ignore_ascii_case(s)))
                })
                .map(|m| {
                    json!({
                        "id": m["id"],
                        "fall": m["fall"],
                        "gesetz": m["gesetz"],
                        "gii_slug": m["gii_slug"],
                        "ministerium": m["ministerium"]["kurz"],
                        "status": m["status"],
                        "fundstellen": m["fundstellen"].as_array().into_iter().flatten().map(|f| json!({
                            "stelle": f["stelle"], "ziel": f["ziel"], "status": f["status"],
                            "sha256": f["sha256"], "byte_span": f["byte_span"], "span_geprueft": f["span_geprueft"],
                        })).collect::<Vec<_>>(),
                        "lean": m["lean"],
                        "reparatur": m["reparatur"],
                        "gegenprobe": m["gegenprobe"]["ergebnis"],
                        "meldung": format!("meldungen/{}", m["datei"].as_str().unwrap_or_default()),
                    })
                })
                .collect();
            let befunde: usize = eintraege
                .iter()
                .map(|m| m["fundstellen"].as_array().map_or(0, Vec::len))
                .sum();
            return Ok((
                Some(format!(
                    "{} verifizierte Fehler ({befunde} Fundstellen) aus {}",
                    eintraege.len(),
                    index.display()
                )),
                json!({
                    "quelle": index.display().to_string(),
                    "stand": v["stand"],
                    "hinweis": v["hinweis"],
                    "anzahl": eintraege.len(),
                    "befunde": befunde,
                    "eintraege": eintraege,
                }),
            ));
        }
        let pfad = self.fixtures_dir.join("audit_verifiziert.json");
        let r = AuditRegistry::laden(&pfad)?;
        let eintraege: Vec<Value> = r
            .eintraege
            .iter()
            .filter(|e| e.urteil == Urteil::EchterFehler)
            .map(|e| {
                json!({
                    "id": e.id, "fall": e.fall, "gesetz": e.gesetz, "runde": e.runde,
                    "befund_ids": e.befund_ids, "lean": e.lean_zertifikate, "belege": e.belege,
                })
            })
            .collect();
        Ok((
            Some(format!(
                "{} verifizierte Fehler aus {}",
                eintraege.len(),
                pfad.display()
            )),
            json!({
                "quelle": pfad.display().to_string(),
                "stand": r.stand,
                "anzahl": eintraege.len(),
                "eintraege": eintraege,
            }),
        ))
    }

    fn lint_hdr_text(&self, a: &Value) -> Werkzeugergebnis {
        let text = text_arg(a, "text")?;
        let drucksache = a
            .get("drucksache")
            .and_then(Value::as_str)
            .unwrap_or("(MCP-Entwurf)");
        let k = self.korpus()?;
        let e = hdr::kompiliere(text, &k.registry)?;
        let nicht: Vec<Value> = e
            .nicht_unterstuetzt()
            .map(|b| {
                let grund = match &b.op {
                    PatchOp::NichtUnterstuetzt { grund, .. } => grund.clone(),
                    _ => String::new(),
                };
                json!({
                    "artikel": b.artikel, "gliederung": b.gliederung,
                    "wortlaut": b.wortlaut.chars().take(240).collect::<String>(), "grund": grund,
                })
            })
            .collect();
        let info = EntwurfInfo {
            pfad: "(MCP lint_hdr_text)".into(),
            sha256: sha256_hex(text.as_bytes()),
            format: "hdr-prosa",
            drucksache: drucksache.to_string(),
            titel: e.gesetz.titel.clone(),
            quelle: e.gesetz.quelle.clone(),
            hinweis: e.gesetz.hinweis.clone(),
            artikel: e.gesetz.artikel.len(),
            befehle: e.befehle.len(),
            nicht_unterstuetzt: nicht.len(),
        };
        let lauf = cilint::lint(k, e.gesetz.clone(), info, true);
        let b = &lauf.bericht;
        let zielgesetze: Vec<Value> = e
            .artikel
            .iter()
            .filter(|x| x.ziel_slug.is_some() || x.ziel_name.is_some())
            .map(|x| json!({ "artikel": x.bezeichnung, "ziel": x.ziel_name, "slug": x.ziel_slug }))
            .collect();
        let ergebnis = if !nicht.is_empty() && b.neu_eingefuehrte_fehler.is_empty() {
            "teilweise_unentscheidbar"
        } else {
            b.zusammenfassung.ergebnis
        };
        let text = format!(
            "{ergebnis}: {} Artikel, {} Befehle ({} nicht unterstützt); behoben {}, neu {}, unentscheidbar {}",
            e.artikel.len(),
            e.befehle.len(),
            nicht.len(),
            b.behobene_bestandsfehler.len(),
            b.neu_eingefuehrte_fehler.len(),
            b.unentscheidbar.len()
        );
        Ok((
            Some(text),
            json!({
                "ergebnis": ergebnis,
                "ci_ergebnis": b.zusammenfassung.ergebnis,
                "entwurf_sha256": b.entwurf.sha256,
                "artikel": e.artikel.len(),
                "zielgesetze": zielgesetze,
                "befehle": e.befehle.len(),
                "nicht_unterstuetzt": nicht,
                "stichtage": b.stichtage.iter().map(|s| s.stichtag.clone()).collect::<Vec<_>>(),
                "behobene_bestandsfehler": b.behobene_bestandsfehler.iter().take(MAX_LISTE).collect::<Vec<_>>(),
                "neu_eingefuehrte_fehler": b.neu_eingefuehrte_fehler.iter().take(MAX_LISTE).collect::<Vec<_>>(),
                "unentscheidbar": b.unentscheidbar.iter().take(MAX_LISTE).collect::<Vec<_>>(),
                "anzahl": {
                    "behoben": b.behobene_bestandsfehler.len(),
                    "neu": b.neu_eingefuehrte_fehler.len(),
                    "unentscheidbar": b.unentscheidbar.len(),
                },
            }),
        ))
    }
}

type Werkzeugergebnis = Result<(Option<String>, Value)>;

fn ergebnis(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn fehler(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn initialisieren(params: &Value) -> Value {
    let gewuenscht = params.get("protocolVersion").and_then(Value::as_str);
    let version = gewuenscht
        .filter(|v| PROTOKOLLE.contains(v))
        .unwrap_or(PROTOKOLL);
    json!({
        "protocolVersion": version,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": {
            "name": "leanrecht",
            "title": "LeanRecht",
            "version": env!("CARGO_PKG_VERSION"),
        },
        "instructions": "Werkzeuge über das Bundesrecht aus gesetze-im-internet.de: Gesetze suchen, \
            Normtext mit SHA-256 und Byte-Span abrufen, Zitierungen und EU-Bezüge einer Norm \
            (Wirkungsbereich), verifizierte Verweisfehler, eine CI-Prüfung von Änderungsbefehlen \
            in HdR-Prosa, ein in Lean 4 verifizierter Fristenrechner (BGB, AO, ZPO, VwVfG, alle \
            16 Länder) und die Transferentzugsraten 2026 (Haushalte A, B, C). Alle Werkzeuge lesen nur.",
    })
}

fn objekt(props: Value, pflicht: &[&str]) -> Value {
    json!({ "type": "object", "properties": props, "required": pflicht, "additionalProperties": false })
}

/// Tool descriptors for `tools/list`.
pub fn werkzeuge() -> Vec<Value> {
    let nur_lesen = json!({ "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false });
    let slug = json!({ "type": "string", "description": "GII-Kürzel (z. B. owig_1968) oder Abkürzung (OWiG)" });
    let einheit = json!({ "type": "string", "description": "Einheit, z. B. „§ 36“ oder „Art. 3“" });
    vec![
        json!({
            "name": "search_law",
            "title": "Gesetz suchen",
            "description": "Sucht Bundesgesetze und -verordnungen nach Abkürzung, GII-Kürzel oder Titelwörtern; optional auch Normüberschriften.",
            "inputSchema": objekt(json!({
                "query": { "type": "string", "description": "Suchbegriff, z. B. „OWiG“ oder „Ordnungswidrigkeiten“" },
                "limit": { "type": "integer", "minimum": 1, "maximum": MAX_LISTE, "default": 10 },
                "normen": { "type": "boolean", "default": false, "description": "Auch Überschriften einzelner Normen durchsuchen" }
            }), &["query"]),
            "annotations": nur_lesen,
        }),
        json!({
            "name": "get_norm",
            "title": "Norm abrufen",
            "description": "Wortlaut einer Einheit mit Absätzen, Fußnoten, Fassung, SHA-256 der Quelldatei und Byte-Span.",
            "inputSchema": objekt(json!({ "slug": slug, "einheit": einheit }), &["slug", "einheit"]),
            "annotations": nur_lesen,
        }),
        json!({
            "name": "what_cites",
            "title": "Wer zitiert diese Norm?",
            "description": "Wirkungsbereich einer Einheit: zitierende Normen nach Gesetz (1. Grad), deren Zitierer (2. Grad) und EU-Bezüge.",
            "inputSchema": objekt(json!({
                "slug": slug, "einheit": einheit,
                "max_gesetze": { "type": "integer", "minimum": 1, "maximum": 500, "default": 25 }
            }), &["slug", "einheit"]),
            "annotations": nur_lesen,
        }),
        json!({
            "name": "eu_transposition",
            "title": "EU-Umsetzung",
            "description": "Deutsche Gesetze, die einen EU-Rechtsakt umsetzen, durchführen oder zitieren (inkl. Entsprechungsklauseln aufgehobener Vorgänger); alternativ alle EU-Bezüge eines Gesetzes.",
            "inputSchema": objekt(json!({
                "celex": { "type": "string", "description": "CELEX-Nummer, z. B. 32016R0679" },
                "bezeichnung": { "type": "string", "description": "z. B. „Verordnung (EU) 2016/679“ oder „Richtlinie 95/46/EG“" },
                "slug": { "type": "string", "description": "Statt eines Rechtsakts: EU-Bezüge dieses Gesetzes" }
            }), &[]),
            "annotations": nur_lesen,
        }),
        json!({
            "name": "list_verified_bugs",
            "title": "Verifizierte Fehler",
            "description": "Verifizierte Verweisfehler im Bundesrecht mit Fundstelle (SHA-256, Byte-Span), Lean-Zertifikat, Reparaturbefehl und Status.",
            "inputSchema": objekt(json!({
                "status": { "type": "string", "enum": ["Offen", "ImEntwurf", "Gemeldet", "Behoben"] },
                "ministerium": { "type": "string", "description": "Kürzel, z. B. BMF" }
            }), &[]),
            "annotations": nur_lesen,
        }),
        json!({
            "name": "lint_hdr_text",
            "title": "Änderungsbefehle prüfen",
            "description": "Kompiliert Änderungsbefehle in HdR-Prosa („Artikel 1 / Änderung des …-gesetzes / § 3 wird aufgehoben.“) und prüft sie per CI-Lint gegen das ganze Bundesrecht: behobene und neu eingeführte Verweisfehler, nicht ausführbare Befehle.",
            "inputSchema": objekt(json!({
                "text": { "type": "string", "description": "Gesetzentwurf oder Auszug in HdR-Prosa" },
                "drucksache": { "type": "string" }
            }), &["text"]),
            "annotations": nur_lesen,
        }),
        json!({
            "name": "berechne_frist",
            "title": "Frist berechnen (Lean-verifiziert)",
            "description": "Fristende nach §§ 187–193 BGB, § 108 AO, § 222 ZPO oder § 31 VwVfG mit den gesetzlichen Feiertagen des Landes (inkl. kommunaler Feiertage in BY, SN, TH); optional zuerst die Bekanntgabefiktion des § 122 Abs. 2 Nr. 1 AO (drei Tage bei Aufgabe bis 31.12.2024, vier Tage ab 01.01.2025). Rechnet mit dem Rust-Spiegel des Lean-4-Kerns LeanRecht.Fristen und nennt die Lean-Aussage.",
            "inputSchema": objekt(json!({
                "startdatum": { "type": "string", "description": "Ereignistag (Ereignisfrist) bzw. erster Tag (Beginnfrist), JJJJ-MM-TT oder TT.MM.JJJJ" },
                "aufgabe_zur_post": { "type": "string", "description": "Statt startdatum: Tag der Aufgabe eines Verwaltungsakts zur Post (§ 122 Abs. 2 Nr. 1 AO); die Frist läuft ab der fingierten Bekanntgabe" },
                "fristart": { "type": "string", "enum": ["ereignis", "beginn"], "default": "ereignis", "description": "§ 187 Abs. 1 oder Abs. 2 BGB" },
                "dauer": { "type": "integer", "minimum": 1, "maximum": 1200 },
                "einheit": { "type": "string", "enum": ["tage", "wochen", "monate", "jahre"] },
                "rechtsgebiet": { "type": "string", "enum": ["BGB", "AO", "ZPO", "VwVfG"], "default": "BGB" },
                "land": { "type": "string", "enum": ["BW", "BY", "BE", "BB", "HB", "HH", "HE", "MV", "NI", "NW", "RP", "SL", "SN", "ST", "SH", "TH"] },
                "mariae_himmelfahrt": { "type": "boolean", "default": false, "description": "BY: Gemeinde mit überwiegend katholischer Bevölkerung" },
                "friedensfest": { "type": "boolean", "default": false, "description": "BY: Stadtgebiet Augsburg" },
                "fronleichnam": { "type": "boolean", "default": false, "description": "SN/TH: Gemeinde mit Fronleichnam" },
                "erklaerung_oder_leistung": { "type": "boolean", "default": true, "description": "§ 193 BGB: Willenserklärung oder Leistung (sonst keine Verschiebung)" },
                "hinweis_auf_bestimmten_tag": { "type": "boolean", "default": false, "description": "§ 31 Abs. 3 Satz 2 VwVfG" },
                "behoerdlicher_leistungszeitraum": { "type": "boolean", "default": false, "description": "§ 108 Abs. 4 AO, § 31 Abs. 4 VwVfG" }
            }), &["land", "dauer", "einheit"]),
            "annotations": nur_lesen,
        }),
        json!({
            "name": "transfer_2026_check",
            "title": "Transferentzugsrate 2026",
            "description": "Haushaltsnetto 2026 bei einem Monatsbrutto (Einkommensteuer, Sozialabgaben, Grundsicherungsgeld, Wohngeld, Kinderzuschlag, Kindergeld) für drei Modellhaushalte, Grenzbelastung der letzten 10 € und die in Lean 4 bewiesenen Fallen in der Nähe, in denen mehr Brutto weniger Netto bringt. Optional Vergleich mit einem zweiten Brutto.",
            "inputSchema": objekt(json!({
                "haushalt": { "type": "string", "enum": ["A", "B", "C"], "description": "A: alleinerziehend, 1 Kind; B: Ehepaar, Alleinverdiener, 2 Kinder; C: alleinstehend" },
                "brutto_euro": { "type": "number", "minimum": 0, "maximum": 6000, "description": "Monatsbrutto in Euro" },
                "vergleich_brutto_euro": { "type": "number", "minimum": 0, "maximum": 6000 }
            }), &["haushalt", "brutto_euro"]),
            "annotations": nur_lesen,
        }),
    ]
}

fn text_arg<'a>(a: &'a Value, name: &str) -> Result<&'a str> {
    a.get(name)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| anyhow!("Argument „{name}“ fehlt"))
}

fn zahl_arg(a: &Value, name: &str, standard: usize) -> usize {
    a.get(name)
        .and_then(Value::as_u64)
        .map_or(standard, |n| n as usize)
}

fn titel(d: &NormIndex) -> &str {
    d.langue
        .as_deref()
        .or(d.kurzue.as_deref())
        .unwrap_or_default()
}

fn bewertung(d: &NormIndex, q: &str, woerter: &[&str]) -> Option<u32> {
    let abk: Vec<String> = [
        Some(d.jurabk.as_str()),
        d.amtabk.as_deref(),
        Some(d.gii_slug.as_str()),
    ]
    .into_iter()
    .flatten()
    .map(str::to_lowercase)
    .collect();
    if abk.iter().any(|a| a == q) {
        return Some(100);
    }
    if abk.iter().any(|a| a.starts_with(q)) {
        return Some(80);
    }
    let t = format!(
        "{} {}",
        d.langue.as_deref().unwrap_or_default(),
        d.kurzue.as_deref().unwrap_or_default()
    )
    .to_lowercase();
    if !woerter.is_empty() && woerter.iter().all(|w| t.contains(w)) {
        return Some(60);
    }
    abk.iter().any(|a| a.contains(q)).then_some(40)
}

/// A law by GII slug or by (official) abbreviation.
fn gesetz_finden<'a>(k: &'a Korpus, s: &str) -> Result<&'a NormIndex> {
    if let Some(d) = k.get(s) {
        return Ok(d);
    }
    let s = s.trim();
    k.dokumente
        .iter()
        .find(|d| {
            d.amtabk
                .as_deref()
                .is_some_and(|a| a.eq_ignore_ascii_case(s))
        })
        .or_else(|| {
            k.dokumente
                .iter()
                .find(|d| d.jurabk.eq_ignore_ascii_case(s))
        })
        .ok_or_else(|| anyhow!("Gesetz „{s}“ nicht gefunden (search_law hilft)"))
}

fn graph_slug(g: &Graph, s: &str) -> Result<String> {
    if g.gesetz(s).is_some() {
        return Ok(s.to_string());
    }
    let s = s.trim();
    g.gesetze
        .iter()
        .find(|k| k.jurabk.eq_ignore_ascii_case(s))
        .or_else(|| {
            g.gesetze.iter().find(|k| {
                k.jurabk
                    .split(' ')
                    .next()
                    .is_some_and(|a| a.eq_ignore_ascii_case(s))
            })
        })
        .map(|k| k.slug.clone())
        .ok_or_else(|| anyhow!("Gesetz „{s}“ nicht im Graphen"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gii::parse_bytes;
    use std::io::Cursor;

    const ZIEL: &str = r#"<?xml version="1.0" encoding="UTF-8"?><dokumente builddate="20260101" doknr="BJNR000010026"><norm builddate="20260101" doknr="BJNR000010026"><metadaten><jurabk>ZielG</jurabk><amtabk>ZielG</amtabk><langue>Gesetz über Ziele</langue><ausfertigung-datum>2026-01-01</ausfertigung-datum></metadaten><textdaten><fussnoten><Content><P>(+++ Amtlicher Hinweis des Normgebers auf EG-Recht: Umsetzung der EURL 2019/1158 (CELEX Nr: 32019L1158) +++)</P></Content></fussnoten></textdaten></norm><norm doknr="BJNR000010026BJNE000100000"><metadaten><jurabk>ZielG</jurabk><enbez>§ 1</enbez><titel format="XML">Begriffe</titel></metadaten><textdaten><text format="XML"><Content><P>(1) Daten im Sinne der Verordnung (EU) 2016/679 und der Richtlinie 95/46/EG.</P><P>(2) Zweiter Absatz.</P></Content></text></textdaten></norm><norm doknr="BJNR000010026BJNE000200000"><metadaten><jurabk>ZielG</jurabk><enbez>§ 2</enbez><titel format="XML">Behörde</titel></metadaten><textdaten><text format="XML"><Content><P>Die Behörde nach § 1 Absatz 2 entscheidet.</P></Content></text></textdaten></norm></dokumente>"#;

    const QUELLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?><dokumente builddate="20260101" doknr="BJNR000020026"><norm builddate="20260101" doknr="BJNR000020026"><metadaten><jurabk>QuelleV</jurabk><langue>Verordnung über Quellen</langue><ausfertigung-datum>2026-01-01</ausfertigung-datum></metadaten></norm><norm doknr="BJNR000020026BJNE000100000"><metadaten><jurabk>QuelleV</jurabk><enbez>§ 1</enbez></metadaten><textdaten><text format="XML"><Content><P>Ordnungswidrig im Sinne des § 2 des Gesetzes über Ziele handelt, wer entgegen § 1 Absatz 1 des Gesetzes über Ziele Daten verarbeitet.</P></Content></text></textdaten></norm></dokumente>"#;

    const ENTWURF: &str = "Artikel 1\nÄnderung des Gesetzes über Ziele\n\
        Das Gesetz über Ziele vom 1. Januar 2026 (BGBl. 2026 I Nr. 1) wird wie folgt geändert:\n\
        1. § 2 wird aufgehoben.\n\
        Artikel 2\nInkrafttreten\nDieses Gesetz tritt am Tag nach der Verkündung in Kraft.\n";

    struct Umgebung {
        dir: PathBuf,
        server: Server,
    }

    impl Drop for Umgebung {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.dir).ok();
        }
    }

    fn umgebung(name: &str) -> Umgebung {
        let dir = std::env::temp_dir().join(format!("leanrecht-mcp-{name}-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("results")).unwrap();
        let mut docs = Vec::new();
        for (slug, xml) in [("zielg", ZIEL), ("quellev", QUELLE)] {
            let p = dir.join(format!("{slug}.xml"));
            std::fs::write(&p, xml).unwrap();
            docs.push(parse_bytes(xml.as_bytes(), slug, &p.to_string_lossy()));
        }
        std::fs::write(
            dir.join("results/meldungen_index.json"),
            serde_json::to_string(&json!({
                "stand": "2026-12-09", "hinweis": "Entwurf",
                "eintraege": [
                    { "id": "a", "fall": "ZielG § 2 → § 9", "gesetz": "ZielG", "gii_slug": "zielg",
                      "ministerium": { "kurz": "BMF" }, "status": "Offen", "datei": "a.md",
                      "fundstellen": [{ "stelle": "ZielG § 2", "ziel": "§ 9", "status": "fehlt",
                                        "sha256": "00", "byte_span": [1, 2], "span_geprueft": true }],
                      "lean": [], "reparatur": "Artikel 1 …", "gegenprobe": { "ergebnis": "bestanden" } },
                    { "id": "b", "fall": "QuelleV § 1", "gesetz": "QuelleV", "gii_slug": "quellev",
                      "ministerium": { "kurz": "BMI" }, "status": "Gemeldet", "datei": "b.md",
                      "fundstellen": [], "lean": [], "reparatur": "", "gegenprobe": null }
                ]
            }))
            .unwrap(),
        )
        .unwrap();
        let server = Server::mit_korpus(Korpus::neu(docs, None), &dir.join("results"), &dir);
        Umgebung { dir, server }
    }

    fn sitzung(s: &Server, nachrichten: &[Value]) -> Vec<Value> {
        let eingabe: String = nachrichten
            .iter()
            .map(|n| format!("{n}\n"))
            .collect::<String>()
            + "kein json\n";
        let mut aus = Vec::new();
        s.serve(Cursor::new(eingabe), &mut aus).unwrap();
        String::from_utf8(aus)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    fn aufruf(id: u64, name: &str, args: Value) -> Value {
        json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": name, "arguments": args } })
    }

    #[test]
    fn handshake_lists_eight_read_only_tools() {
        let u = umgebung("handshake");
        let r = sitzung(
            &u.server,
            &[
                json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
                    "protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": { "name": "test", "version": "0" } } }),
                json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
                json!({ "jsonrpc": "2.0", "id": "zwei", "method": "tools/list" }),
                json!({ "jsonrpc": "2.0", "id": 3, "method": "ping" }),
                json!({ "jsonrpc": "2.0", "id": 4, "method": "resources/list" }),
                aufruf(5, "gibt_es_nicht", json!({})),
            ],
        );
        // No response to the notification; one parse error for the trailing garbage line.
        assert_eq!(r.len(), 6, "{r:#?}");
        assert_eq!(r[0]["id"], 1);
        assert_eq!(r[0]["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(r[0]["result"]["serverInfo"]["name"], "leanrecht");
        assert!(r[0]["result"]["capabilities"]["tools"].is_object());
        assert_eq!(r[1]["id"], "zwei");
        let namen: Vec<&str> = r[1]["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            namen,
            [
                "search_law",
                "get_norm",
                "what_cites",
                "eu_transposition",
                "list_verified_bugs",
                "lint_hdr_text",
                "berechne_frist",
                "transfer_2026_check"
            ]
        );
        for t in r[1]["result"]["tools"].as_array().unwrap() {
            assert_eq!(t["inputSchema"]["type"], "object");
            assert_eq!(t["annotations"]["readOnlyHint"], true);
        }
        assert_eq!(r[2]["result"], json!({}));
        assert_eq!(r[3]["error"]["code"], -32601);
        assert_eq!(r[4]["error"]["code"], -32602);
        assert_eq!(r[5]["error"]["code"], -32700);
        assert_eq!(r[5]["id"], Value::Null);

        let unbekannt = u.server.zeile(r#"{"jsonrpc":"2.0","id":9,"method":"initialize","params":{"protocolVersion":"1999-01-01"}}"#);
        assert_eq!(unbekannt.unwrap()["result"]["protocolVersion"], PROTOKOLL);
    }

    #[test]
    fn tools_answer_from_corpus_graph_and_reports() {
        let u = umgebung("tools");
        let r = sitzung(
            &u.server,
            &[
                aufruf(
                    1,
                    "search_law",
                    json!({ "query": "Ziele", "normen": false }),
                ),
                aufruf(2, "get_norm", json!({ "slug": "ZielG", "einheit": "§ 1" })),
                aufruf(
                    3,
                    "what_cites",
                    json!({ "slug": "zielg", "einheit": "§ 2" }),
                ),
                aufruf(
                    4,
                    "eu_transposition",
                    json!({ "bezeichnung": "Verordnung (EU) 2016/679" }),
                ),
                aufruf(5, "eu_transposition", json!({ "slug": "zielg" })),
                aufruf(6, "list_verified_bugs", json!({ "status": "offen" })),
                aufruf(7, "lint_hdr_text", json!({ "text": ENTWURF })),
                aufruf(8, "get_norm", json!({ "slug": "zielg", "einheit": "§ 99" })),
                aufruf(9, "search_law", json!({})),
                aufruf(
                    10,
                    "berechne_frist",
                    json!({ "aufgabe_zur_post": "2024-12-31", "land": "BE", "dauer": 1, "einheit": "monate" }),
                ),
                aufruf(
                    11,
                    "transfer_2026_check",
                    json!({ "haushalt": "A", "brutto_euro": 2510, "vergleich_brutto_euro": 3240 }),
                ),
                aufruf(12, "berechne_frist", json!({ "land": "BE" })),
            ],
        );
        assert_eq!(r.len(), 13);
        let s = |i: usize| &r[i]["result"]["structuredContent"];
        for (i, x) in r.iter().take(7).chain(&r[9..11]).enumerate() {
            assert_eq!(x["result"]["isError"], false, "Aufruf {i}: {x:#}");
            assert!(x["result"]["content"][0]["text"].is_string());
        }

        assert_eq!(s(0)["gesetze"][0]["slug"], "zielg");
        assert_eq!(s(1)["titel"], "Begriffe");
        assert_eq!(s(1)["absaetze"].as_array().unwrap().len(), 2);
        assert!(s(1)["source_sha256"].as_str().unwrap().len() == 64);

        assert_eq!(s(2)["erster_grad"]["gesetze_extern"], 1, "{:#}", s(2));
        assert_eq!(s(2)["zitierende"][0]["slug"], "quellev");

        assert_eq!(s(3)["celex"], "32016R0679");
        assert_eq!(s(3)["ueber_entsprechung"][0]["slug"], "zielg", "{:#}", s(3));
        let eu: Vec<&str> = s(4)["eu_bezuege"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["celex"].as_str().unwrap())
            .collect();
        assert!(
            eu.contains(&"32019L1158") && eu.contains(&"31995L0046"),
            "{eu:?}"
        );

        assert_eq!(s(5)["anzahl"], 1);
        assert_eq!(s(5)["eintraege"][0]["id"], "a");
        assert_eq!(s(5)["befunde"], 1);

        // Repealing ZielG § 2 breaks the citation in QuelleV § 1.
        assert_eq!(s(6)["ci_ergebnis"], "fehlgeschlagen", "{:#}", s(6));
        assert_eq!(s(6)["befehle"], 1);
        assert!(s(6)["anzahl"]["neu"].as_u64().unwrap() >= 1);
        assert!(
            s(6)["neu_eingefuehrte_fehler"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["quelle_slug"] == "quellev"),
            "{:#}",
            s(6)
        );

        assert_eq!(r[7]["result"]["isError"], true);
        assert!(
            r[7]["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("§ 99")
        );
        assert_eq!(r[8]["result"]["isError"], true);

        // Lean: bekanntgabe_postmodg_stichtag (Aufgabe 31.12.2024 → Freitag 03.01.2025).
        assert_eq!(s(9)["bekanntgabe"]["bekanntgabe"]["datum"], "2025-01-03");
        assert_eq!(s(9)["fristende"]["datum"], "2025-02-03");
        assert!(
            r[9]["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .starts_with("Fristende: Montag, 03.02.2025")
        );
        // Falle A6: 2.510 € → 3.240 € Brutto, −21,30 € Netto.
        assert_eq!(s(10)["vergleich"]["delta_netto"], -21.3);
        assert_eq!(s(10)["haushalt"]["id"], "A");
        assert_eq!(r[11]["result"]["isError"], true);
        assert!(
            r[11]["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("dauer")
        );
        assert_eq!(r[12]["error"]["code"], -32700);
    }
}
