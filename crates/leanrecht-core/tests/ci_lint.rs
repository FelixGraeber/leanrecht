//! `ci-lint` on the full corpus: BR-Drs. 692/26 (scenario 1) and the synthetic repeal of
//! OWiG § 36 (scenario 2, reverse blast radius).

use leanrecht_core::cilint::{self, Richtung, schluessel};
use leanrecht_core::hdr::VERKUENDUNG;
use leanrecht_core::model::{EinheitStatus, PruefStatus, Zeitbindung, ZielEbene};
use leanrecht_core::patch::Inkrafttreten;
use leanrecht_core::sanctions::Korpus;
use regex::Regex;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Instant;

fn wurzel() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn korpus() -> Option<&'static Korpus> {
    static K: OnceLock<Option<Korpus>> = OnceLock::new();
    K.get_or_init(|| {
        let d = wurzel().join("data/gii");
        d.join("xml/ao_1977")
            .exists()
            .then(|| Korpus::laden(&d).unwrap())
    })
    .as_ref()
}

#[test]
fn scenario_1_br_drs_692_26_repairs_ao_31b_and_adds_nothing() {
    let Some(k) = korpus() else { return };
    for datei in [
        "fixtures/br_drs_692_26_hdr.txt",
        "fixtures/br_drs_692_26.json",
    ] {
        let t = Instant::now();
        let (g, info) = cilint::entwurf_laden(&wurzel().join(datei), &k.registry).unwrap();
        let lauf = cilint::lint(k, g, info, true);
        let dauer = t.elapsed();
        let b = &lauf.bericht;
        assert_eq!(b.korpus_dokumente, 6153);
        // Regression guard only (tests share the CPU); the CLI run is the timing evidence.
        assert!(dauer.as_secs() < 10, "{datei}: {dauer:?}");

        // The JSON fixture also models Art. 13 Nr. 2–4 (1. Januar 2028) without commands.
        assert_eq!(b.stichtage[0].stichtag, VERKUENDUNG, "{datei}");
        assert!(
            b.stichtage[1..]
                .iter()
                .all(|s| s.befehle == 0 && s.neu == 0 && s.behoben == 0),
            "{datei}"
        );
        assert_eq!(
            b.stichtage[0].geaenderte_einheiten,
            vec!["AO 1977 § 31b", "GwG 2017 § 50a"]
        );

        assert_eq!(b.behobene_bestandsfehler.len(), 1, "{datei}");
        let f = &b.behobene_bestandsfehler[0];
        assert_eq!(f.quelle, "AO 1977 § 31b Abs. 3a");
        assert_eq!(f.ziel_slug.as_deref(), Some("gwg_2017"));
        assert!(f.ziel.starts_with("§ 50c "), "{}", f.ziel);
        assert_eq!(
            f.status_vorher,
            Some(PruefStatus::ZielFehltInVollstaendigemDokument)
        );
        assert_eq!(f.status_nachher, None);
        assert_eq!(f.ursache, vec!["Art. 10".to_string()]);
        assert!(
            f.hinweis
                .contains("§ 50a Geldwäschegesetzes (ZielVorhanden)"),
            "{}",
            f.hinweis
        );

        assert!(
            b.neu_eingefuehrte_fehler.is_empty(),
            "{:?}",
            b.neu_eingefuehrte_fehler
        );
        let offen: Vec<(&str, &str, Vec<String>)> = b
            .unentscheidbar
            .iter()
            .map(|u| (u.bezeichnung.as_str(), u.art, u.betrifft.clone()))
            .collect();
        assert_eq!(
            offen,
            vec![
                (
                    "Art. 26 Abs. 3",
                    "ereignisabhaengig",
                    vec!["Art. 13 Nr. 1 Buchst. b".to_string()]
                ),
                (
                    "Art. 26 Abs. 5",
                    "ereignisabhaengig",
                    vec!["Art. 23 Abs. 9".to_string()]
                ),
                (
                    "Art. 26 Abs. 6",
                    "ereignisabhaengig",
                    vec!["Art. 9".to_string()]
                ),
            ]
        );
        assert_eq!(b.zusammenfassung.ergebnis, "bestanden");
    }
}

/// Art. 10 alone would cite GwG § 50a before Art. 19 inserts it: only the Stichtag bundle is clean.
#[test]
fn scenario_1_without_stichtag_bundling_reports_a_transient_error() {
    let Some(k) = korpus() else { return };
    let (mut g, info) = cilint::entwurf_laden(
        &wurzel().join("fixtures/br_drs_692_26_hdr.txt"),
        &k.registry,
    )
    .unwrap();
    let art19 = g
        .artikel
        .iter_mut()
        .find(|a| a.bezeichnung == "Art. 19")
        .unwrap();
    art19.inkrafttreten = Inkrafttreten::Stichtag("1. Januar 2027".into());
    let b = cilint::lint(k, g, info, true).bericht;
    let tage: Vec<(&str, usize, usize)> = b
        .stichtage
        .iter()
        .map(|s| (s.stichtag.as_str(), s.neu, s.behoben))
        .collect();
    assert_eq!(tage, vec![(VERKUENDUNG, 1, 1), ("1. Januar 2027", 0, 1)]);
    let f = &b.neu_eingefuehrte_fehler[0];
    assert_eq!(
        (f.richtung, f.quelle.as_str()),
        (Richtung::Vorwaerts, "AO 1977 § 31b Abs. 3a")
    );
    assert!(f.ziel.starts_with("§ 50a "), "{}", f.ziel);
    assert_eq!(
        f.status_nachher,
        Some(PruefStatus::ZielFehltInVollstaendigemDokument)
    );
    assert!(b.behobene_bestandsfehler[1].ziel.starts_with("§ 50a "));
}

/// Scenario 2: every unchanged statute citing OWiG § 36 is flagged, the prefilter loses nothing,
/// and a plain-text search finds no citing unit the index missed.
#[test]
fn scenario_2_reverse_blast_radius_is_complete() {
    let Some(k) = korpus() else { return };
    let pfad = wurzel().join("fixtures/ci_synthetisch_owig36_hdr.txt");
    let (g, info) = cilint::entwurf_laden(&pfad, &k.registry).unwrap();
    assert!(g.titel.as_deref().unwrap().contains("kein amtlicher Text"));
    assert!(g.hinweis.contains("SYNTHETISCH"));

    let mit = cilint::lint(k, g.clone(), info.clone(), true);
    let ohne = cilint::lint(k, g, info, false);
    let schluessel_von = |l: &cilint::CiLauf| -> BTreeSet<_> {
        l.bericht
            .neu_eingefuehrte_fehler
            .iter()
            .map(|f| f.schluessel.clone().unwrap())
            .collect()
    };
    let flagged = schluessel_von(&mit);
    assert_eq!(flagged, schluessel_von(&ohne), "Vorfilter verliert Befunde");
    assert_eq!(mit.rueck.len(), ohne.rueck.len());
    assert!(
        mit.bericht.rueckwaertsindex.einheiten_gescannt * 50
            < ohne.bericht.rueckwaertsindex.einheiten_gescannt
    );

    // Every indexed citation of § 36 from an unchanged unit: dynamic federal ones break, the rest
    // stay open (static or unknown time binding), none is silently dropped.
    let auf36: Vec<_> = mit
        .rueck
        .iter()
        .filter(|v| {
            v.ziel_einheit == "§ 36"
                && !(v.quelle.gii_slug == "owig_1968" && v.quelle.einheit == "§ 36")
        })
        .collect();
    let batch = &mit.batches[0];
    let mut dynamisch = BTreeSet::new();
    let mut offen_gesetze = BTreeSet::new();
    for v in &auf36 {
        let nachher = batch.nachher.status(v);
        let bund = matches!(v.ziel_ebene, ZielEbene::Intern | ZielEbene::ExternBund);
        if v.zeitbindung == Zeitbindung::Dynamisch && bund {
            assert_eq!(
                nachher,
                PruefStatus::ZielAufgehoben,
                "{}",
                v.quelle.anzeige()
            );
            dynamisch.insert(schluessel(v));
        } else {
            assert_eq!(
                nachher,
                PruefStatus::DatenlageOffen,
                "{}",
                v.quelle.anzeige()
            );
            offen_gesetze.insert(v.quelle.gii_slug.clone());
        }
    }
    assert_eq!(flagged, dynamisch);
    let gesetze: BTreeSet<&str> = mit
        .bericht
        .neu_eingefuehrte_fehler
        .iter()
        .map(|f| f.quelle_slug.as_str())
        .collect();
    assert_eq!((auf36.len(), flagged.len(), gesetze.len()), (320, 297, 254));
    assert!(
        mit.bericht
            .neu_eingefuehrte_fehler
            .iter()
            .all(|f| f.richtung == Richtung::Rueckwaerts
                && f.status_vorher == Some(PruefStatus::ZielVorhanden)
                && f.ursache == ["Art. 1"])
    );

    // Independent of the extractor: a plain regex over all unit texts.
    let re = Regex::new(r"§\s*36\b[^§]{0,160}?(?:des Gesetzes über Ordnungswidrigkeiten|\bOWiG\b)")
        .unwrap();
    let quellen: BTreeSet<(&str, &str)> = auf36
        .iter()
        .map(|v| (v.quelle.gii_slug.as_str(), v.quelle.einheit.as_str()))
        .collect();
    let mut treffer = 0;
    let mut fehlend = Vec::new();
    for d in &k.dokumente {
        for e in d
            .einheiten
            .iter()
            .filter(|e| e.status == EinheitStatus::Aktiv)
        {
            if (d.gii_slug == "owig_1968" && e.enbez == "§ 36") || !re.is_match(&e.text) {
                continue;
            }
            treffer += 1;
            if !quellen.contains(&(d.gii_slug.as_str(), e.enbez.as_str())) {
                fehlend.push(format!(
                    "{} {}: {}",
                    d.jurabk,
                    e.enbez,
                    re.find(&e.text).unwrap().as_str()
                ));
            }
        }
    }
    assert!(
        fehlend.is_empty(),
        "Textfunde ohne Indexeintrag: {fehlend:#?}"
    );
    assert!(treffer >= 250, "{treffer}");
    eprintln!(
        "Szenario 2: {} Verweise auf § 36 OWiG, {} gebrochen in {} Gesetzen, {} offen in {} Gesetzen, {} Regex-Treffer",
        auf36.len(),
        flagged.len(),
        gesetze.len(),
        auf36.len() - flagged.len(),
        offen_gesetze.len(),
        treffer
    );
}
