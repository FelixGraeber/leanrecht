//! Volltexttest auf den echten Korpora unter `data/` (übersprungen, wenn sie fehlen):
//! 348 Münchner Vorschriften, 36 bayerische Gesetze, optional 6 153 Bundesgesetze.

use leanrecht_core::gii::sha256_hex;
use leanrecht_core::model::{PruefStatus, Zeitbindung};
use leanrecht_muenchen::erlasse::LANDES_FORTGELTUNG;
use leanrecht_muenchen::scan::{Kategorie, Konfidenz};
use leanrecht_muenchen::{ScanOptionen, bayern, muenchen_scan, stadtrecht};
use std::path::{Path, PathBuf};

fn wurzel() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn daten() -> Option<PathBuf> {
    let d = wurzel().join("data");
    (d.join("muenchen/ortsrecht").is_dir() && d.join("bayern").is_dir()).then_some(d)
}

#[test]
fn muenchner_register_vollstaendig_geparst() {
    let Some(d) = daten() else { return };
    let (satzungen, fehler) = stadtrecht::laden(&d.join("muenchen")).unwrap();
    assert!(fehler.is_empty(), "Parserfehler: {fehler:?}");
    assert_eq!(satzungen.len(), 348);
    for s in &satzungen {
        assert!(!s.nr.is_empty(), "{}: Nr. fehlt", s.slug);
        assert!(!s.titel.is_empty(), "{}: Titel fehlt", s.slug);
        assert!(
            s.quelle_url.starts_with("https://stadt.muenchen.de/"),
            "{}: URL {}",
            s.slug,
            s.quelle_url
        );
        let roh = std::fs::read(wurzel().join(&s.source_path))
            .or_else(|_| std::fs::read(&s.source_path))
            .unwrap();
        assert_eq!(s.source_sha256, sha256_hex(&roh), "{}: SHA-256", s.slug);
        for e in &s.einheiten {
            assert!(!e.enbez.is_empty());
        }
    }
    // Unvollständig nur mit Begründung; der Rest ist ohne Lücke nummeriert.
    let unvollstaendig: Vec<_> = satzungen.iter().filter(|s| !s.vollstaendig).collect();
    assert!(
        unvollstaendig.len() <= 10,
        "{} unvollständig",
        unvollstaendig.len()
    );
    assert!(
        unvollstaendig
            .iter()
            .all(|s| s.unvollstaendig_grund.is_some())
    );
    // ZwStS: §§ 1–11 erkannt.
    let zwst = satzungen.iter().find(|s| s.nr == "997").unwrap();
    assert!(zwst.vollstaendig);
    assert!(zwst.einheiten.iter().any(|e| e.enbez == "§ 11"));
}

#[test]
fn bayerische_gesetze_vollstaendig() {
    let Some(d) = daten() else { return };
    let gesetze = bayern::laden(&d.join("bayern")).unwrap();
    assert_eq!(gesetze.len(), 36);
    assert!(gesetze.iter().all(|g| g.index.vollstaendig));
    // Art. 57 Abs. 8 BayNatSchG trägt den Fortgeltungs-Gegenbeleg wörtlich.
    for f in LANDES_FORTGELTUNG {
        let text = std::fs::read_to_string(d.join(f.datei)).unwrap();
        assert!(text.contains(f.wortlaut), "{}: Wortlaut fehlt", f.beleg);
    }
}

#[test]
fn dreistufiger_scan_auf_dem_echten_korpus() {
    let Some(d) = daten() else { return };
    let bericht = muenchen_scan(&ScanOptionen {
        muenchen_dir: d.join("muenchen"),
        bayern_dir: d.join("bayern"),
        bund_dir: d.join("gii"),
        lean_dir: None,
        max_zertifikate: 0,
    })
    .unwrap();
    let mit_bund = d.join("gii/xml").is_dir();

    assert_eq!(bericht.muenchen.geparst, 348);
    assert_eq!(bericht.bayern.gesetze, 36);
    assert_eq!(bericht.bayern.vollstaendig, 36);
    if mit_bund {
        assert!(bericht.bund.dokumente >= 6000);
    }
    assert!(
        bericht
            .zweitwohnungsteuer_wortlaut
            .iter()
            .all(|w| w.gefunden),
        "ZwStS-/BayKAG-Zitat nicht wörtlich gefunden"
    );

    for b in &bericht.befunde {
        // Nie binär, nie aus statischen Verweisen, „fehlt“ nur im vollständigen Ziel.
        assert_ne!(b.status, PruefStatus::DatenlageOffen, "{}", b.id);
        assert_eq!(b.zeitbindung, Zeitbindung::Dynamisch, "{}", b.id);
        if b.status == PruefStatus::ZielFehltInVollstaendigemDokument {
            assert!(b.ziel.as_ref().is_some_and(|z| z.vollstaendig), "{}", b.id);
        }
        // Provenienz: SHA-256, Byte-Span, Fassungsstand.
        assert_eq!(b.source_sha256.len(), 64, "{}", b.id);
        assert!(b.byte_span.0 < b.byte_span.1, "{}", b.id);
        assert!(!b.fassung_gueltig_ab.is_empty(), "{}", b.id);
    }

    let hoch: Vec<_> = bericht
        .befunde
        .iter()
        .filter(|b| b.konfidenz == Konfidenz::Hoch)
        .collect();
    assert!(hoch.len() >= 20, "nur {} Hoch-Befunde", hoch.len());
    for b in &hoch {
        let g = b.gegenprobe.as_ref().expect("Gegenprobe");
        assert!(g.fundtext_an_span, "{}: Fundtext nicht am Byte-Span", b.id);
        assert!(g.plausibel, "{}", b.id);
    }

    // § 8 Abs. 1 ZwStS nennt dynamisch das seit 2015 aufgehobene Bayerische Meldegesetz.
    assert!(bericht.befunde.iter().any(|b| b.satzung_nr == "997"
        && b.kategorie == Kategorie::AufgehobenesGesetz
        && b.status == PruefStatus::ZielAufgehoben
        && b.erlass.as_ref().is_some_and(|e| e.id == "baymeldeg")));
    // Art. 88 BayBO gibt es nicht (Nr. 930 § 7).
    assert!(bericht.befunde.iter().any(|b| b.satzung_nr == "930"
        && b.kategorie == Kategorie::LandVerweis
        && b.konfidenz == Konfidenz::Hoch));
    if mit_bund {
        // § 55 Abs. 1 Nr. 25 WaffG: § 55 Abs. 1 hat nur Nr. 1–4.
        assert!(bericht.befunde.iter().any(|b| b.satzung_nr == "155"
            && b.kategorie == Kategorie::BundBussgeld
            && b.status == PruefStatus::ZielFehltInVollstaendigemDokument));
    }
    // Nachgestellte Gesetzesnamen sind keine internen Verweise.
    assert!(!bericht.befunde.iter().any(|b| matches!(
        b.kategorie,
        Kategorie::IntraBussgeld | Kategorie::IntraVerweis
    ) && (b.zitat.contains("Waffengesetz")
        || b.zitat.contains("OWiG")
        || b.zitat.contains("Ordnungswidrigkeiten"))));
    // BayNatSchG-Altverordnungen tragen den Fortgeltungs-Gegenbeleg und sind nie Hoch.
    assert!(
        bericht
            .befunde
            .iter()
            .filter(|b| b.ziel.as_ref().is_some_and(|z| z.slug == "by_baynatschg"))
            .all(|b| b.konfidenz != Konfidenz::Hoch
                || !matches!(b.gegenbeleg, leanrecht_core::model::Gegenbeleg::Keiner))
    );
}
