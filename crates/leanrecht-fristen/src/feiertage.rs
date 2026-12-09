//! Gesetzliche Feiertage der 16 Länder – 1:1-Spiegel von `lean/LeanRecht/Fristen/Feiertage.lean`.

use crate::kalender::{Datum, oster_tage, von_tagen, wochentag_nr, zu_tagen};

/// Lean: `Bundesland`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Bundesland {
    BW,
    BY,
    BE,
    BB,
    HB,
    HH,
    HE,
    MV,
    NI,
    NW,
    RP,
    SL,
    SN,
    ST,
    SH,
    TH,
}

impl Bundesland {
    /// Lean: `Bundesland.alle` (gleiche Reihenfolge).
    pub const ALLE: [Bundesland; 16] = [
        Bundesland::BW,
        Bundesland::BY,
        Bundesland::BE,
        Bundesland::BB,
        Bundesland::HB,
        Bundesland::HH,
        Bundesland::HE,
        Bundesland::MV,
        Bundesland::NI,
        Bundesland::NW,
        Bundesland::RP,
        Bundesland::SL,
        Bundesland::SN,
        Bundesland::ST,
        Bundesland::SH,
        Bundesland::TH,
    ];

    pub fn kuerzel(self) -> &'static str {
        match self {
            Bundesland::BW => "BW",
            Bundesland::BY => "BY",
            Bundesland::BE => "BE",
            Bundesland::BB => "BB",
            Bundesland::HB => "HB",
            Bundesland::HH => "HH",
            Bundesland::HE => "HE",
            Bundesland::MV => "MV",
            Bundesland::NI => "NI",
            Bundesland::NW => "NW",
            Bundesland::RP => "RP",
            Bundesland::SL => "SL",
            Bundesland::SN => "SN",
            Bundesland::ST => "ST",
            Bundesland::SH => "SH",
            Bundesland::TH => "TH",
        }
    }

    /// Lean: `Bundesland.name`.
    pub fn name(self) -> &'static str {
        match self {
            Bundesland::BW => "Baden-Württemberg",
            Bundesland::BY => "Bayern",
            Bundesland::BE => "Berlin",
            Bundesland::BB => "Brandenburg",
            Bundesland::HB => "Bremen",
            Bundesland::HH => "Hamburg",
            Bundesland::HE => "Hessen",
            Bundesland::MV => "Mecklenburg-Vorpommern",
            Bundesland::NI => "Niedersachsen",
            Bundesland::NW => "Nordrhein-Westfalen",
            Bundesland::RP => "Rheinland-Pfalz",
            Bundesland::SL => "Saarland",
            Bundesland::SN => "Sachsen",
            Bundesland::ST => "Sachsen-Anhalt",
            Bundesland::SH => "Schleswig-Holstein",
            Bundesland::TH => "Thüringen",
        }
    }

    pub fn von_kuerzel(s: &str) -> Option<Bundesland> {
        Bundesland::ALLE.into_iter().find(|b| b.kuerzel() == s)
    }
}

/// Lean: `Ort` – Land plus kommunale Zusätze.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Ort {
    pub land: Bundesland,
    /// BY: Gemeinde mit überwiegend katholischer Bevölkerung (Mariä Himmelfahrt).
    pub mariae_himmelfahrt: bool,
    /// BY: Stadtgebiet Augsburg (Augsburger Hohes Friedensfest).
    pub friedensfest: bool,
    /// SN/TH: durch Landesrecht bestimmte Gemeinde mit Fronleichnam.
    pub fronleichnam: bool,
}

impl Ort {
    /// Lean: `Ort.nurLand`.
    pub const fn nur_land(land: Bundesland) -> Ort {
        Ort {
            land,
            mariae_himmelfahrt: false,
            friedensfest: false,
            fronleichnam: false,
        }
    }

    /// Lean-Ausdruck dieses Orts.
    pub fn lean(self) -> String {
        if !self.mariae_himmelfahrt && !self.friedensfest && !self.fronleichnam {
            return format!(".nurLand .{}", self.land.kuerzel());
        }
        let mut s = format!("{{ land := .{}", self.land.kuerzel());
        if self.mariae_himmelfahrt {
            s.push_str(", mariaeHimmelfahrt := true");
        }
        if self.friedensfest {
            s.push_str(", friedensfest := true");
        }
        if self.fronleichnam {
            s.push_str(", fronleichnam := true");
        }
        s.push_str(" }");
        s
    }

    /// Kurzbezeichnung für Berichte.
    pub fn bezeichnung(self) -> String {
        let mut s = self.land.kuerzel().to_string();
        if self.mariae_himmelfahrt {
            s.push_str("+Mariä Himmelfahrt (Gemeinde)");
        }
        if self.friedensfest {
            s.push_str("+Augsburg");
        }
        if self.fronleichnam {
            s.push_str("+Fronleichnam (Gemeinde)");
        }
        s
    }
}

/// Lean: `Regel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Regel {
    Fest { monat: u64, tag: u64 },
    Ostern { vor: u64, nach: u64 },
    BussUndBettag,
}

/// Lean: `Feiertag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Feiertag {
    Neujahr,
    HeiligeDreiKoenige,
    Frauentag,
    Karfreitag,
    Ostersonntag,
    Ostermontag,
    TagDerArbeit,
    TagDerBefreiung,
    ChristiHimmelfahrt,
    Pfingstsonntag,
    Pfingstmontag,
    Fronleichnam,
    Jahrestag17Juni,
    Friedensfest,
    MariaeHimmelfahrt,
    Weltkindertag,
    TagDerDeutschenEinheit,
    Reformationstag,
    Allerheiligen,
    BussUndBettag,
    ErsterWeihnachtstag,
    ZweiterWeihnachtstag,
}

impl Feiertag {
    /// Lean: `Feiertag.alle` (gleiche Reihenfolge).
    pub const ALLE: [Feiertag; 22] = [
        Feiertag::Neujahr,
        Feiertag::HeiligeDreiKoenige,
        Feiertag::Frauentag,
        Feiertag::Karfreitag,
        Feiertag::Ostersonntag,
        Feiertag::Ostermontag,
        Feiertag::TagDerArbeit,
        Feiertag::TagDerBefreiung,
        Feiertag::ChristiHimmelfahrt,
        Feiertag::Pfingstsonntag,
        Feiertag::Pfingstmontag,
        Feiertag::Fronleichnam,
        Feiertag::Jahrestag17Juni,
        Feiertag::Friedensfest,
        Feiertag::MariaeHimmelfahrt,
        Feiertag::Weltkindertag,
        Feiertag::TagDerDeutschenEinheit,
        Feiertag::Reformationstag,
        Feiertag::Allerheiligen,
        Feiertag::BussUndBettag,
        Feiertag::ErsterWeihnachtstag,
        Feiertag::ZweiterWeihnachtstag,
    ];

    /// Lean: `Feiertag.name`.
    pub fn name(self) -> &'static str {
        match self {
            Feiertag::Neujahr => "Neujahr",
            Feiertag::HeiligeDreiKoenige => "Heilige Drei Könige",
            Feiertag::Frauentag => "Internationaler Frauentag",
            Feiertag::Karfreitag => "Karfreitag",
            Feiertag::Ostersonntag => "Ostersonntag",
            Feiertag::Ostermontag => "Ostermontag",
            Feiertag::TagDerArbeit => "Tag der Arbeit",
            Feiertag::TagDerBefreiung => "Tag der Befreiung",
            Feiertag::ChristiHimmelfahrt => "Christi Himmelfahrt",
            Feiertag::Pfingstsonntag => "Pfingstsonntag",
            Feiertag::Pfingstmontag => "Pfingstmontag",
            Feiertag::Fronleichnam => "Fronleichnam",
            Feiertag::Jahrestag17Juni => "75. Jahrestag des Volksaufstands vom 17. Juni 1953",
            Feiertag::Friedensfest => "Augsburger Hohes Friedensfest",
            Feiertag::MariaeHimmelfahrt => "Mariä Himmelfahrt",
            Feiertag::Weltkindertag => "Weltkindertag",
            Feiertag::TagDerDeutschenEinheit => "Tag der Deutschen Einheit",
            Feiertag::Reformationstag => "Reformationstag",
            Feiertag::Allerheiligen => "Allerheiligen",
            Feiertag::BussUndBettag => "Buß- und Bettag",
            Feiertag::ErsterWeihnachtstag => "1. Weihnachtstag",
            Feiertag::ZweiterWeihnachtstag => "2. Weihnachtstag",
        }
    }

    /// Lean: `Feiertag.regel`.
    pub fn regel(self) -> Regel {
        use Regel::{Fest, Ostern};
        match self {
            Feiertag::Neujahr => Fest { monat: 1, tag: 1 },
            Feiertag::HeiligeDreiKoenige => Fest { monat: 1, tag: 6 },
            Feiertag::Frauentag => Fest { monat: 3, tag: 8 },
            Feiertag::Karfreitag => Ostern { vor: 2, nach: 0 },
            Feiertag::Ostersonntag => Ostern { vor: 0, nach: 0 },
            Feiertag::Ostermontag => Ostern { vor: 0, nach: 1 },
            Feiertag::TagDerArbeit => Fest { monat: 5, tag: 1 },
            Feiertag::TagDerBefreiung => Fest { monat: 5, tag: 8 },
            Feiertag::ChristiHimmelfahrt => Ostern { vor: 0, nach: 39 },
            Feiertag::Pfingstsonntag => Ostern { vor: 0, nach: 49 },
            Feiertag::Pfingstmontag => Ostern { vor: 0, nach: 50 },
            Feiertag::Fronleichnam => Ostern { vor: 0, nach: 60 },
            Feiertag::Jahrestag17Juni => Fest { monat: 6, tag: 17 },
            Feiertag::Friedensfest => Fest { monat: 8, tag: 8 },
            Feiertag::MariaeHimmelfahrt => Fest { monat: 8, tag: 15 },
            Feiertag::Weltkindertag => Fest { monat: 9, tag: 20 },
            Feiertag::TagDerDeutschenEinheit => Fest { monat: 10, tag: 3 },
            Feiertag::Reformationstag => Fest { monat: 10, tag: 31 },
            Feiertag::Allerheiligen => Fest { monat: 11, tag: 1 },
            Feiertag::BussUndBettag => Regel::BussUndBettag,
            Feiertag::ErsterWeihnachtstag => Fest { monat: 12, tag: 25 },
            Feiertag::ZweiterWeihnachtstag => Fest { monat: 12, tag: 26 },
        }
    }

    /// Lean: `Feiertag.tage`.
    pub fn tage(self, y: u64) -> u64 {
        regel_tage(self.regel(), y)
    }

    /// Lean: `Feiertag.gilt`.
    pub fn gilt(self, o: Ort, y: u64) -> bool {
        use Bundesland::*;
        let in_liste = |l: &[Bundesland]| l.contains(&o.land);
        match self {
            Feiertag::Neujahr
            | Feiertag::Karfreitag
            | Feiertag::Ostermontag
            | Feiertag::TagDerArbeit
            | Feiertag::ChristiHimmelfahrt
            | Feiertag::Pfingstmontag
            | Feiertag::ErsterWeihnachtstag
            | Feiertag::ZweiterWeihnachtstag => true,
            // § 2 FTG BB: Ostersonntag und Pfingstsonntag sind in Brandenburg gesetzliche Feiertage.
            Feiertag::Ostersonntag | Feiertag::Pfingstsonntag => o.land == BB,
            Feiertag::HeiligeDreiKoenige => in_liste(&[BW, BY, ST]),
            Feiertag::Frauentag => (o.land == BE && 2019 <= y) || (o.land == MV && 2023 <= y),
            Feiertag::TagDerBefreiung => o.land == BE && (y == 2020 || y == 2025),
            Feiertag::Jahrestag17Juni => o.land == BE && y == 2028,
            Feiertag::Fronleichnam => {
                in_liste(&[BW, BY, HE, NW, RP, SL]) || (o.fronleichnam && in_liste(&[SN, TH]))
            }
            Feiertag::Friedensfest => o.land == BY && o.friedensfest,
            Feiertag::MariaeHimmelfahrt => o.land == SL || (o.land == BY && o.mariae_himmelfahrt),
            Feiertag::Weltkindertag => o.land == TH && 2019 <= y,
            Feiertag::TagDerDeutschenEinheit => 1990 <= y,
            Feiertag::Reformationstag => {
                in_liste(&[BB, MV, SN, ST, TH])
                    || (in_liste(&[HB, HH, NI, SH]) && 2018 <= y)
                    || y == 2017
            }
            Feiertag::Allerheiligen => in_liste(&[BW, BY, NW, RP, SL]),
            Feiertag::BussUndBettag => o.land == SN || y <= 1994,
        }
    }
}

/// Lean: `bussUndBettagTage` – Mittwoch im Zeitraum 16.–22. November.
pub fn buss_und_bettag_tage(y: u64) -> u64 {
    let z = zu_tagen(Datum::new(y, 11, 22));
    z.saturating_sub((wochentag_nr(z) + 5) % 7)
}

/// Lean: `Regel.tage`.
pub fn regel_tage(r: Regel, y: u64) -> u64 {
    match r {
        Regel::Fest { monat, tag } => zu_tagen(Datum::new(y, monat, tag)),
        Regel::Ostern { vor, nach } => (oster_tage(y) + nach).saturating_sub(vor),
        Regel::BussUndBettag => buss_und_bettag_tage(y),
    }
}

/// Lean: `feiertagAm`.
pub fn feiertag_am(o: Ort, z: u64) -> Option<Feiertag> {
    let y = von_tagen(z).jahr;
    Feiertag::ALLE
        .into_iter()
        .find(|f| f.gilt(o, y) && f.tage(y) == z)
}

/// Lean: `istFeiertag`.
pub fn ist_feiertag(o: Ort, z: u64) -> bool {
    feiertag_am(o, z).is_some()
}

/// Lean: `istWochenende`.
pub fn ist_wochenende(z: u64) -> bool {
    5 <= wochentag_nr(z)
}

/// Lean: `istWerktag`.
pub fn ist_werktag(o: Ort, z: u64) -> bool {
    !ist_wochenende(z) && !ist_feiertag(o, z)
}

/// Lean: `feiertageImJahr`.
pub fn feiertage_im_jahr(o: Ort, y: u64) -> Vec<(Feiertag, Datum)> {
    Feiertag::ALLE
        .into_iter()
        .filter(|f| f.gilt(o, y))
        .map(|f| (f, von_tagen(f.tage(y))))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anzahl_2026_wie_lean() {
        let n: Vec<usize> = Bundesland::ALLE
            .iter()
            .map(|&b| feiertage_im_jahr(Ort::nur_land(b), 2026).len())
            .collect();
        assert_eq!(
            n,
            [
                12, 12, 10, 12, 10, 10, 10, 11, 10, 11, 11, 12, 11, 11, 10, 11
            ]
        );
    }

    /// Lean: `feiertage_2026_brandenburg` (§ 2 FTG BB).
    #[test]
    fn brandenburg_2026_mit_sonntagsfeiertagen() {
        let bb = feiertage_im_jahr(Ort::nur_land(Bundesland::BB), 2026);
        assert_eq!(bb.len(), 12);
        assert!(bb.contains(&(Feiertag::Ostersonntag, Datum::new(2026, 4, 5))));
        assert!(bb.contains(&(Feiertag::Pfingstsonntag, Datum::new(2026, 5, 24))));
        let be = feiertage_im_jahr(Ort::nur_land(Bundesland::BE), 2026);
        assert!(!be.iter().any(|(f, _)| *f == Feiertag::Ostersonntag));
    }

    /// Lean: `berlin_17_juni_2028`.
    #[test]
    fn berlin_17_juni_2028_einmalig() {
        let be = Ort::nur_land(Bundesland::BE);
        let z = zu_tagen(Datum::new(2028, 6, 17));
        assert_eq!(feiertag_am(be, z), Some(Feiertag::Jahrestag17Juni));
        assert_eq!(crate::kalender::wochentag(z).name(), "Sonnabend");
        assert!(!ist_feiertag(be, zu_tagen(Datum::new(2027, 6, 17))));
        assert!(!ist_feiertag(be, zu_tagen(Datum::new(2029, 6, 17))));
        assert!(!ist_feiertag(Ort::nur_land(Bundesland::BB), z));
        assert_eq!(feiertage_im_jahr(be, 2028).len(), 11);
    }

    #[test]
    fn buss_und_bettag_2026() {
        assert_eq!(
            von_tagen(buss_und_bettag_tage(2026)),
            Datum::new(2026, 11, 18)
        );
    }
}
