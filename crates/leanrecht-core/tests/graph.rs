//! Blast-radius graph and MCP server on the full corpus (skipped without corpus).

use leanrecht_core::graph::Graph;
use leanrecht_core::mcp::Server;
use leanrecht_core::sanctions::Korpus;
use serde_json::{Value, json};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn wurzel() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn korpus() -> Option<Korpus> {
    let d = wurzel().join("data/gii");
    d.join("xml/owig_1968")
        .exists()
        .then(|| Korpus::laden(&d).unwrap())
}

#[test]
fn graph_answers_blast_radius_queries_instantly() {
    let Some(k) = korpus() else { return };
    let g = Graph::bauen(&k);
    let st = &g.statistik;
    assert!(st.verweise > 250_000, "{st:?}");
    assert!(st.verweise_gesetzesuebergreifend > 80_000, "{st:?}");
    assert!(st.eu_akte > 3_000 && st.eu_aus_fussnoten > 1_500, "{st:?}");
    assert_eq!(g.meistzitiert.len(), 200);
    assert_eq!(g.eu_meistzitiert.len(), 100);

    // OWiG § 36 (sachliche Zuständigkeit) is cited by hundreds of sanction provisions.
    let imp = g.impact("owig_1968", "§ 36");
    assert!(
        imp.erster_grad.gesetze_extern > 250,
        "{:?}",
        imp.erster_grad
    );
    assert!(imp.zitierende.iter().any(|z| z.slug == "hgb"));
    assert!(imp.zweiter_grad.normen > 0);

    // DSGVO: cited directly and, via Art. 94 Abs. 2, through the repealed Directive 95/46/EG.
    let dsgvo = g.eu_rang("32016R0679");
    assert!(dsgvo.gesetze > 150, "{}", dsgvo.gesetze);
    assert!(
        dsgvo
            .zitierende_gesetze
            .iter()
            .any(|z| z.slug == "bdsg_2018")
    );
    assert!(!dsgvo.ueber_entsprechung.is_empty());
    // Directive (EU) 2015/1535 (technical regulations notification) is named as implemented in
    // the GII notes of dozens of laws.
    assert!(g.eu_rang("32015L1535").umsetzungsgesetze.len() > 30);

    let pfad = std::env::temp_dir().join(format!("leanrecht-graph-{}.json", std::process::id()));
    g.schreiben(&pfad).unwrap();
    let t = Instant::now();
    let h = Graph::laden(&pfad).unwrap();
    let imp2 = h.impact("owig_1968", "§ 36");
    let ms = t.elapsed().as_millis();
    std::fs::remove_file(&pfad).ok();
    assert_eq!(imp2.erster_grad.normen, imp.erster_grad.normen);
    assert!(ms < 1_000, "{ms} ms");
}

#[test]
fn mcp_server_runs_all_tools_on_the_corpus() {
    let Some(k) = korpus() else { return };
    let leer = std::env::temp_dir().join(format!("leanrecht-mcp-real-{}", std::process::id()));
    std::fs::create_dir_all(&leer).unwrap();
    let s = Server::mit_korpus(k, &leer, &wurzel().join("fixtures"));
    let aufrufe = [
        ("search_law", json!({ "query": "BörsG" })),
        ("get_norm", json!({ "slug": "BörsG", "einheit": "§ 50" })),
        (
            "what_cites",
            json!({ "slug": "b_rsg_2007", "einheit": "§ 26e" }),
        ),
        (
            "eu_transposition",
            json!({ "bezeichnung": "Richtlinie 2014/65/EU" }),
        ),
        ("list_verified_bugs", json!({})),
        (
            "lint_hdr_text",
            json!({ "text": "Artikel 1\nÄnderung des Börsengesetzes\nDas Börsengesetz vom 16. Juli 2007 (BGBl. I S. 1330, 1351) wird wie folgt geändert:\n1. § 50 Absatz 2 Nummer 22 wird aufgehoben.\nArtikel 2\nInkrafttreten\nDieses Gesetz tritt am Tag nach der Verkündung in Kraft.\n" }),
        ),
    ];
    let mut eingabe = String::from(
        "{\"jsonrpc\":\"2.0\",\"id\":0,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-06-18\"}}\n{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
    );
    for (i, (name, args)) in aufrufe.iter().enumerate() {
        eingabe.push_str(&format!(
            "{}\n",
            json!({ "jsonrpc": "2.0", "id": i + 1, "method": "tools/call", "params": { "name": name, "arguments": args } })
        ));
    }
    let mut aus = Vec::new();
    s.serve(Cursor::new(eingabe), &mut aus).unwrap();
    std::fs::remove_dir_all(&leer).ok();
    let r: Vec<Value> = String::from_utf8(aus)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(r.len(), 7);
    for x in &r[1..] {
        assert_eq!(x["result"]["isError"], false, "{x:#}");
    }
    let sc = |i: usize| &r[i]["result"]["structuredContent"];
    assert_eq!(sc(1)["gesetze"][0]["slug"], "b_rsg_2007");
    assert!(sc(2)["text"].as_str().unwrap().contains("Ordnungswidrig"));
    // WpHG § 120 Abs. 8 cites BörsG § 26e.
    assert!(
        sc(3)["zitierende"]
            .as_array()
            .unwrap()
            .iter()
            .any(|z| z["slug"] == "wphg"),
        "{:#}",
        sc(3)
    );
    assert_eq!(sc(4)["celex"], "32014L0065");
    assert!(!sc(4)["ueber_entsprechung"].as_array().unwrap().is_empty());
    // Without a reports index the server falls back to the audit registry.
    assert!(sc(5)["anzahl"].as_u64().unwrap() >= 18, "{:#}", sc(5));
    assert_eq!(sc(6)["ergebnis"], "bestanden", "{:#}", sc(6));
    assert_eq!(sc(6)["anzahl"]["behoben"], 1);
}
