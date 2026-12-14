//! Register der live geprüften Münchner Befunde (`fixtures/muenchen_audit_verifiziert.json`).
//!
//! Der Scanner stuft nach Textbelegen ein; das Register hält das juristische Urteil eines
//! unabhängigen Live-Audits fest (echter Fehler, Gegenbeleg, Fehlalarm) — je Fundstelle, mit
//! Live-URL, Nachfolgenorm und Belegen. [`Register::abgleichen`] prüft, dass jede Fundstelle im
//! Bericht existiert und dass Scanner und Register sich nicht widersprechen, wo der Scanner das
//! Urteil selbst erkennen kann (Herausgeberhinweis, fremde Erlassbehörde).

use crate::scan::{Befund, Konfidenz};
use anyhow::{Context, Result, bail};
use leanrecht_core::model::Gegenbeleg;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub const SCHEMA: &str = "leanrecht.muenchen.audit/1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Urteil {
    EchterFehler,
    Gegenbeleg,
    Fehlalarm,
}

impl Urteil {
    pub fn name(self) -> &'static str {
        match self {
            Self::EchterFehler => "echter_fehler",
            Self::Gegenbeleg => "gegenbeleg",
            Self::Fehlalarm => "fehlalarm",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Runde {
    pub id: String,
    pub pruefer: String,
    pub datum: String,
    pub umfang: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Beleg {
    pub titel: String,
    pub url: String,
    pub art: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fundstelle {
    pub befund_id: String,
    pub stelle: String,
    pub zitiert: String,
    pub urteil: Urteil,
    pub nachfolgenorm: Option<String>,
    pub begruendung: String,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Meldestatus {
    #[default]
    Bestaetigt,
    Gemeldet,
    ImStadtrat,
    Behoben,
}

impl Meldestatus {
    pub fn name(self) -> &'static str {
        match self {
            Self::Bestaetigt => "bestaetigt",
            Self::Gemeldet => "gemeldet",
            Self::ImStadtrat => "im_stadtrat",
            Self::Behoben => "behoben",
        }
    }

    pub fn anzeige(self) -> &'static str {
        match self {
            Self::Bestaetigt => "Bestätigt",
            Self::Gemeldet => "An Stadt gemeldet",
            Self::ImStadtrat => "Im Stadtrat",
            Self::Behoben => "Im MüABl. behoben",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Eintrag {
    pub nr: String,
    pub kurztitel: String,
    pub live_url: String,
    pub live_geprueft: String,
    pub live_bestaetigt: bool,
    /// Schwerstes Einzelurteil der Seite (echter Fehler vor Gegenbeleg vor Fehlalarm).
    pub urteil: Urteil,
    /// Fix-Tracker-Status (nur für Seiten mit `urteil == EchterFehler` relevant).
    #[serde(default)]
    pub meldestatus: Meldestatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meldestatus_datum: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meldestatus_beleg: Option<String>,
    pub kern: String,
    pub erlassbehoerde: Option<String>,
    pub jahrgangsnotiz: Option<String>,
    pub zielklarstellung: Option<String>,
    pub fundstellen: Vec<Fundstelle>,
    pub belege: Vec<Beleg>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Register {
    pub schema: String,
    pub stand: String,
    pub hinweis: String,
    pub runden: Vec<Runde>,
    pub eintraege: Vec<Eintrag>,
}

/// Das Register-Urteil, wie es an einem Befund im Bericht hängt.
#[derive(Debug, Clone, Serialize)]
pub struct Vermerk {
    pub urteil: Urteil,
    pub runde: String,
    pub live_url: String,
    pub live_geprueft: String,
    pub nachfolgenorm: Option<String>,
    pub begruendung: String,
}

/// Zusammenfassung des Abgleichs für den Bericht.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Abgleich {
    pub eintraege: usize,
    pub fundstellen: usize,
    pub im_bericht: usize,
    pub nach_urteil: BTreeMap<String, usize>,
    pub fehlend: Vec<String>,
    pub widersprueche: Vec<String>,
}

impl Register {
    pub fn laden(pfad: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(pfad).with_context(|| format!("{}", pfad.display()))?;
        let r: Register =
            serde_json::from_str(&text).with_context(|| format!("{}", pfad.display()))?;
        r.pruefen()?;
        Ok(r)
    }

    /// Innere Konsistenz: Schema, eindeutige Befund-IDs, Seitenurteil = schwerstes Einzelurteil,
    /// Live-URL auf stadt.muenchen.de mit Versionsangabe.
    pub fn pruefen(&self) -> Result<()> {
        if self.schema != SCHEMA {
            bail!("Schema {} statt {SCHEMA}", self.schema);
        }
        let mut ids = BTreeSet::new();
        for e in &self.eintraege {
            let prefix = format!(
                "https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/{}/version",
                e.nr
            );
            if !e.live_url.starts_with(&prefix) {
                bail!("Nr. {}: Live-URL {} nicht amtlich", e.nr, e.live_url);
            }
            let schwerstes = e.fundstellen.iter().map(|f| f.urteil).min();
            if schwerstes != Some(e.urteil) {
                bail!("Nr. {}: Seitenurteil ≠ schwerstes Einzelurteil", e.nr);
            }
            if e.urteil != Urteil::EchterFehler && e.meldestatus != Meldestatus::Bestaetigt {
                bail!(
                    "Nr. {}: Meldestatus {} nur für echte Fehler zulässig",
                    e.nr,
                    e.meldestatus.name()
                );
            }
            for f in &e.fundstellen {
                if !ids.insert(f.befund_id.as_str()) {
                    bail!("Befund {} doppelt im Register", f.befund_id);
                }
            }
        }
        Ok(())
    }

    pub fn fundstellen(&self) -> impl Iterator<Item = (&Eintrag, &Fundstelle)> {
        self.eintraege
            .iter()
            .flat_map(|e| e.fundstellen.iter().map(move |f| (e, f)))
    }

    pub fn vermerk(&self, befund_id: &str) -> Option<Vermerk> {
        let runde = self.runden.last().map(|r| r.id.clone()).unwrap_or_default();
        self.fundstellen()
            .find(|(_, f)| f.befund_id == befund_id)
            .map(|(e, f)| Vermerk {
                urteil: f.urteil,
                runde,
                live_url: e.live_url.clone(),
                live_geprueft: e.live_geprueft.clone(),
                nachfolgenorm: f.nachfolgenorm.clone(),
                begruendung: f.begruendung.clone(),
            })
    }

    /// Abgleich mit dem Scan: jede Fundstelle muss als Befund existieren. Widerspruch heißt:
    /// das Register nennt eine fremde Erlassbehörde, die der Scanner nicht erkennt, oder einen
    /// Fehlalarm, den der Scanner weiter als „Hoch“ führt.
    pub fn abgleichen(&self, befunde: &[Befund]) -> Abgleich {
        let nach_id: BTreeMap<&str, &Befund> = befunde.iter().map(|b| (b.id.as_str(), b)).collect();
        let mut a = Abgleich {
            eintraege: self.eintraege.len(),
            ..Default::default()
        };
        for (e, f) in self.fundstellen() {
            a.fundstellen += 1;
            *a.nach_urteil.entry(f.urteil.name().into()).or_default() += 1;
            let Some(b) = nach_id.get(f.befund_id.as_str()) else {
                a.fehlend.push(f.befund_id.clone());
                continue;
            };
            a.im_bericht += 1;
            if b.satzung_nr.trim_start_matches('0') != e.nr {
                a.widersprueche
                    .push(format!("{}: Satzung {}", f.befund_id, b.satzung_nr));
            }
            if let Some(behoerde) = &e.erlassbehoerde
                && (!b.erlassbehoerde.fremd || &b.erlassbehoerde.name != behoerde)
            {
                a.widersprueche.push(format!(
                    "{}: Erlassbehörde {} statt {behoerde}",
                    f.befund_id, b.erlassbehoerde.name
                ));
            }
            if f.urteil == Urteil::Fehlalarm && b.konfidenz == Konfidenz::Hoch {
                a.widersprueche
                    .push(format!("{}: Fehlalarm, Scanner sagt Hoch", f.befund_id));
            }
            if f.urteil == Urteil::Fehlalarm
                && e.erlassbehoerde.is_none()
                && matches!(b.gegenbeleg, Gegenbeleg::Keiner)
            {
                a.widersprueche
                    .push(format!("{}: Fehlalarm ohne Gegenbeleg", f.befund_id));
            }
        }
        a
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urteile_ordnen_nach_schwere() {
        assert!(Urteil::EchterFehler < Urteil::Gegenbeleg);
        assert!(Urteil::Gegenbeleg < Urteil::Fehlalarm);
        assert_eq!(
            serde_json::to_string(&Urteil::EchterFehler).unwrap(),
            "\"echter_fehler\""
        );
        assert_eq!(Meldestatus::default(), Meldestatus::Bestaetigt);
        assert_eq!(Meldestatus::ImStadtrat.anzeige(), "Im Stadtrat");
        assert_eq!(Meldestatus::Behoben.anzeige(), "Im MüABl. behoben");
    }
}
