//! Registry of individually verified findings (`fixtures/audit_verifiziert.json`).
//!
//! The scanner never reads its own grades: verdicts here come from independent review against
//! the raw XML and official sources. The registry drives three things only: certificate
//! priority in `scan-sanctions`, the regression test that every verified finding stays
//! detected (and every false alarm stays eliminated), and the public explorer on leanrecht.de.

use crate::model::Gegenbeleg;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;

/// Verdict of the human/agent review.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Urteil {
    /// The cited unit is repealed or missing in the law as published: an editorial defect.
    EchterFehler,
    /// The reference is broken in today's wording, but a transitional rule, a promulgated
    /// correction, an editor note or a continuation order explains it.
    Gegenbeleg,
    /// The scanner was wrong (wrong edition, wrong function, GII data error).
    Fehlalarm,
}

/// What the scanner must report for the entry's `befund_ids` (checked by the regression test).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Erwartung {
    /// Reported as broken (`zielAufgehoben` / `zielFehltInVollstaendigemDokument`).
    Befund,
    /// Reported as broken and carrying a scanner-found `Gegenbeleg`.
    BefundMitGegenbeleg,
    /// Reported only with the curated GII data error attached, confidence "niedrig".
    Datenfehler,
    /// Not reported at all.
    KeinBefund,
    /// Outside the sanction scan (anchor check / ci-lint); covered by their own tests.
    Anker,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Beleg {
    pub titel: String,
    pub url: String,
    /// "amtlich" (BGBl., Drucksache, Behörde), "gii" (gesetze-im-internet.de), "sekundaer".
    pub art: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEintrag {
    pub id: String,
    pub runde: String,
    pub urteil: Urteil,
    pub erwartung: Erwartung,
    /// "WpHG § 120 Abs. 8 Nr. 122 → BörsG § 26e".
    pub fall: String,
    pub gesetz: String,
    pub befund_ids: Vec<String>,
    pub begruendung: String,
    pub belege: Vec<Beleg>,
    /// Paths relative to the repository root.
    #[serde(default)]
    pub lean_zertifikate: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditRunde {
    pub id: String,
    pub pruefer: String,
    pub datum: String,
    pub umfang: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditRegistry {
    pub schema: String,
    pub stand: String,
    pub hinweis: String,
    pub runden: Vec<AuditRunde>,
    pub eintraege: Vec<AuditEintrag>,
}

/// Whether the scanner's output for one befund id meets the registry's expectation. `gemeldet`
/// is the finding's confidence and Gegenbeleg, or `None` when the scanner does not report it.
pub fn erwartung_erfuellt(erwartung: Erwartung, gemeldet: Option<(&str, &Gegenbeleg)>) -> bool {
    match (erwartung, gemeldet) {
        (Erwartung::Anker, _) => true,
        (Erwartung::KeinBefund, g) => g.is_none(),
        (_, None) => false,
        (Erwartung::Befund, Some(_)) => true,
        (Erwartung::BefundMitGegenbeleg, Some((_, g))) => *g != Gegenbeleg::Keiner,
        (Erwartung::Datenfehler, Some((konfidenz, g))) => {
            konfidenz == "niedrig"
                && matches!(g, Gegenbeleg::HerausgeberHinweis(t) if t.starts_with("GII-Datenfehler"))
        }
    }
}

impl AuditRegistry {
    pub fn laden(pfad: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(pfad).with_context(|| format!("{}", pfad.display()))?;
        let r: Self =
            serde_json::from_str(&text).with_context(|| format!("{} parsen", pfad.display()))?;
        r.pruefen()?;
        Ok(r)
    }

    /// Structural invariants: unique ids, known rounds, evidence for every verdict, and
    /// befund ids exactly where the sanction scan is expected to speak.
    pub fn pruefen(&self) -> Result<()> {
        let runden: BTreeSet<&str> = self.runden.iter().map(|r| r.id.as_str()).collect();
        let mut ids = BTreeSet::new();
        for e in &self.eintraege {
            if !ids.insert(e.id.as_str()) {
                bail!("Audit-Eintrag {} doppelt", e.id);
            }
            if !runden.contains(e.runde.as_str()) {
                bail!("Audit-Eintrag {}: unbekannte Runde {}", e.id, e.runde);
            }
            if e.belege.is_empty() {
                bail!("Audit-Eintrag {} ohne Beleg", e.id);
            }
            if (e.erwartung == Erwartung::Anker) != e.befund_ids.is_empty() {
                bail!(
                    "Audit-Eintrag {}: befund_ids nur und immer außerhalb von „anker“",
                    e.id
                );
            }
            if let Some(b) = e.belege.iter().find(|b| !b.url.starts_with("https://")) {
                bail!("Audit-Eintrag {}: Beleg ohne https-URL: {}", e.id, b.url);
            }
        }
        Ok(())
    }

    /// Befund ids of verified defects and Gegenbeleg cases (certificate priority). Curated GII
    /// data errors and false alarms get no priority.
    pub fn gemeldete_ids(&self) -> BTreeSet<String> {
        self.eintraege
            .iter()
            .filter(|e| {
                matches!(
                    e.erwartung,
                    Erwartung::Befund | Erwartung::BefundMitGegenbeleg
                )
            })
            .flat_map(|e| e.befund_ids.iter().cloned())
            .collect()
    }

    pub fn anzahl(&self, u: Urteil) -> usize {
        self.eintraege.iter().filter(|e| e.urteil == u).count()
    }

    /// Number of individual scanner findings behind the entries with this verdict.
    pub fn befunde(&self, u: Urteil) -> usize {
        self.eintraege
            .iter()
            .filter(|e| e.urteil == u)
            .map(|e| e.befund_ids.len().max(1))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry() -> AuditRegistry {
        let pfad =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/audit_verifiziert.json");
        AuditRegistry::laden(&pfad).unwrap()
    }

    #[test]
    fn registry_is_consistent_and_complete() {
        let r = registry();
        assert_eq!(r.anzahl(Urteil::EchterFehler), 18);
        assert_eq!(r.anzahl(Urteil::Gegenbeleg), 7);
        assert_eq!(r.anzahl(Urteil::Fehlalarm), 6);
        let runde = |id: &str, u: Urteil| -> usize {
            r.eintraege
                .iter()
                .filter(|e| e.runde == id && e.urteil == u)
                .map(|e| e.befund_ids.len())
                .sum()
        };
        // Round 2 (Astra, 2026-12-09): 16 defects, 3 Gegenbeleg cases, 13 false alarms.
        assert_eq!(runde("R2", Urteil::EchterFehler), 16);
        assert_eq!(runde("R2", Urteil::Gegenbeleg), 3);
        assert_eq!(runde("R2", Urteil::Fehlalarm), 13);
        assert!(r.eintraege.iter().all(|e| {
            e.belege
                .iter()
                .any(|b| b.art == "amtlich" || b.art == "gii")
        }));
    }

    #[test]
    fn every_listed_certificate_exists_in_the_repository() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for e in registry().eintraege {
            let erwartet = !matches!(e.erwartung, Erwartung::KeinBefund | Erwartung::Datenfehler);
            assert_eq!(!e.lean_zertifikate.is_empty(), erwartet, "{}", e.id);
            for z in &e.lean_zertifikate {
                assert!(root.join(z).exists(), "{}: {z} fehlt", e.id);
            }
        }
    }

    #[test]
    fn expectations_are_checked_against_scanner_output() {
        let keiner = Gegenbeleg::Keiner;
        let hinweis = Gegenbeleg::HerausgeberHinweis("GII-Datenfehler (…)".into());
        let ueber = Gegenbeleg::Uebergangsvorschrift("§ 53".into());
        assert!(erwartung_erfuellt(
            Erwartung::Befund,
            Some(("hoch", &keiner))
        ));
        assert!(!erwartung_erfuellt(Erwartung::Befund, None));
        assert!(erwartung_erfuellt(Erwartung::KeinBefund, None));
        assert!(!erwartung_erfuellt(
            Erwartung::KeinBefund,
            Some(("mittel", &keiner))
        ));
        assert!(erwartung_erfuellt(
            Erwartung::BefundMitGegenbeleg,
            Some(("hoch", &ueber))
        ));
        assert!(!erwartung_erfuellt(
            Erwartung::BefundMitGegenbeleg,
            Some(("hoch", &keiner))
        ));
        assert!(erwartung_erfuellt(
            Erwartung::Datenfehler,
            Some(("niedrig", &hinweis))
        ));
        assert!(!erwartung_erfuellt(
            Erwartung::Datenfehler,
            Some(("hoch", &hinweis))
        ));
        assert!(!erwartung_erfuellt(
            Erwartung::Datenfehler,
            Some(("niedrig", &ueber))
        ));
        assert!(erwartung_erfuellt(Erwartung::Anker, None));
    }
}
