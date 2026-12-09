//! Proleptisch-gregorianischer Kalender – 1:1-Spiegel von `lean/LeanRecht/Fristen/Kalender.lean`.
//!
//! Lean rechnet mit `Nat`; Subtraktion schneidet dort bei 0 ab. Jede Subtraktion hier ist deshalb
//! `saturating_sub` in derselben Klammerung wie im Lean-Quelltext.

/// Kalenderdatum (Lean: `Datum`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Datum {
    pub jahr: u64,
    pub monat: u64,
    pub tag: u64,
}

impl Datum {
    pub const fn new(jahr: u64, monat: u64, tag: u64) -> Self {
        Datum { jahr, monat, tag }
    }

    /// Lean: `Datum.gueltig`.
    pub fn gueltig(self) -> bool {
        1 <= self.jahr
            && 1 <= self.monat
            && self.monat <= 12
            && 1 <= self.tag
            && self.tag <= tage_im_monat(self.jahr, self.monat)
    }

    /// ISO-8601 (`JJJJ-MM-TT`).
    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.jahr, self.monat, self.tag)
    }

    /// Deutsche Schreibweise (`TT.MM.JJJJ`).
    pub fn deutsch(self) -> String {
        format!("{:02}.{:02}.{:04}", self.tag, self.monat, self.jahr)
    }

    /// Liest `JJJJ-MM-TT`.
    pub fn parse_iso(s: &str) -> Option<Datum> {
        let mut it = s.split('-');
        let j = it.next()?.parse().ok()?;
        let m = it.next()?.parse().ok()?;
        let t = it.next()?.parse().ok()?;
        if it.next().is_some() {
            return None;
        }
        let d = Datum::new(j, m, t);
        d.gueltig().then_some(d)
    }
}

/// Lean: `schaltjahr`.
pub fn schaltjahr(y: u64) -> bool {
    (y.is_multiple_of(4) && !y.is_multiple_of(100)) || y.is_multiple_of(400)
}

/// Lean: `tageImMonat`.
pub fn tage_im_monat(y: u64, m: u64) -> u64 {
    match m {
        2 => {
            if schaltjahr(y) {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Lean: `jahresBasis` – Tage vom 1. März 0000 bis zum 1. März `y`.
pub fn jahres_basis(y: u64) -> u64 {
    (365 * y + y / 4).saturating_sub(y / 100) + y / 400
}

/// Lean: `tagImMaerzjahr`.
pub fn tag_im_maerzjahr(m: u64, t: u64) -> u64 {
    ((153 * ((m + 9) % 12) + 2) / 5 + t).saturating_sub(1)
}

/// Lean: `zuTagen` – Tag 0 ist der 1. März 0000.
pub fn zu_tagen(d: Datum) -> u64 {
    let j = if d.monat <= 2 {
        d.jahr.saturating_sub(1)
    } else {
        d.jahr
    };
    jahres_basis(j) + tag_im_maerzjahr(d.monat, d.tag)
}

/// Lean: `maerzjahr`.
pub fn maerzjahr(z: u64) -> u64 {
    let y0 = 400 * z / 146097;
    if jahres_basis(y0 + 1) <= z {
        y0 + 1
    } else if jahres_basis(y0) <= z {
        y0
    } else {
        y0.saturating_sub(1)
    }
}

/// Lean: `vonTagen`.
pub fn von_tagen(z: u64) -> Datum {
    let j = maerzjahr(z);
    let r = z.saturating_sub(jahres_basis(j));
    let mp = (5 * r + 2) / 153;
    let t = r.saturating_sub((153 * mp + 2) / 5) + 1;
    if mp < 10 {
        Datum::new(j, mp + 3, t)
    } else {
        Datum::new(j + 1, mp.saturating_sub(9), t)
    }
}

/// Lean: `julianischerTag` – 1. Januar 2000 ↦ 2451545.
pub fn julianischer_tag(z: u64) -> u64 {
    z + 1721120
}

/// Lean: `Wochentag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wochentag {
    Montag,
    Dienstag,
    Mittwoch,
    Donnerstag,
    Freitag,
    /// § 193 BGB: „Sonnabend“.
    Sonnabend,
    Sonntag,
}

impl Wochentag {
    /// Lean: `Wochentag.vonNr`.
    pub fn von_nr(n: u64) -> Wochentag {
        match n {
            0 => Wochentag::Montag,
            1 => Wochentag::Dienstag,
            2 => Wochentag::Mittwoch,
            3 => Wochentag::Donnerstag,
            4 => Wochentag::Freitag,
            5 => Wochentag::Sonnabend,
            _ => Wochentag::Sonntag,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Wochentag::Montag => "Montag",
            Wochentag::Dienstag => "Dienstag",
            Wochentag::Mittwoch => "Mittwoch",
            Wochentag::Donnerstag => "Donnerstag",
            Wochentag::Freitag => "Freitag",
            Wochentag::Sonnabend => "Sonnabend",
            Wochentag::Sonntag => "Sonntag",
        }
    }

    /// Lean-Konstruktorname.
    pub fn lean(self) -> &'static str {
        match self {
            Wochentag::Montag => "montag",
            Wochentag::Dienstag => "dienstag",
            Wochentag::Mittwoch => "mittwoch",
            Wochentag::Donnerstag => "donnerstag",
            Wochentag::Freitag => "freitag",
            Wochentag::Sonnabend => "sonnabend",
            Wochentag::Sonntag => "sonntag",
        }
    }
}

/// Lean: `wochentagNr` – 0 = Montag … 6 = Sonntag; Tag 0 war ein Mittwoch.
pub fn wochentag_nr(z: u64) -> u64 {
    (z + 2) % 7
}

/// Lean: `wochentag`.
pub fn wochentag(z: u64) -> Wochentag {
    Wochentag::von_nr(wochentag_nr(z))
}

/// Lean: `osterH`.
pub fn oster_h(y: u64) -> u64 {
    let b = y / 100;
    let g = (b.saturating_sub((b + 8) / 25) + 1) / 3;
    ((19 * (y % 19) + b).saturating_sub(b / 4).saturating_sub(g) + 15) % 30
}

/// Lean: `osterL`.
pub fn oster_l(y: u64) -> u64 {
    (32 + 2 * (y / 100 % 4) + 2 * (y % 100 / 4))
        .saturating_sub(oster_h(y))
        .saturating_sub(y % 100 % 4)
        % 7
}

/// Lean: `osterM`.
pub fn oster_m(y: u64) -> u64 {
    (y % 19 + 11 * oster_h(y) + 22 * oster_l(y)) / 451
}

/// Lean: `osterVersatz` – Tage vom 22. März bis Ostersonntag.
pub fn oster_versatz(y: u64) -> u64 {
    (oster_h(y) + oster_l(y)).saturating_sub(7 * oster_m(y))
}

/// Lean: `ostersonntag`.
pub fn ostersonntag(y: u64) -> Datum {
    let x = oster_versatz(y) + 114;
    Datum::new(y, x / 31, x % 31 + 1)
}

/// Lean: `osterTage`.
pub fn oster_tage(y: u64) -> u64 {
    zu_tagen(Datum::new(y, 3, 22)) + oster_versatz(y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bekannte_tageszahlen() {
        assert_eq!(zu_tagen(Datum::new(2000, 1, 1)), 730425);
        assert_eq!(julianischer_tag(zu_tagen(Datum::new(2000, 1, 1))), 2451545);
        assert_eq!(von_tagen(730425), Datum::new(2000, 1, 1));
        assert_eq!(
            wochentag(zu_tagen(Datum::new(2026, 12, 9))),
            Wochentag::Mittwoch
        );
        assert_eq!(wochentag(zu_tagen(Datum::new(1, 1, 1))), Wochentag::Montag);
    }

    #[test]
    fn rundlauf_ueber_vier_jahrhunderte() {
        let von = zu_tagen(Datum::new(1900, 1, 1));
        let bis = zu_tagen(Datum::new(2300, 12, 31));
        for z in von..=bis {
            let d = von_tagen(z);
            assert!(d.gueltig(), "{z} -> {d:?}");
            assert_eq!(zu_tagen(d), z);
        }
    }

    #[test]
    fn ostern_ist_sonntag() {
        for y in 1583..=9999 {
            assert_eq!(wochentag(oster_tage(y)), Wochentag::Sonntag, "{y}");
            assert!(oster_versatz(y) <= 34, "{y}");
            assert_eq!(zu_tagen(ostersonntag(y)), oster_tage(y), "{y}");
        }
    }
}
