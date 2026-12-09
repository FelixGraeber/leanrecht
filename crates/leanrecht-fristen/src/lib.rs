//! Verifizierter Fristenkern – Rust-Spiegel von `lean/LeanRecht/Fristen`.
//!
//! * [`kalender`]: proleptisch-gregorianischer Kalender, Wochentag, Ostersonntag.
//! * [`feiertage`]: gesetzliche Feiertage aller 16 Länder samt kommunaler Zusätze.
//! * [`frist`]: §§ 187–193 BGB, § 108 AO, § 222 ZPO, § 31 VwVfG.
//! * [`sweep`]: Flächenprüfsummen, die Lean per `#guard` identisch berechnet.
//! * [`faelle`]: kanonische Grenzfälle; [`lean_gen`] erzeugt daraus `Faelle.lean`, dessen
//!   Sätze der Lean-Kern per `decide +kernel` beweist.
//! * [`quellen`], [`sha256`], [`json`]: Normtext-Abgleich mit den GII-XML-Dateien und Bericht.
//! * [`lean_pruefung`]: Satzliste, Verbotsscan und `#guard`-Konstanten der Lean-Quellen.
//!
//! Jede Funktion trägt den Namen ihres Lean-Gegenstücks im Doc-Kommentar. Natürliche Zahlen
//! werden als `u64` geführt; Lean-Subtraktion (abgeschnitten bei 0) wird als
//! `saturating_sub` in derselben Klammerung gespiegelt.

pub mod faelle;
pub mod feiertage;
pub mod frist;
pub mod json;
pub mod kalender;
pub mod lean_gen;
pub mod lean_pruefung;
pub mod quellen;
pub mod sha256;
pub mod sweep;
