//! Flächenabgleich – 1:1-Spiegel von `lean/LeanRecht/Fristen/Differential.lean`.
//!
//! Gleiche Mischfunktion, gleiche Orte, gleiche Schleifenreihenfolge. Lean prüft seine Werte
//! per `#guard`; `tests/differential.rs` liest diese Konstanten aus der Lean-Datei und
//! vergleicht sie mit den hier berechneten.

use crate::feiertage::{Bundesland, Ort, ist_feiertag};
use crate::frist::{Anfrage, Dauer, FristArt, Rechtsgebiet, fristende, naechster_werktag};
use crate::kalender::{Datum, oster_tage, von_tagen, wochentag_nr, zu_tagen};

/// Mersenne-Primzahl 2^61 − 1.
pub const MODUL: u64 = 2_305_843_009_213_693_951;

/// Lean: `mische`.
pub fn mische(h: u64, v: u64) -> u64 {
    ((u128::from(h) * 1_000_003 + u128::from(v)) % u128::from(MODUL)) as u64
}

/// Lean: `pruefOrte`.
pub fn pruef_orte() -> Vec<Ort> {
    let mut orte: Vec<Ort> = Bundesland::ALLE.iter().map(|&l| Ort::nur_land(l)).collect();
    let by = Ort::nur_land(Bundesland::BY);
    orte.push(Ort {
        mariae_himmelfahrt: true,
        ..by
    });
    orte.push(Ort {
        mariae_himmelfahrt: true,
        friedensfest: true,
        ..by
    });
    orte.push(Ort {
        fronleichnam: true,
        ..Ort::nur_land(Bundesland::SN)
    });
    orte.push(Ort {
        fronleichnam: true,
        ..Ort::nur_land(Bundesland::TH)
    });
    orte
}

/// Lean: `tageBereich`.
pub fn tage_bereich(von: Datum, bis: Datum) -> std::ops::RangeInclusive<u64> {
    zu_tagen(von)..=zu_tagen(bis)
}

/// Lean: `kalenderPruefsumme`.
pub fn kalender_pruefsumme() -> u64 {
    tage_bereich(Datum::new(1990, 1, 1), Datum::new(2040, 12, 31)).fold(0, |h, z| {
        let d = von_tagen(z);
        mische(
            mische(mische(mische(h, d.jahr), d.monat), d.tag),
            wochentag_nr(z),
        )
    })
}

/// Lean: `osterPruefsumme`.
pub fn oster_pruefsumme() -> u64 {
    (1583..4100).fold(0, |h, y| mische(h, oster_tage(y)))
}

/// Lean: `feiertagPruefsumme`.
pub fn feiertag_pruefsumme() -> u64 {
    let tage = tage_bereich(Datum::new(2024, 1, 1), Datum::new(2030, 12, 31));
    pruef_orte().into_iter().fold(0, |h, o| {
        tage.clone().fold(h, |h, z| {
            let feiertag = u64::from(ist_feiertag(o, z));
            mische(mische(h, feiertag), naechster_werktag(o, z) - z)
        })
    })
}

/// Lean: `pruefDauern`.
pub const PRUEF_DAUERN: [Dauer; 6] = [
    Dauer::Tage(1),
    Dauer::Tage(14),
    Dauer::Wochen(2),
    Dauer::Monate(1),
    Dauer::Monate(3),
    Dauer::Jahre(1),
];

/// Lean: `fristPruefsumme`.
pub fn frist_pruefsumme() -> u64 {
    let anker: Vec<Datum> = tage_bereich(Datum::new(2026, 1, 1), Datum::new(2026, 12, 31))
        .map(von_tagen)
        .collect();
    pruef_orte().into_iter().fold(0, |h, o| {
        anker.iter().fold(h, |h, &d| {
            [FristArt::Ereignisfrist, FristArt::Beginnfrist]
                .into_iter()
                .fold(h, |h, art| {
                    PRUEF_DAUERN.iter().fold(h, |h, &dauer| {
                        let a = Anfrage::neu(Rechtsgebiet::Ao, art, d, dauer, o);
                        mische(mische(h, a.roh()), fristende(&a))
                    })
                })
        })
    })
}

/// Alle vier Prüfsummen mit ihrem Lean-Namen.
pub fn alle() -> [(&'static str, u64); 4] {
    [
        ("kalenderPruefsumme", kalender_pruefsumme()),
        ("osterPruefsumme", oster_pruefsumme()),
        ("feiertagPruefsumme", feiertag_pruefsumme()),
        ("fristPruefsumme", frist_pruefsumme()),
    ]
}
