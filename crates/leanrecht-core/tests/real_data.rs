//! Checks against the real GII files in `data/gii` (skipped when the corpus is absent).

use leanrecht_core::gii::load_slug;
use leanrecht_core::model::{EinheitStatus, Pfad, PruefStatus, pruefe_pfad};
use std::path::{Path, PathBuf};

fn data_dir() -> Option<PathBuf> {
    let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/gii");
    d.join("xml/ao_1977").exists().then_some(d)
}

fn pfad(a: Option<&str>, n: Option<&str>) -> Pfad {
    Pfad {
        absatz: a.map(Into::into),
        nummer: n.map(Into::into),
        ..Pfad::default()
    }
}

#[test]
fn reference_targets_have_expected_structure() {
    let Some(d) = data_dir() else {
        eprintln!("data/gii fehlt – übersprungen");
        return;
    };
    let awaffv = load_slug(&d, "awaffv").unwrap();
    assert!(awaffv.vollstaendig);
    assert_eq!(
        awaffv.einheit("§ 12").unwrap().status,
        EinheitStatus::Weggefallen
    );
    let p34 = awaffv.einheit("§ 34").unwrap();
    assert!(p34.gliederung_bekannt);
    assert_eq!(p34.gliederung.len(), 1);
    assert_eq!(p34.gliederung[0].nummern.len(), 25);

    let tsn = load_slug(&d, "tierschnutztv").unwrap();
    let p35 = tsn.einheit("§ 35").unwrap();
    assert_eq!(p35.absaetze, vec!["1", "2", "3", "4", "5"]);
    assert!(p35.gliederung_bekannt);
    assert_eq!(
        pruefe_pfad(&tsn, "§ 35", &pfad(Some("7"), None)),
        PruefStatus::ZielFehltInVollstaendigemDokument
    );
    let p44 = tsn.einheit("§ 44").unwrap();
    assert!(p44.gliederung[0].nummern.iter().any(|n| n.label == "44b"));

    let weinv = load_slug(&d, "weinv_1995").unwrap();
    assert_eq!(
        weinv.einheit("§ 47").unwrap().status,
        EinheitStatus::Weggefallen
    );
    let energiestv = load_slug(&d, "energiestv").unwrap();
    assert_eq!(
        energiestv.einheit("§ 101").unwrap().status,
        EinheitStatus::Weggefallen
    );

    let gwg = load_slug(&d, "gwg_2017").unwrap();
    assert!(gwg.vollstaendig);
    assert_eq!(
        pruefe_pfad(&gwg, "§ 50c", &Pfad::default()),
        PruefStatus::ZielFehltInVollstaendigemDokument
    );
    assert_eq!(
        pruefe_pfad(&gwg, "§ 55", &pfad(Some("3b"), None)),
        PruefStatus::ZielVorhanden
    );
    let ao = load_slug(&d, "ao_1977").unwrap();
    assert!(
        ao.einheit("§ 31b")
            .unwrap()
            .absaetze
            .contains(&"3a".to_string())
    );
}

#[test]
fn reference_cases_are_detected_on_real_laws() {
    use leanrecht_core::sanctions::{Kategorie, korpus_aus_slugs, scan};
    let Some(d) = data_dir() else { return };
    let slugs = [
        "ao_1977",
        "gwg_2017",
        "awaffv",
        "waffg_2002",
        "tierschnutztv",
        "tierschg",
        "weinv_1995",
        "weing_1994",
        "energiestv",
        "energiestg",
    ];
    let k = korpus_aus_slugs(&d, &slugs).unwrap();
    let mut dauer = Default::default();
    let r = scan(&k, &mut dauer);
    for b in &r.befunde {
        eprintln!(
            "{:?} [{}] {} | {} | gb={:?}",
            b.kategorie, b.konfidenz, b.titel, b.ziel_detail, b.gegenbeleg
        );
    }
    eprintln!("{:#?}", r.statistik);
    for f in &r.referenzfaelle[..4] {
        assert!(f.gefunden, "{} nicht gefunden", f.fall);
    }
    let awaffv = r
        .befunde
        .iter()
        .find(|b| b.verweis.quelle.anzeige() == "AWaffV § 34 Nr. 11")
        .unwrap();
    assert_eq!(awaffv.kategorie, Kategorie::IntraBezugsnormGebrochen);
    assert_eq!(awaffv.status, PruefStatus::ZielAufgehoben);
    let kette = awaffv.kette.as_ref().expect("AWaffV → WaffG-Kette");
    assert_eq!(kette.gesetz_slug, "waffg_2002");
    assert_eq!(kette.anker_status, PruefStatus::ZielVorhanden);
    assert!(kette.klausel.is_some());
}

#[test]
fn anchor_ao_31b_gwg_50c_four_states() {
    use leanrecht_core::anchor;
    use leanrecht_core::model::PruefStatus::*;
    let Some(dir) = data_dir() else { return };
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let lauf = anchor::pruefen(
        &dir,
        &anchor::standard_fixture(&repo),
        &std::env::temp_dir(),
    )
    .unwrap();
    let s = |n: &str| lauf.bericht.szenarien.iter().find(|s| s.name == n).unwrap();
    let status = |n: &str, ziel: &str| {
        s(n).ergebnisse
            .iter()
            .find(|e| e.ziel.starts_with(ziel))
            .map(|e| e.status)
            .unwrap()
    };
    assert_eq!(
        status("ist_stand", "§ 50c "),
        ZielFehltInVollstaendigemDokument
    );
    assert_eq!(status("ist_stand", "§ 55 Abs. 3b"), ZielVorhanden);
    assert_eq!(
        status("naiv_nur_art10", "§ 50a "),
        ZielFehltInVollstaendigemDokument
    );
    assert_eq!(status("atomar_art10_art19_art26", "§ 50a "), ZielVorhanden);
    let batch = s("atomar_art10_art19_art26").batch.as_ref().unwrap();
    assert_eq!(batch.angewendet, vec!["Art. 10", "Art. 19"]);
    assert_eq!(batch.unentscheidbar, vec!["Art. 26"]);
    let teil = s("teilimport");
    assert!(!teil.gwg_vollstaendig);
    assert!(teil.ergebnisse.iter().all(|e| e.status == DatenlageOffen));
    // Without the completeness guard a binary checker would report § 55 Abs. 3b as missing.
    assert!(teil.ohne_vollstaendigkeitsschutz.iter().any(
        |e| e.ziel.starts_with("§ 55 Abs. 3b") && e.status == ZielFehltInVollstaendigemDokument
    ));
    assert!(lauf.zertifikat.unwrap().inhalt.contains("theorem atomar"));
}
