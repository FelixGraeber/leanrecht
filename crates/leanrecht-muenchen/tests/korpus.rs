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
    // Erlassbehörde: nur die Regierung von Oberbayern und Landratsämter sind fremd.
    let fremd: Vec<(&str, &str)> = satzungen
        .iter()
        .filter(|s| s.erlassbehoerde.fremd)
        .map(|s| (s.nr.as_str(), s.erlassbehoerde.name.as_str()))
        .collect();
    assert!(
        fremd.contains(&("A10", "Regierung von Oberbayern")),
        "{fremd:?}"
    );
    assert!(fremd.contains(&("A18", "Landratsamt Dachau")), "{fremd:?}");
    assert!(
        fremd.contains(&("A15", "Regierung von Oberbayern")),
        "{fremd:?}"
    );
    assert_eq!(fremd.len(), 13, "{fremd:?}");
    for nr in ["225", "300", "880114", "997"] {
        let s = satzungen.iter().find(|s| s.nr == nr).unwrap();
        assert!(!s.erlassbehoerde.fremd, "{nr}: {:?}", s.erlassbehoerde);
    }
    // Titel-Fußnote „gegenstandslos“: A16 und A17 tragen einen satzungsweiten Hinweis.
    let hinweis: Vec<&str> = satzungen
        .iter()
        .filter(|s| s.titel_hinweis.is_some())
        .map(|s| s.nr.as_str())
        .collect();
    assert_eq!(hinweis, ["A16", "A17"]);
    // ZwStS: §§ 1–11 erkannt.
    let zwst = satzungen.iter().find(|s| s.nr == "997").unwrap();
    assert!(zwst.vollstaendig);
    assert!(zwst.einheiten.iter().any(|e| e.enbez == "§ 11"));
}

#[test]
fn bayerische_gesetze_vollstaendig() {
    let Some(d) = daten() else { return };
    let gesetze = bayern::laden(&d.join("bayern")).unwrap();
    assert!(
        gesetze.len() >= 36,
        "nur {} bayerische Gesetze",
        gesetze.len()
    );
    let voll = gesetze.iter().filter(|g| g.index.vollstaendig).count();
    assert!(voll >= 36, "nur {voll} vollständige bayerische Gesetze");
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
        audit_register: Some(wurzel().join("fixtures/muenchen_audit_verifiziert.json")),
    })
    .unwrap();
    let mit_bund = d.join("gii/xml").is_dir();

    assert_eq!(bericht.muenchen.geparst, 348);
    assert!(bericht.bayern.gesetze >= 36);
    assert!(bericht.bayern.vollstaendig >= 36);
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
    // Live-Audit-Regressionen (Register vom 14.12.2026).
    let befund = |id: &str| bericht.befunde.iter().find(|b| b.id == id);
    let a17 = befund("muc_A17:§ 6->by_baybo:Art. 88").expect("A17 § 6");
    assert_eq!(a17.konfidenz, Konfidenz::Niedrig);
    assert!(matches!(
        &a17.gegenbeleg,
        leanrecht_core::model::Gegenbeleg::HerausgeberHinweis(t) if t.contains("gegenstandslos")
    ));
    let a10 = befund("muc_A10:§ 5 Abs. 1 Nr. 7->by_bayfischg:Art. 78").expect("A10");
    assert_eq!(a10.erlassbehoerde.name, "Regierung von Oberbayern");
    assert_ne!(a10.konfidenz, Konfidenz::Hoch);
    let a18 = befund("muc_A18:§ 8 Abs. 2->by_baywg:Art. 74 Abs. 6").expect("A18");
    assert_eq!(a18.erlassbehoerde.name, "Landratsamt Dachau");
    assert_ne!(a18.konfidenz, Konfidenz::Hoch);
    for id in [
        "muc_0840:§ 9#erlass:krw_abfg",
        "muc_0997:§ 8#erlass:baymeldeg",
        "muc_A19:§ 4#erlass:bshg",
        "muc_0680:§ 22 Abs. 3->by_bayeug:Art. 54 Abs. 6",
        "muc_0705:§ 34 Abs. 2->by_bayeug:Art. 86 Abs. 9",
        "muc_0740:§ 2 Abs. 4->by_baygo:Art. 19 Abs. 4",
        "muc_0580:§ 5 Abs. 2->by_baykibig:Art. 23a Abs. 8",
    ] {
        let b = befund(id).unwrap_or_else(|| panic!("{id} fehlt"));
        assert_eq!(b.konfidenz, Konfidenz::Hoch, "{id}");
        assert!(b.audit.is_some(), "{id}: kein Register-Vermerk");
        assert!(b.erlassbehoerde.name == "Landeshauptstadt München", "{id}");
    }
    let a = bericht.audit.as_ref().expect("Register geladen");
    assert_eq!((a.eintraege, a.fundstellen), (19, 28));
    assert!(a.widersprueche.is_empty(), "{:?}", a.widersprueche);
    if mit_bund {
        assert!(a.fehlend.is_empty(), "{:?}", a.fehlend);
        assert_eq!(a.im_bericht, 28);
    }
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
