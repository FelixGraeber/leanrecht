//! Register der live geprüften Münchner Befunde gegen den eingecheckten Bericht
//! (`results/muenchen_report.json`) und die Lean-Zertifikate. Läuft ohne `data/`, also auch in CI.

use leanrecht_muenchen::audit::{Register, Urteil};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn wurzel() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn register() -> Register {
    Register::laden(&wurzel().join("fixtures/muenchen_audit_verifiziert.json")).unwrap()
}

fn bericht() -> Value {
    let t = std::fs::read_to_string(wurzel().join("results/muenchen_report.json")).unwrap();
    serde_json::from_str(&t).unwrap()
}

fn befunde(b: &Value) -> BTreeMap<String, &Value> {
    b["befunde"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| (x["id"].as_str().unwrap().to_string(), x))
        .collect()
}

fn fundstelle<'a>(r: &'a Register, id: &str) -> &'a leanrecht_muenchen::audit::Fundstelle {
    r.fundstellen()
        .find(|(_, f)| f.befund_id == id)
        .map(|(_, f)| f)
        .unwrap_or_else(|| panic!("{id} nicht im Register"))
}

#[test]
fn dreiundzwanzig_seiten_vierunddreissig_fundstellen() {
    let r = register();
    assert_eq!(r.eintraege.len(), 23);
    assert_eq!(r.fundstellen().count(), 34);
    let mut n: BTreeMap<Urteil, usize> = BTreeMap::new();
    for (_, f) in r.fundstellen() {
        *n.entry(f.urteil).or_default() += 1;
    }
    assert_eq!(n[&Urteil::EchterFehler], 25);
    assert_eq!(n[&Urteil::Gegenbeleg], 5);
    assert_eq!(n[&Urteil::Fehlalarm], 4);
    assert!(r.eintraege.iter().all(|e| e.live_bestaetigt));
    assert!(r.eintraege.iter().all(|e| e.live_geprueft == "2026-12-14"));
}

#[test]
fn jede_fundstelle_steht_im_bericht_mit_vermerk_und_zertifikat() {
    let r = register();
    let b = bericht();
    let nach_id = befunde(&b);
    let certs = wurzel().join("lean/LeanRecht/Muenchen/Certs");
    for (e, f) in r.fundstellen() {
        let x = nach_id
            .get(&f.befund_id)
            .unwrap_or_else(|| panic!("{} fehlt im Bericht", f.befund_id));
        assert_eq!(
            x["satzung_nr"].as_str().unwrap().trim_start_matches('0'),
            e.nr
        );
        assert_eq!(x["satzung_kurztitel"].as_str().unwrap(), e.kurztitel);
        assert_eq!(x["source_sha256"].as_str().unwrap().len(), 64);
        assert_eq!(x["audit"]["urteil"].as_str().unwrap(), f.urteil.name());
        assert_eq!(x["audit"]["live_url"].as_str().unwrap(), e.live_url);
        let modul = x["lean_modul"]
            .as_str()
            .unwrap_or_else(|| panic!("{}: kein Zertifikat", f.befund_id));
        let datei = certs.join(format!(
            "{}.lean",
            modul.trim_start_matches("LeanRecht.Muenchen.Certs.")
        ));
        let text = std::fs::read_to_string(&datei).unwrap();
        assert!(text.contains(&format!("`{}`", f.urteil.name())), "{modul}");
    }
    let a = &b["audit"];
    assert_eq!(a["im_bericht"], 34);
    assert!(a["fehlend"].as_array().unwrap().is_empty());
    assert!(a["widersprueche"].as_array().unwrap().is_empty());
}

/// 580: zwei verschiedene Urteile in derselben Satzung.
#[test]
fn nr_580_zwei_urteile_in_einer_satzung() {
    let r = register();
    let e = r.eintraege.iter().find(|e| e.nr == "580").unwrap();
    let urteile: Vec<Urteil> = e.fundstellen.iter().map(|f| f.urteil).collect();
    assert_eq!(urteile, [Urteil::Gegenbeleg, Urteil::EchterFehler]);
    assert_eq!(e.urteil, Urteil::EchterFehler);
    let notiz = e.jahrgangsnotiz.as_deref().unwrap();
    assert!(notiz.contains("Art. 34 Abs. 4 BayKiBiG"));
    assert!(notiz.contains("01.01.2025"));
    assert_eq!(
        fundstelle(&r, "muc_0580:§ 4->sgb_8:§ 58a")
            .nachfolgenorm
            .as_deref(),
        Some("§ 58 Abs. 2 SGB VIII")
    );
}

/// A17: Herausgeberhinweis in der Titel-Fußnote → Gegenbeleg, nicht mehr „Hoch“.
#[test]
fn a17_herausgeberhinweis() {
    let b = bericht();
    let x = befunde(&b)["muc_A17:§ 6->by_baybo:Art. 88"];
    assert_eq!(x["konfidenz"], "Niedrig");
    let h = x["gegenbeleg"]["HerausgeberHinweis"].as_str().unwrap();
    assert!(h.starts_with("Titel-Fußnote [1]: Die Baustaffel 9"));
    assert!(h.contains("gegenstandslos"));
    assert_eq!(
        fundstelle(&register(), "muc_A17:§ 6->by_baybo:Art. 88").urteil,
        Urteil::Fehlalarm
    );
}

/// A10/A18: fremde Erlassbehörde, ehrlich ausgewiesen und nie „Hoch“.
#[test]
fn a10_a18_fremde_erlassbehoerde() {
    let b = bericht();
    let nach_id = befunde(&b);
    for (id, behoerde) in [
        (
            "muc_A10:§ 5 Abs. 1 Nr. 7->by_bayfischg:Art. 78",
            "Regierung von Oberbayern",
        ),
        (
            "muc_A18:§ 8 Abs. 2->by_baywg:Art. 74 Abs. 6",
            "Landratsamt Dachau",
        ),
    ] {
        let x = nach_id[id];
        assert_eq!(x["erlassbehoerde"]["name"], behoerde, "{id}");
        assert_eq!(x["erlassbehoerde"]["fremd"], true, "{id}");
        assert_ne!(x["konfidenz"], "Hoch", "{id}");
    }
    assert!(
        b["top_befunde"]
            .as_array()
            .unwrap()
            .iter()
            .all(|x| x["erlassbehoerde"]["fremd"] == false)
    );
}

/// Echte Fehler bleiben „Hoch“ und tragen die vom Live-Audit benannte Nachfolgenorm.
#[test]
fn echte_fehler_mit_nachfolgenorm() {
    let r = register();
    let b = bericht();
    let nach_id = befunde(&b);
    for (id, nachfolge) in [
        ("muc_0155:§ 9 Abs. 2->waffg_2002:§ 55 Abs. 1 Nr. 25", None),
        ("muc_0840:§ 9#erlass:krw_abfg", Some("§ 69 KrWG")),
        ("muc_0997:§ 8#erlass:baymeldeg", Some("§ 17 BMG")),
        ("muc_A19:§ 4#erlass:bshg", Some("SGB XII")),
        (
            "muc_0680:§ 22 Abs. 3->by_bayeug:Art. 54 Abs. 6",
            Some("Art. 54 Abs. 5 Satz 1 BayEUG"),
        ),
        (
            "muc_0705:§ 34 Abs. 2->by_bayeug:Art. 86 Abs. 9",
            Some("Art. 88 Abs. 4 BayEUG"),
        ),
        (
            "muc_0740:§ 2 Abs. 4->by_baygo:Art. 19 Abs. 4",
            Some("Art. 19 Abs. 1 Satz 2 und Abs. 2 Satz 1 GO"),
        ),
        ("muc_0930:§ 7->by_baybo:Art. 88", Some("Art. 63 BayBO")),
        ("muc_0055:§ 5 Abs. 2->by_baystatg:Art. 10", None),
        (
            "muc_0273:§ 3 Abs. 2->by_bayabfalg:Art. 31",
            Some("Art. 27 BayAbfG"),
        ),
        (
            "muc_0606:§ 2 Abs. 3->by_bayrso:§ 26 Abs. 7",
            Some("§ 2 Abs. 7 BayRSO"),
        ),
        (
            "muc_0614:§ 2 Abs. 3->by_baygso:§ 26 Abs. 6",
            Some("§ 2 Abs. 6 BayGSO"),
        ),
    ] {
        let f = fundstelle(&r, id);
        assert_eq!(f.urteil, Urteil::EchterFehler, "{id}");
        assert_eq!(f.nachfolgenorm.as_deref(), nachfolge, "{id}");
        assert_eq!(nach_id[id]["konfidenz"], "Hoch", "{id}");
    }
    for (id, nachfolge) in [
        (
            "muc_880114:§ 4 Nr. 5->by_bayfischg:Art. 78",
            "Art. 58 BayFiG",
        ),
        (
            "muc_A18:§ 8 Abs. 2->by_baywg:Art. 74 Abs. 6",
            "Art. 32 BayWG",
        ),
    ] {
        assert_eq!(fundstelle(&r, id).nachfolgenorm.as_deref(), Some(nachfolge));
    }
}

/// 852: Ziel ist § 4 der Durchführungsverordnung zu § 72 BSHG, nicht das BSHG.
#[test]
fn nr_852_zielklarstellung() {
    let r = register();
    let e = r.eintraege.iter().find(|e| e.nr == "852").unwrap();
    let z = e.zielklarstellung.as_deref().unwrap();
    assert!(z.contains("§ 4 der Verordnung zur Durchführung des § 72 BSHG"));
    assert!(z.contains("bshg_72dv_2001"));
    assert!(
        e.belege
            .iter()
            .any(|b| b.url == "https://www.gesetze-im-internet.de/bshg_72dv_2001/__4.html")
    );
}

/// Bayerische Kürzel stammen aus der Titelzeile, nie aus der Fundstelle („GVBl. S. 82“).
#[test]
fn bayerische_bezeichnungen_ohne_fundstellen() {
    let b = bericht();
    let alle: Vec<&str> = b["blast_radius"]["bayern_gesetze"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["bezeichnung"].as_str().unwrap())
        .collect();
    assert!(
        alle.iter()
            .all(|k| !k.contains("GVBl") && !k.contains("BayRS ")),
        "{alle:?}"
    );
    for k in ["BayGO", "BayNatSchG", "BayKAG", "LStVG", "BayKiBiG"] {
        assert!(alle.contains(&k), "{k} fehlt in {alle:?}");
    }
}
