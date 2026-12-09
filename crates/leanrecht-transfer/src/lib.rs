//! Transferentzugsraten 2026: Rust-Spiegel der Lean-Formalisierung `LeanRecht.Transfer`
//! (`lean/LeanRecht/Transfer.lean`).
//!
//! * [`gesetz`]: Rechtsparameter 2026 mit Belegstellen in der GII-XML, Annahmeparameter.
//! * [`modell`]: Haushaltsrechnung in Cent, 1:1 wie in Lean.
//! * [`kurve`]: 10-€-Gitter, Grenzbelastung, Fallen (Drawdown-Episoden) und Gegenproben.
//! * [`lean`]: Lean-Gittertabellen und die Theorem-Aussagen, die `Transfer.lean` tragen muss.
//! * [`belege`]: SHA-256 und Textstellenprüfung gegen die XML.
//! * [`json`]: exakter JSON-Export.
pub mod belege;
pub mod gesetz;
pub mod json;
pub mod kurve;
pub mod lean;
pub mod modell;
