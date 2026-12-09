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
    // Art. 10 (BR-Drs. 692/26 S. 68) replaces Abs. 3a: § 50c is gone, § 50a appears.
    let ziele = |n: &str| -> Vec<String> {
        s(n).ergebnisse
            .iter()
            .map(|e| e.ziel_einheit.clone())
            .collect()
    };
    assert!(ziele("ist_stand").contains(&"§ 50c".into()));
    assert!(!ziele("naiv_nur_art10").contains(&"§ 50c".into()));
    assert!(ziele("naiv_nur_art10").contains(&"§ 50a".into()));
    assert_eq!(status("atomar_art10_art19", "§ 50a "), ZielVorhanden);
    assert!(
        s("atomar_art10_art19")
            .ergebnisse
            .iter()
            .all(|e| e.status == ZielVorhanden)
    );
    let batch = s("stichtag_alle_artikel").batch.as_ref().unwrap();
    assert_eq!(batch.angewendet, vec!["Art. 10", "Art. 19"]);
    assert_eq!(
        batch.unentscheidbar,
        vec!["Art. 9", "Art. 13 Nr. 1 Buchst. b", "Art. 23 Abs. 9"]
    );
    assert_eq!(batch.nicht_wirksam, vec!["Art. 13 Nr. 2–4"]);
    let teil = s("teilimport");
    assert!(!teil.gwg_vollstaendig);
    assert!(teil.ergebnisse.iter().all(|e| e.status == DatenlageOffen));
    // Without the completeness guard a binary checker would report § 55 Abs. 3b as missing.
    assert!(teil.ohne_vollstaendigkeitsschutz.iter().any(
        |e| e.ziel.starts_with("§ 55 Abs. 3b") && e.status == ZielFehltInVollstaendigemDokument
    ));
    let lean = lauf.zertifikat.unwrap().inhalt;
    assert!(lean.contains("theorem atomar"));
    assert!(lean.contains(".replaceAbsatz \"§ 31b\""));
    assert!(lean.contains("\"§ 50a\" ∈ zieleVon (anwendeBatch stand [art10] tag)"));
    // Art. 19 Nr. 30 inserts § 50a with three paragraphs, Abs. 2 with three numbers.
    assert!(lean.contains(
        "{ enbez := \"§ 50a\", gliederungBekannt := true, absaetze := [\n        { label := \"1\" },\n        { label := \"2\", nummern := [\n          { label := \"1\" },\n          { label := \"2\" },\n          { label := \"3\" }] },\n        { label := \"3\" }]"
    ));
}

/// Astra audit (2026-12): 5 verified real defects plus the 5 reference cases must stay detected,
/// the 6 identified false positives must stay eliminated. Runs on the full corpus because
/// attribution guards depend on which other laws are loaded.
#[test]
fn astra_audit_cases_on_full_corpus() {
    use leanrecht_core::citations::extrahiere;
    use leanrecht_core::model::{Zeitbindung, ZielEbene};
    use leanrecht_core::sanctions::{Kategorie, Korpus, sanktionsabsaetze, scan};
    let Some(d) = data_dir() else { return };
    if !d.join("gii-toc.xml").exists() {
        return;
    }
    let k = Korpus::laden(&d).unwrap();
    let r = scan(&k, &mut Default::default());
    let befund = |slug: &str, einheit: &str, abs: &str, nr: &str, ziel: &str, ze: &str| {
        r.befunde.iter().find(|b| {
            let q = &b.verweis.quelle;
            q.gii_slug == slug
                && q.einheit == einheit
                && q.pfad.absatz.as_deref() == Some(abs)
                && q.pfad.nummer.as_deref() == Some(nr)
                && b.verweis.ziel_slug.as_deref() == Some(ziel)
                && b.verweis.ziel_einheit == ze
        })
    };

    // Verified real defects.
    let echt = [
        (
            "wphg",
            "§ 120",
            "8",
            "122",
            "b_rsg_2007",
            "§ 26e",
            Kategorie::ExternBezugsnormGebrochen,
        ),
        (
            "gewo",
            "§ 144",
            "2",
            "1b",
            "gewo",
            "§ 38",
            Kategorie::ErmaechtigungGebrochen,
        ),
        (
            "enefg",
            "§ 19",
            "1",
            "3",
            "enefg",
            "§ 9",
            Kategorie::IntraBezugsnormGebrochen,
        ),
        (
            "luftvg",
            "§ 58",
            "1",
            "6",
            "luftvg",
            "§ 21",
            Kategorie::IntraBezugsnormGebrochen,
        ),
        (
            "notsang",
            "§ 28",
            "1",
            "2",
            "notsang",
            "§ 30",
            Kategorie::IntraBezugsnormGebrochen,
        ),
    ];
    for (slug, e, abs, nr, ziel, ze, kat) in echt {
        let b = befund(slug, e, abs, nr, ziel, ze)
            .unwrap_or_else(|| panic!("{slug} {e} Abs. {abs} Nr. {nr} → {ze} nicht erkannt"));
        assert_eq!(b.kategorie, kat, "{}", b.id);
        assert!(b.status.ist_bruch(), "{}", b.id);
    }
    for f in &r.referenzfaelle {
        assert!(f.gefunden, "Referenzfall {} nicht gefunden", f.fall);
    }

    // False positives: KrWaffKontrG §§ 22a/22b cite "§ 59 Absatz 4 des Waffengesetzes von 1972".
    let waffg = k.get("waffg_2002").unwrap();
    assert_eq!(
        pruefe_pfad(waffg, "§ 59", &pfad(Some("4"), None)),
        PruefStatus::ZielFehltInVollstaendigemDokument,
        "ohne Fassungsbindung wäre der Verweis ein Bruch"
    );
    assert!(
        !r.befunde
            .iter()
            .any(|b| b.verweis.quelle.gii_slug == "krwaffkontrg"
                && b.verweis.ziel_slug.as_deref() == Some("waffg_2002"))
    );
    let kwkg = k.get("krwaffkontrg").unwrap();
    for e in ["§ 22a", "§ 22b"] {
        let text = &kwkg.einheit(e).unwrap().text;
        let v = extrahiere(text, Some(&k.registry), "krwaffkontrg")
            .into_iter()
            .find(|v| v.ziel_slug.as_deref() == Some("waffg_2002") && v.einheit == "§ 59")
            .unwrap_or_else(|| panic!("{e}: WaffG-Verweis nicht extrahiert"));
        assert_eq!(
            v.zeitbindung,
            Zeitbindung::Statisch("von 1972".into()),
            "{e}"
        );
    }

    // False positives: EinigVtr Anlage II → VAG § 56 (×3) and HGB § 340n → KWG § 53 are no
    // sanction Rückverweisungen (non-application rule, definitional "Geschäftsleiter im Sinne").
    let vag = k.get("vag_2016").unwrap();
    assert_eq!(
        vag.einheit("§ 56").unwrap().status,
        EinheitStatus::Weggefallen
    );
    assert!(k.get("kredwg").unwrap().einheit("§ 53").is_some());
    let kette = |b: &&leanrecht_core::sanctions::Befund| {
        matches!(
            b.kategorie,
            Kategorie::KetteRueckverweisGebrochen
                | Kategorie::KetteKlauselFehlt
                | Kategorie::KetteErmaechtigungNichtGedeckt
        )
    };
    assert!(!r.befunde.iter().filter(kette).any(|b| {
        // Covers vag_2016 § 56 (×3) and the "(2) § 331 HGB ist anzuwenden" sentence.
        b.verweis.quelle.gii_slug == "einigvtr" && b.verweis.quelle.einheit.starts_with("Anlage II")
    }));
    assert!(!r.befunde.iter().filter(kette).any(|b| {
        b.verweis.quelle.gii_slug == "hgb"
            && b.verweis.quelle.einheit == "§ 340n"
            && b.verweis.ziel_slug.as_deref() == Some("kredwg")
    }));
    let anker_ziele = |slug: &str, einheit: &str| -> Vec<String> {
        sanktionsabsaetze(k.get(slug).unwrap(), &k.registry)
            .into_iter()
            .filter(|sa| sa.einheit.enbez == einheit)
            .flat_map(|sa| sa.anker)
            .filter(|a| a.ziel_ebene == ZielEbene::ExternBund)
            .filter_map(|a| a.ziel_slug)
            .collect()
    };
    assert!(!anker_ziele("hgb", "§ 340n").contains(&"kredwg".to_string()));
    assert!(!anker_ziele("einigvtr", "Anlage II Kap III D I").contains(&"vag_2016".to_string()));
    // A genuine anchor survives: RechKredV § 38 "Ordnungswidrig im Sinne des § 340n … des HGB".
    assert!(anker_ziele("rechkredv", "§ 38").contains(&"hgb".to_string()));
}

/// Every verdict in `fixtures/audit_verifiziert.json` holds on today's corpus: verified defects
/// and Gegenbeleg cases stay reported, false alarms stay gone (or carry the curated data error).
#[test]
fn verified_audit_registry_holds_on_full_corpus() {
    use leanrecht_core::audit::{AuditRegistry, Erwartung, Urteil, erwartung_erfuellt};
    use leanrecht_core::sanctions::{Korpus, scan};
    use std::collections::BTreeMap;
    let Some(d) = data_dir() else { return };
    if !d.join("gii-toc.xml").exists() {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let reg = AuditRegistry::laden(&root.join("fixtures/audit_verifiziert.json")).unwrap();
    let k = Korpus::laden(&d).unwrap();
    let r = scan(&k, &mut Default::default());
    let gemeldet: BTreeMap<&str, _> = r.befunde.iter().map(|b| (b.id.as_str(), b)).collect();

    let mut verletzt = Vec::new();
    let mut zaehler: BTreeMap<(&str, Urteil), (usize, usize)> = BTreeMap::new();
    for e in &reg.eintraege {
        for id in &e.befund_ids {
            let g = gemeldet
                .get(id.as_str())
                .map(|b| (b.konfidenz, &b.gegenbeleg));
            let ok = erwartung_erfuellt(e.erwartung, g);
            let z = zaehler.entry((e.runde.as_str(), e.urteil)).or_default();
            z.0 += 1;
            z.1 += usize::from(ok);
            if !ok {
                verletzt.push(format!("{} [{:?}] {id}: {:?}", e.id, e.erwartung, g));
            }
        }
    }
    assert!(verletzt.is_empty(), "{verletzt:#?}");
    // Round 2 (Astra): all 16 defects detected, 3 Gegenbeleg cases handled, 13 false alarms
    // eliminated or marked as GII data error.
    assert_eq!(zaehler[&("R2", Urteil::EchterFehler)], (16, 16));
    assert_eq!(zaehler[&("R2", Urteil::Gegenbeleg)], (3, 3));
    assert_eq!(zaehler[&("R2", Urteil::Fehlalarm)], (13, 13));
    // Round 1 false alarms stay eliminated as well.
    assert_eq!(zaehler[&("R1", Urteil::Fehlalarm)], (6, 6));
    // No eliminated false alarm reappears under another category or id suffix.
    for e in reg
        .eintraege
        .iter()
        .filter(|e| e.erwartung == Erwartung::KeinBefund)
    {
        for id in &e.befund_ids {
            let stelle = id.split("->").next().unwrap();
            let ziel = id.split("->").nth(1).unwrap().split('#').next().unwrap();
            assert!(
                !r.befunde
                    .iter()
                    .any(|b| b.id.starts_with(stelle) && b.id.contains(ziel)),
                "{}: {id} wieder gemeldet",
                e.id
            );
        }
    }
}
