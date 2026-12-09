//! Normfehler-Meldungen on the full corpus: every verified defect gets a report whose HdR repair
//! compiles, executes and removes exactly the finding's broken citations (skipped without corpus).

use leanrecht_core::meldungen::{self, ENTWURF_HINWEIS, Lebenszyklus, Quellen};
use leanrecht_core::sanctions::Korpus;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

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
fn every_verified_defect_gets_a_machine_checked_repair() {
    let Some(k) = korpus() else { return };
    let q = Quellen::laden(&wurzel().join("results"), &wurzel().join("fixtures"), None).unwrap();
    let ms = meldungen::erstellen(k, &wurzel().join("data/gii"), &q, true).unwrap();
    assert_eq!(ms.len(), 18);
    assert_eq!(
        ms.iter().map(|m| m.befund_ids.len().max(1)).sum::<usize>(),
        25
    );
    for m in &ms {
        let g = m.gegenprobe.as_ref().unwrap();
        assert_eq!(g.ergebnis, "bestanden", "{}: {:?}", m.id, g.hinweise);
        assert_eq!(g.befund_verweise_behoben, g.befund_verweise, "{}", m.id);
        assert_eq!(g.neu_eingefuehrte_fehler, 0, "{}", m.id);
        assert!(!m.fundstellen.is_empty(), "{}", m.id);
        for f in &m.fundstellen {
            assert!(f.span_geprueft, "{} {}", m.id, f.stelle);
            assert_eq!(f.sha256.len(), 64);
        }
        assert!(!m.belege.is_empty() && !m.lean.is_empty(), "{}", m.id);
        let md = meldungen::markdown(m, "2026-12-09", "leanrecht test");
        assert!(md.contains(ENTWURF_HINWEIS), "{}", m.id);
        assert!(md.contains(m.ministerium.name), "{}", m.id);
        assert!(md.contains("theorem LeanRecht.Certs."), "{}", m.id);
        let erwartet = if m.id == "ao-31b-3a" {
            Lebenszyklus::ImEntwurf
        } else {
            Lebenszyklus::Offen
        };
        assert_eq!(m.status, erwartet, "{}", m.id);
    }
    let ao = ms.iter().find(|m| m.id == "ao-31b-3a").unwrap();
    assert!(ao.reparatur_quelle.contains("692/26"));
    assert!(
        ao.fundstellen[0]
            .wortlaut
            .contains("§ 50c des Geldwäschegesetzes")
    );
}

#[test]
fn a_wrong_or_ambiguous_repair_fails_the_counter_check() {
    let Some(k) = korpus() else { return };
    let ein = |kern: &str| {
        format!(
            "Artikel 1\nÄnderung der Preisangabenverordnung\n{kern}\n\nArtikel 2\nInkrafttreten\nDiese Verordnung tritt am Tag nach der Verkündung in Kraft.\n"
        )
    };
    // Wording that does not occur: the command is not executable.
    let t = ein(
        "In § 20 Nummer 1 der Preisangabenverordnung vom 12. November 2021 (BGBl. I S. 4921) wird die Angabe „oder entgegen § 99“ gestrichen.",
    );
    let g = meldungen::gegenprobe(k, &t, "Test", &[]).unwrap();
    assert_eq!(g.ergebnis, "nicht_bestanden", "{g:?}");
    assert!(g.neu_eingefuehrte_fehler > 0);
    // Wording that occurs many times in § 20: rejected as ambiguous.
    let t = ein(
        "In § 20 Nummer 1 der Preisangabenverordnung vom 12. November 2021 (BGBl. I S. 4921) wird die Angabe „Absatz 1“ durch die Angabe „Absatz 2“ ersetzt.",
    );
    let g = meldungen::gegenprobe(k, &t, "Test", &[]).unwrap();
    assert_eq!(g.ergebnis, "nicht_bestanden", "{g:?}");
    assert!(
        g.hinweise
            .iter()
            .any(|h| h.contains("erwartet: genau einmal"))
    );
}
