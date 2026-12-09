//! Kanonische Grenzfälle mit von Hand hergeleiteten Sollwerten.
//!
//! Jeder Fall wird dreifach geprüft:
//! 1. `tests/differential.rs`: Rust-Implementierung = Sollwert.
//! 2. `lean/LeanRecht/Fristen/Faelle.lean` (aus dieser Tabelle erzeugt): Lean-Kern = Sollwert,
//!    bewiesen per `decide +kernel`.
//! 3. Der Test prüft, dass die eingecheckte `Faelle.lean` exakt dieser Tabelle entspricht.
//!
//! Die Sollwerte stammen nicht aus der Implementierung, sondern aus der Normanwendung
//! (Wochentage und Feiertagsdaten unabhängig nachgerechnet).

use crate::feiertage::{Bundesland, Ort};
use crate::frist::{Anfrage, Dauer, FristArt, Rechtsgebiet};
use crate::kalender::Datum;

/// Was ein Fall prüft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pruefung {
    /// Rohes Fristende (§§ 187, 188 BGB) und Fristende nach der Werktagsregel.
    Frist {
        anfrage: Anfrage,
        roh: Datum,
        ende: Datum,
    },
    /// Bekanntgabefiktion § 122 Abs. 2 Nr. 1 AO mit § 108 Abs. 3 AO und anschließende
    /// Einspruchsfrist § 355 Abs. 1 AO (ein Monat, Ereignisfrist).
    Bekanntgabe {
        ort: Ort,
        aufgabe: Datum,
        bekanntgabe: Datum,
        einspruch_ende: Datum,
    },
}

/// Ein Grenzfall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fall {
    /// Stabiler Bezeichner, zugleich Lean-Satzname `fall_<id>`.
    pub id: &'static str,
    pub gruppe: &'static str,
    pub titel: &'static str,
    pub normen: &'static str,
    pub pruefung: Pruefung,
}

const fn d(jahr: u64, monat: u64, tag: u64) -> Datum {
    Datum::new(jahr, monat, tag)
}

const fn land(l: Bundesland) -> Ort {
    Ort::nur_land(l)
}

const BE: Ort = land(Bundesland::BE);
const BY: Ort = land(Bundesland::BY);
const SN: Ort = land(Bundesland::SN);

const fn anfrage(
    gebiet: Rechtsgebiet,
    art: FristArt,
    anker: Datum,
    dauer: Dauer,
    ort: Ort,
) -> Anfrage {
    Anfrage::neu(gebiet, art, anker, dauer, ort)
}

use Dauer::{Jahre, Monate, Tage, Wochen};
use FristArt::{Beginnfrist as BEGINN, Ereignisfrist as EREIGNIS};
use Rechtsgebiet::{Ao as AO, Bgb as BGB, VwVfG as VWVFG, Zpo as ZPO};

const fn frist(
    id: &'static str,
    gruppe: &'static str,
    titel: &'static str,
    normen: &'static str,
    anfrage: Anfrage,
    roh: Datum,
    ende: Datum,
) -> Fall {
    Fall {
        id,
        gruppe,
        titel,
        normen,
        pruefung: Pruefung::Frist { anfrage, roh, ende },
    }
}

const fn bekanntgabe(
    id: &'static str,
    titel: &'static str,
    ort: Ort,
    aufgabe: Datum,
    bekanntgabe: Datum,
    einspruch_ende: Datum,
) -> Fall {
    Fall {
        id,
        gruppe: "Bekanntgabefiktion",
        titel,
        normen: "§ 122 Abs. 2 Nr. 1 AO, § 108 Abs. 3 AO, § 355 Abs. 1 AO",
        pruefung: Pruefung::Bekanntgabe {
            ort,
            aufgabe,
            bekanntgabe,
            einspruch_ende,
        },
    }
}

const MONATSENDE: &str = "Monatsende (§ 188 Abs. 2, 3 BGB)";
const FRISTBEGINN: &str = "Ereignis- vs. Beginnfrist (§ 187 BGB)";
const TAGE: &str = "Tages- und Wochenfristen";
const LAENDER: &str = "Landesfeiertage";
const KOMMUNAL: &str = "Kommunale Feiertage";
const HISTORISCH: &str = "Historische Feiertagsstände";
const REICHWEITE: &str = "Reichweite der Werktagsregel";

/// Alle Grenzfälle.
pub const FAELLE: &[Fall] = &[
    // ── § 188 Abs. 3 BGB: Kappung auf den Monatsletzten ────────────────────────────────
    frist(
        "A01",
        MONATSENDE,
        "31.01.2026 + 1 Monat: Kappung auf 28.02. (Sonnabend), § 193 → Montag",
        "§ 188 Abs. 3, § 193 BGB",
        anfrage(BGB, EREIGNIS, d(2026, 1, 31), Monate(1), BE),
        d(2026, 2, 28),
        d(2026, 3, 2),
    ),
    frist(
        "A02",
        MONATSENDE,
        "31.01.2024 + 1 Monat: Schaltjahr, Kappung auf 29.02. (Donnerstag)",
        "§ 188 Abs. 3 BGB",
        anfrage(BGB, EREIGNIS, d(2024, 1, 31), Monate(1), BE),
        d(2024, 2, 29),
        d(2024, 2, 29),
    ),
    frist(
        "A03",
        MONATSENDE,
        "30.01.2026 + 1 Monat: auch der 30. wird auf den 28.02. gekappt",
        "§ 188 Abs. 3, § 193 BGB",
        anfrage(BGB, EREIGNIS, d(2026, 1, 30), Monate(1), BE),
        d(2026, 2, 28),
        d(2026, 3, 2),
    ),
    frist(
        "A04",
        MONATSENDE,
        "31.05.2026 + 1 Monat: Kappung auf 30.06. (Dienstag)",
        "§ 188 Abs. 3 BGB",
        anfrage(AO, EREIGNIS, d(2026, 5, 31), Monate(1), BE),
        d(2026, 6, 30),
        d(2026, 6, 30),
    ),
    frist(
        "A05",
        MONATSENDE,
        "31.10.2026 + 4 Monate: 28.02.2027 ist Sonntag → 01.03.2027",
        "§ 188 Abs. 3 BGB, § 108 Abs. 3 AO",
        anfrage(AO, EREIGNIS, d(2026, 10, 31), Monate(4), BE),
        d(2027, 2, 28),
        d(2027, 3, 1),
    ),
    frist(
        "A06",
        MONATSENDE,
        "31.08.2026 + Vierteljahr: Kappung auf 30.11.2026",
        "§ 189 Abs. 1, § 188 Abs. 3 BGB",
        anfrage(BGB, EREIGNIS, d(2026, 8, 31), Dauer::VIERTELJAHR, BE),
        d(2026, 11, 30),
        d(2026, 11, 30),
    ),
    frist(
        "A07",
        MONATSENDE,
        "31.08.2026 + halbes Jahr: 28.02.2027 (Sonntag) → 01.03.2027",
        "§ 189 Abs. 1, § 188 Abs. 3, § 193 BGB",
        anfrage(BGB, EREIGNIS, d(2026, 8, 31), Dauer::HALBES_JAHR, BE),
        d(2027, 2, 28),
        d(2027, 3, 1),
    ),
    frist(
        "A08",
        MONATSENDE,
        "29.02.2024 + 1 Jahr: kein 29.02.2025 → 28.02.2025",
        "§ 188 Abs. 2, 3 BGB",
        anfrage(BGB, EREIGNIS, d(2024, 2, 29), Jahre(1), BE),
        d(2025, 2, 28),
        d(2025, 2, 28),
    ),
    frist(
        "A09",
        MONATSENDE,
        "30.11.2027 + 3 Monate: Schaltjahr 2028 → 29.02.2028",
        "§ 188 Abs. 3 BGB",
        anfrage(BGB, EREIGNIS, d(2027, 11, 30), Monate(3), BE),
        d(2028, 2, 29),
        d(2028, 2, 29),
    ),
    frist(
        "A10",
        MONATSENDE,
        "31.12.2026 + 2 Monate: Jahreswechsel und Kappung, 28.02.2027 Sonntag",
        "§ 188 Abs. 3, § 193 BGB",
        anfrage(BGB, EREIGNIS, d(2026, 12, 31), Monate(2), BE),
        d(2027, 2, 28),
        d(2027, 3, 1),
    ),
    frist(
        "A11",
        MONATSENDE,
        "31.03.2026 + 1 Monat (ZPO): Kappung auf 30.04. (Donnerstag)",
        "§ 222 Abs. 1 ZPO, § 188 Abs. 3 BGB",
        anfrage(ZPO, EREIGNIS, d(2026, 3, 31), Monate(1), BE),
        d(2026, 4, 30),
        d(2026, 4, 30),
    ),
    // ── § 187 Abs. 1 vs. Abs. 2 BGB ────────────────────────────────────────────────────
    frist(
        "B01",
        FRISTBEGINN,
        "Beginnfrist ab 01.02.2026, 1 Monat: endet 28.02. (Sonnabend) → 02.03.",
        "§ 187 Abs. 2, § 188 Abs. 2 Alt. 2, § 193 BGB",
        anfrage(BGB, BEGINN, d(2026, 2, 1), Monate(1), BE),
        d(2026, 2, 28),
        d(2026, 3, 2),
    ),
    frist(
        "B02",
        FRISTBEGINN,
        "Ereignis am 28.02.2026, 1 Monat: 28.03. (Sonnabend) → 30.03.",
        "§ 187 Abs. 1, § 188 Abs. 2 Alt. 1, § 193 BGB",
        anfrage(BGB, EREIGNIS, d(2026, 2, 28), Monate(1), BE),
        d(2026, 3, 28),
        d(2026, 3, 30),
    ),
    frist(
        "B03",
        FRISTBEGINN,
        "Beginnfrist ab 01.03.2026, 1 Monat: 31.03. – drei Tage später als B02",
        "§ 187 Abs. 2, § 188 Abs. 2 Alt. 2 BGB",
        anfrage(BGB, BEGINN, d(2026, 3, 1), Monate(1), BE),
        d(2026, 3, 31),
        d(2026, 3, 31),
    ),
    frist(
        "B04",
        FRISTBEGINN,
        "Beginnfrist ab 31.01.2026, 1 Monat: kein 31.02. → 28.02., wie Beginn 01.02.",
        "§ 187 Abs. 2, § 188 Abs. 2, 3, § 193 BGB",
        anfrage(BGB, BEGINN, d(2026, 1, 31), Monate(1), BE),
        d(2026, 2, 28),
        d(2026, 3, 2),
    ),
    frist(
        "B05",
        FRISTBEGINN,
        "Beginnfrist ab 29.02.2024, 1 Jahr: 28.02.2025",
        "§ 187 Abs. 2, § 188 Abs. 2, 3 BGB",
        anfrage(BGB, BEGINN, d(2024, 2, 29), Jahre(1), BE),
        d(2025, 2, 28),
        d(2025, 2, 28),
    ),
    frist(
        "B06",
        FRISTBEGINN,
        "Beginnfrist ab 01.01.2026, 1 Jahr: 31.12.2026 (Silvester ist Werktag)",
        "§ 187 Abs. 2, § 188 Abs. 2 Alt. 2 BGB",
        anfrage(BGB, BEGINN, d(2026, 1, 1), Jahre(1), BE),
        d(2026, 12, 31),
        d(2026, 12, 31),
    ),
    frist(
        "B07",
        FRISTBEGINN,
        "Beginnfrist ab 01.01.2026, 10 Tage: Anfangstag zählt → 10.01. (Sonnabend) → 12.01.",
        "§ 187 Abs. 2, § 188 Abs. 1, § 193 BGB",
        anfrage(BGB, BEGINN, d(2026, 1, 1), Tage(10), BE),
        d(2026, 1, 10),
        d(2026, 1, 12),
    ),
    frist(
        "B08",
        FRISTBEGINN,
        "Ereignis am 01.01.2026, 10 Tage: Ereignistag zählt nicht → 11.01. (Sonntag) → 12.01.",
        "§ 187 Abs. 1, § 188 Abs. 1, § 193 BGB",
        anfrage(BGB, EREIGNIS, d(2026, 1, 1), Tage(10), BE),
        d(2026, 1, 11),
        d(2026, 1, 12),
    ),
    // ── Tage und Wochen, bewegliche und feste bundesweite Feiertage ───────────────────
    frist(
        "C01",
        TAGE,
        "Zustellung 20.03.2026, 2 Wochen: Karfreitag 03.04. bis Ostermontag 06.04. → 07.04.",
        "§ 222 Abs. 1, 2 ZPO, § 188 Abs. 2 BGB",
        anfrage(ZPO, EREIGNIS, d(2026, 3, 20), Wochen(2), BE),
        d(2026, 4, 3),
        d(2026, 4, 7),
    ),
    frist(
        "C02",
        TAGE,
        "Zustellung 12.03.2027, 2 Wochen: Karfreitag 26.03.2027 → Dienstag 30.03.",
        "§ 222 Abs. 2 ZPO",
        anfrage(ZPO, EREIGNIS, d(2027, 3, 12), Wochen(2), BE),
        d(2027, 3, 26),
        d(2027, 3, 30),
    ),
    frist(
        "C03",
        TAGE,
        "04.04.2025 + 14 Tage: Karfreitag 18.04.2025 → 22.04.",
        "§ 188 Abs. 1, § 193 BGB",
        anfrage(BGB, EREIGNIS, d(2025, 4, 4), Tage(14), BE),
        d(2025, 4, 18),
        d(2025, 4, 22),
    ),
    frist(
        "C04",
        TAGE,
        "09.05.2026 + 2 Wochen: 23.05. Sonnabend, Pfingstsonntag, Pfingstmontag → 26.05.",
        "§ 188 Abs. 2, § 193 BGB",
        anfrage(BGB, EREIGNIS, d(2026, 5, 9), Wochen(2), BE),
        d(2026, 5, 23),
        d(2026, 5, 26),
    ),
    frist(
        "C05",
        TAGE,
        "07.05.2026 + 7 Tage: Christi Himmelfahrt 14.05. → 15.05.",
        "§ 188 Abs. 1, § 193 BGB",
        anfrage(BGB, EREIGNIS, d(2026, 5, 7), Tage(7), BE),
        d(2026, 5, 14),
        d(2026, 5, 15),
    ),
    frist(
        "C06",
        TAGE,
        "23.04.2026 + 8 Tage: Tag der Arbeit (Freitag) und Wochenende → 04.05.",
        "§ 108 Abs. 3 AO",
        anfrage(AO, EREIGNIS, d(2026, 4, 23), Tage(8), BE),
        d(2026, 5, 1),
        d(2026, 5, 4),
    ),
    frist(
        "C07",
        TAGE,
        "19.09.2026 + 2 Wochen: Tag der Deutschen Einheit fällt auf Sonnabend → 05.10.",
        "§ 222 Abs. 2 ZPO",
        anfrage(ZPO, EREIGNIS, d(2026, 9, 19), Wochen(2), BE),
        d(2026, 10, 3),
        d(2026, 10, 5),
    ),
    frist(
        "C08",
        TAGE,
        "19.09.2028 + 2 Wochen: Tag der Deutschen Einheit (Dienstag) → 04.10.2028",
        "§ 222 Abs. 2 ZPO",
        anfrage(ZPO, EREIGNIS, d(2028, 9, 19), Wochen(2), BE),
        d(2028, 10, 3),
        d(2028, 10, 4),
    ),
    frist(
        "C09",
        TAGE,
        "10.12.2026 + halber Monat (15 Tage): beide Weihnachtstage und Sonntag → 28.12.",
        "§ 189 Abs. 1, § 188 Abs. 1, § 193 BGB",
        anfrage(BGB, EREIGNIS, d(2026, 12, 10), Dauer::HALBER_MONAT, BE),
        d(2026, 12, 25),
        d(2026, 12, 28),
    ),
    frist(
        "C10",
        TAGE,
        "17.12.2026 + 2 Wochen: Silvester 31.12. ist Werktag",
        "§ 222 Abs. 2 ZPO",
        anfrage(ZPO, EREIGNIS, d(2026, 12, 17), Wochen(2), BE),
        d(2026, 12, 31),
        d(2026, 12, 31),
    ),
    frist(
        "C11",
        TAGE,
        "18.12.2026 + 2 Wochen: Neujahr 2027 (Freitag) und Wochenende → 04.01.2027",
        "§ 222 Abs. 2 ZPO",
        anfrage(ZPO, EREIGNIS, d(2026, 12, 18), Wochen(2), BE),
        d(2027, 1, 1),
        d(2027, 1, 4),
    ),
    frist(
        "C12",
        TAGE,
        "25.11.2026 + 1 Monat: 1. und 2. Weihnachtstag, Sonntag → 28.12.2026",
        "§ 108 Abs. 3 AO",
        anfrage(AO, EREIGNIS, d(2026, 11, 25), Monate(1), BE),
        d(2026, 12, 25),
        d(2026, 12, 28),
    ),
    frist(
        "C13",
        TAGE,
        "01.12.2027 + 1 Monat: Neujahr 2028 fällt auf Sonnabend → 03.01.2028",
        "§ 108 Abs. 3 AO",
        anfrage(AO, EREIGNIS, d(2027, 12, 1), Monate(1), BE),
        d(2028, 1, 1),
        d(2028, 1, 3),
    ),
    frist(
        "C14",
        TAGE,
        "26.02.2027 + 1 Monat: Karfreitag 26.03.2027 → 30.03.2027",
        "§ 108 Abs. 3 AO",
        anfrage(AO, EREIGNIS, d(2027, 2, 26), Monate(1), BE),
        d(2027, 3, 26),
        d(2027, 3, 30),
    ),
    // ── Landesfeiertage ────────────────────────────────────────────────────────────────
    frist(
        "D01",
        LAENDER,
        "Heilige Drei Könige 06.01.2026 in Bayern → 07.01.",
        "§ 108 Abs. 3 AO, BayFTG",
        anfrage(AO, EREIGNIS, d(2025, 12, 6), Monate(1), BY),
        d(2026, 1, 6),
        d(2026, 1, 7),
    ),
    frist(
        "D02",
        LAENDER,
        "Heilige Drei Könige 06.01.2026 in Berlin: kein Feiertag",
        "§ 108 Abs. 3 AO",
        anfrage(AO, EREIGNIS, d(2025, 12, 6), Monate(1), BE),
        d(2026, 1, 6),
        d(2026, 1, 6),
    ),
    frist(
        "D03",
        LAENDER,
        "Heilige Drei Könige 06.01.2026 in Sachsen-Anhalt → 07.01.",
        "§ 108 Abs. 3 AO, FeiertG LSA",
        anfrage(
            AO,
            EREIGNIS,
            d(2025, 12, 6),
            Monate(1),
            land(Bundesland::ST),
        ),
        d(2026, 1, 6),
        d(2026, 1, 7),
    ),
    frist(
        "D04",
        LAENDER,
        "Heilige Drei Könige 06.01.2027 (Mittwoch) in Baden-Württemberg → 07.01.2027",
        "§ 193 BGB, FTG BW",
        anfrage(
            BGB,
            EREIGNIS,
            d(2026, 12, 6),
            Monate(1),
            land(Bundesland::BW),
        ),
        d(2027, 1, 6),
        d(2027, 1, 7),
    ),
    frist(
        "D05",
        LAENDER,
        "Frauentag 08.03.2027 in Berlin → 09.03.",
        "§ 108 Abs. 3 AO, FeiertG BE",
        anfrage(AO, EREIGNIS, d(2027, 2, 8), Monate(1), BE),
        d(2027, 3, 8),
        d(2027, 3, 9),
    ),
    frist(
        "D06",
        LAENDER,
        "Frauentag 08.03.2027 in Mecklenburg-Vorpommern (seit 2023) → 09.03.",
        "§ 108 Abs. 3 AO, FTG M-V",
        anfrage(AO, EREIGNIS, d(2027, 2, 8), Monate(1), land(Bundesland::MV)),
        d(2027, 3, 8),
        d(2027, 3, 9),
    ),
    frist(
        "D07",
        LAENDER,
        "Frauentag 08.03.2027 in Brandenburg: kein Feiertag",
        "§ 108 Abs. 3 AO",
        anfrage(AO, EREIGNIS, d(2027, 2, 8), Monate(1), land(Bundesland::BB)),
        d(2027, 3, 8),
        d(2027, 3, 8),
    ),
    frist(
        "D08",
        LAENDER,
        "Fronleichnam 04.06.2026 in Nordrhein-Westfalen → 05.06.",
        "§ 108 Abs. 3 AO, FTG NW",
        anfrage(AO, EREIGNIS, d(2026, 5, 4), Monate(1), land(Bundesland::NW)),
        d(2026, 6, 4),
        d(2026, 6, 5),
    ),
    frist(
        "D09",
        LAENDER,
        "Fronleichnam 04.06.2026 in Hessen → 05.06.",
        "§ 108 Abs. 3 AO, HFeiertagsG",
        anfrage(AO, EREIGNIS, d(2026, 5, 4), Monate(1), land(Bundesland::HE)),
        d(2026, 6, 4),
        d(2026, 6, 5),
    ),
    frist(
        "D10",
        LAENDER,
        "Fronleichnam 04.06.2026 in Bayern → 05.06.",
        "§ 108 Abs. 3 AO, BayFTG",
        anfrage(AO, EREIGNIS, d(2026, 5, 4), Monate(1), BY),
        d(2026, 6, 4),
        d(2026, 6, 5),
    ),
    frist(
        "D11",
        LAENDER,
        "Fronleichnam 04.06.2026 in Sachsen ohne Gemeindebezug: kein Feiertag",
        "§ 108 Abs. 3 AO, SächsSFG",
        anfrage(AO, EREIGNIS, d(2026, 5, 4), Monate(1), SN),
        d(2026, 6, 4),
        d(2026, 6, 4),
    ),
    frist(
        "D12",
        LAENDER,
        "Reformationstag 31.10.2028 in Sachsen → 01.11.",
        "§ 222 Abs. 2 ZPO, SächsSFG",
        anfrage(ZPO, EREIGNIS, d(2028, 10, 17), Wochen(2), SN),
        d(2028, 10, 31),
        d(2028, 11, 1),
    ),
    frist(
        "D13",
        LAENDER,
        "Reformationstag 31.10.2028 in Niedersachsen (seit 2018) → 01.11.",
        "§ 222 Abs. 2 ZPO, NFeiertagsG",
        anfrage(
            ZPO,
            EREIGNIS,
            d(2028, 10, 17),
            Wochen(2),
            land(Bundesland::NI),
        ),
        d(2028, 10, 31),
        d(2028, 11, 1),
    ),
    frist(
        "D14",
        LAENDER,
        "Reformationstag 31.10.2028 in Hamburg (seit 2018) → 01.11.",
        "§ 222 Abs. 2 ZPO, FeiertagsG HH",
        anfrage(
            ZPO,
            EREIGNIS,
            d(2028, 10, 17),
            Wochen(2),
            land(Bundesland::HH),
        ),
        d(2028, 10, 31),
        d(2028, 11, 1),
    ),
    frist(
        "D15",
        LAENDER,
        "Reformationstag 31.10.2028 in Bayern: kein Feiertag (Allerheiligen erst am 01.11.)",
        "§ 222 Abs. 2 ZPO",
        anfrage(ZPO, EREIGNIS, d(2028, 10, 17), Wochen(2), BY),
        d(2028, 10, 31),
        d(2028, 10, 31),
    ),
    frist(
        "D16",
        LAENDER,
        "Allerheiligen 01.11.2027 (Montag) in Bayern → 02.11.",
        "§ 108 Abs. 3 AO, BayFTG",
        anfrage(AO, EREIGNIS, d(2027, 10, 1), Monate(1), BY),
        d(2027, 11, 1),
        d(2027, 11, 2),
    ),
    frist(
        "D17",
        LAENDER,
        "Allerheiligen 01.11.2027 in Rheinland-Pfalz → 02.11.",
        "§ 108 Abs. 3 AO, LFtG RP",
        anfrage(
            AO,
            EREIGNIS,
            d(2027, 10, 1),
            Monate(1),
            land(Bundesland::RP),
        ),
        d(2027, 11, 1),
        d(2027, 11, 2),
    ),
    frist(
        "D18",
        LAENDER,
        "Allerheiligen 01.11.2027 in Berlin: kein Feiertag",
        "§ 108 Abs. 3 AO",
        anfrage(AO, EREIGNIS, d(2027, 10, 1), Monate(1), BE),
        d(2027, 11, 1),
        d(2027, 11, 1),
    ),
    frist(
        "D19",
        LAENDER,
        "Buß- und Bettag 18.11.2026 in Sachsen → 19.11.",
        "§ 108 Abs. 3 AO, SächsSFG",
        anfrage(AO, EREIGNIS, d(2026, 10, 18), Monate(1), SN),
        d(2026, 11, 18),
        d(2026, 11, 19),
    ),
    frist(
        "D20",
        LAENDER,
        "Buß- und Bettag 18.11.2026 in Bayern: kein gesetzlicher Feiertag",
        "§ 108 Abs. 3 AO",
        anfrage(AO, EREIGNIS, d(2026, 10, 18), Monate(1), BY),
        d(2026, 11, 18),
        d(2026, 11, 18),
    ),
    frist(
        "D21",
        LAENDER,
        "Weltkindertag 20.09.2027 (Montag) in Thüringen → 21.09.",
        "§ 108 Abs. 3 AO, ThürFtG",
        anfrage(
            AO,
            EREIGNIS,
            d(2027, 8, 20),
            Monate(1),
            land(Bundesland::TH),
        ),
        d(2027, 9, 20),
        d(2027, 9, 21),
    ),
    frist(
        "D22",
        LAENDER,
        "Weltkindertag 20.09.2027 in Sachsen: kein Feiertag",
        "§ 108 Abs. 3 AO",
        anfrage(AO, EREIGNIS, d(2027, 8, 20), Monate(1), SN),
        d(2027, 9, 20),
        d(2027, 9, 20),
    ),
    frist(
        "D23",
        LAENDER,
        "Mariä Himmelfahrt 15.08.2028 (Dienstag) im Saarland → 16.08.",
        "§ 222 Abs. 2 ZPO, FTG SL",
        anfrage(
            ZPO,
            EREIGNIS,
            d(2028, 8, 1),
            Wochen(2),
            land(Bundesland::SL),
        ),
        d(2028, 8, 15),
        d(2028, 8, 16),
    ),
    // ── Kommunale Feiertage ────────────────────────────────────────────────────────────
    frist(
        "E01",
        KOMMUNAL,
        "Mariä Himmelfahrt 15.08.2028 in Bayern ohne Gemeindebezug: kein Feiertag",
        "§ 222 Abs. 2 ZPO, Art. 1 Abs. 1 Nr. 2 BayFTG",
        anfrage(ZPO, EREIGNIS, d(2028, 8, 1), Wochen(2), BY),
        d(2028, 8, 15),
        d(2028, 8, 15),
    ),
    frist(
        "E02",
        KOMMUNAL,
        "Mariä Himmelfahrt 15.08.2028 in bayerischer Gemeinde mit überwiegend katholischer Bevölkerung → 16.08.",
        "§ 222 Abs. 2 ZPO, Art. 1 Abs. 1 Nr. 2 BayFTG",
        anfrage(
            ZPO,
            EREIGNIS,
            d(2028, 8, 1),
            Wochen(2),
            Ort {
                mariae_himmelfahrt: true,
                ..BY
            },
        ),
        d(2028, 8, 15),
        d(2028, 8, 16),
    ),
    frist(
        "E03",
        KOMMUNAL,
        "Augsburger Hohes Friedensfest 08.08.2028 (Dienstag) in Augsburg → 09.08.",
        "§ 222 Abs. 2 ZPO, Art. 1 Abs. 2 BayFTG",
        anfrage(
            ZPO,
            EREIGNIS,
            d(2028, 7, 25),
            Wochen(2),
            Ort {
                mariae_himmelfahrt: true,
                friedensfest: true,
                ..BY
            },
        ),
        d(2028, 8, 8),
        d(2028, 8, 9),
    ),
    frist(
        "E04",
        KOMMUNAL,
        "08.08.2028 im übrigen Bayern: kein Feiertag",
        "§ 222 Abs. 2 ZPO",
        anfrage(
            ZPO,
            EREIGNIS,
            d(2028, 7, 25),
            Wochen(2),
            Ort {
                mariae_himmelfahrt: true,
                ..BY
            },
        ),
        d(2028, 8, 8),
        d(2028, 8, 8),
    ),
    frist(
        "E05",
        KOMMUNAL,
        "Fronleichnam 04.06.2026 in sächsischer Gemeinde nach § 1 Abs. 2 SächsSFG → 05.06.",
        "§ 108 Abs. 3 AO, SächsSFG",
        anfrage(
            AO,
            EREIGNIS,
            d(2026, 5, 4),
            Monate(1),
            Ort {
                fronleichnam: true,
                ..SN
            },
        ),
        d(2026, 6, 4),
        d(2026, 6, 5),
    ),
    frist(
        "E06",
        KOMMUNAL,
        "Fronleichnam 04.06.2026 in thüringischer Gemeinde nach § 2 Abs. 2 ThürFtG → 05.06.",
        "§ 108 Abs. 3 AO, ThürFtG",
        anfrage(
            AO,
            EREIGNIS,
            d(2026, 5, 4),
            Monate(1),
            Ort {
                fronleichnam: true,
                ..land(Bundesland::TH)
            },
        ),
        d(2026, 6, 4),
        d(2026, 6, 5),
    ),
    // ── Historische Feiertagsstände ────────────────────────────────────────────────────
    frist(
        "H01",
        HISTORISCH,
        "Reformationstag 31.10.2017 (500 Jahre) bundesweit, in Bayern zusätzlich Allerheiligen → 02.11.",
        "§ 222 Abs. 2 ZPO",
        anfrage(ZPO, EREIGNIS, d(2017, 10, 17), Wochen(2), BY),
        d(2017, 10, 31),
        d(2017, 11, 2),
    ),
    frist(
        "H02",
        HISTORISCH,
        "Reformationstag 31.10.2017 in Berlin (einmalig) → 01.11.",
        "§ 222 Abs. 2 ZPO",
        anfrage(ZPO, EREIGNIS, d(2017, 10, 17), Wochen(2), BE),
        d(2017, 10, 31),
        d(2017, 11, 1),
    ),
    frist(
        "H03",
        HISTORISCH,
        "Reformationstag 31.10.2016 in Berlin: kein Feiertag",
        "§ 222 Abs. 2 ZPO",
        anfrage(ZPO, EREIGNIS, d(2016, 10, 17), Wochen(2), BE),
        d(2016, 10, 31),
        d(2016, 10, 31),
    ),
    frist(
        "H04",
        HISTORISCH,
        "Frauentag 08.03.2018 in Berlin: erst ab 2019 Feiertag",
        "§ 108 Abs. 3 AO",
        anfrage(AO, EREIGNIS, d(2018, 2, 8), Monate(1), BE),
        d(2018, 3, 8),
        d(2018, 3, 8),
    ),
    frist(
        "H05",
        HISTORISCH,
        "Frauentag 08.03.2022 in Mecklenburg-Vorpommern: erst ab 2023 Feiertag",
        "§ 108 Abs. 3 AO",
        anfrage(AO, EREIGNIS, d(2022, 2, 8), Monate(1), land(Bundesland::MV)),
        d(2022, 3, 8),
        d(2022, 3, 8),
    ),
    frist(
        "H06",
        HISTORISCH,
        "Buß- und Bettag 16.11.1994 in Bayern: bis 1994 bundesweit → 17.11.",
        "§ 193 BGB",
        anfrage(BGB, EREIGNIS, d(1994, 10, 16), Monate(1), BY),
        d(1994, 11, 16),
        d(1994, 11, 17),
    ),
    frist(
        "H07",
        HISTORISCH,
        "Buß- und Bettag 22.11.1995 in Bayern: seit 1995 nur Sachsen",
        "§ 193 BGB",
        anfrage(BGB, EREIGNIS, d(1995, 10, 22), Monate(1), BY),
        d(1995, 11, 22),
        d(1995, 11, 22),
    ),
    frist(
        "H08",
        HISTORISCH,
        "Tag der Befreiung 08.05.2025 in Berlin (einmalig) → 09.05.",
        "§ 108 Abs. 3 AO, FeiertG BE",
        anfrage(AO, EREIGNIS, d(2025, 4, 8), Monate(1), BE),
        d(2025, 5, 8),
        d(2025, 5, 9),
    ),
    frist(
        "H09",
        HISTORISCH,
        "08.05.2026 in Berlin: kein Feiertag",
        "§ 108 Abs. 3 AO",
        anfrage(AO, EREIGNIS, d(2026, 4, 8), Monate(1), BE),
        d(2026, 5, 8),
        d(2026, 5, 8),
    ),
    frist(
        "H10",
        HISTORISCH,
        "Tag der Befreiung 08.05.2025 in Brandenburg: kein Feiertag",
        "§ 108 Abs. 3 AO",
        anfrage(AO, EREIGNIS, d(2025, 4, 8), Monate(1), land(Bundesland::BB)),
        d(2025, 5, 8),
        d(2025, 5, 8),
    ),
    frist(
        "H11",
        HISTORISCH,
        "Reformationstag 31.10.2018 in Niedersachsen (erstmals) → 01.11.",
        "§ 222 Abs. 2 ZPO, NFeiertagsG",
        anfrage(
            ZPO,
            EREIGNIS,
            d(2018, 10, 17),
            Wochen(2),
            land(Bundesland::NI),
        ),
        d(2018, 10, 31),
        d(2018, 11, 1),
    ),
    frist(
        "H12",
        HISTORISCH,
        "Weltkindertag 20.09.2018 in Thüringen: erst ab 2019 Feiertag",
        "§ 108 Abs. 3 AO",
        anfrage(
            AO,
            EREIGNIS,
            d(2018, 8, 20),
            Monate(1),
            land(Bundesland::TH),
        ),
        d(2018, 9, 20),
        d(2018, 9, 20),
    ),
    frist(
        "H13",
        HISTORISCH,
        "Frauentag 08.03.2019 (Freitag) in Berlin (erstmals) → 11.03.",
        "§ 108 Abs. 3 AO, FeiertG BE",
        anfrage(AO, EREIGNIS, d(2019, 2, 8), Monate(1), BE),
        d(2019, 3, 8),
        d(2019, 3, 11),
    ),
    frist(
        "H14",
        HISTORISCH,
        "Frauentag 08.03.2023 in Mecklenburg-Vorpommern (erstmals) → 09.03.",
        "§ 108 Abs. 3 AO, FTG M-V",
        anfrage(AO, EREIGNIS, d(2023, 2, 8), Monate(1), land(Bundesland::MV)),
        d(2023, 3, 8),
        d(2023, 3, 9),
    ),
    frist(
        "H15",
        HISTORISCH,
        "Tag der Befreiung 08.05.2020 (Freitag) in Berlin (einmalig) → 11.05.",
        "§ 108 Abs. 3 AO, FeiertG BE",
        anfrage(AO, EREIGNIS, d(2020, 4, 8), Monate(1), BE),
        d(2020, 5, 8),
        d(2020, 5, 11),
    ),
    // ── Reichweite der Werktagsregel ───────────────────────────────────────────────────
    frist(
        "R01",
        REICHWEITE,
        "BGB ohne Willenserklärung/Leistung (z. B. Kündigungsfrist): keine Verschiebung",
        "§ 193 BGB (Tatbestand)",
        Anfrage {
            erklaerung_oder_leistung: false,
            ..anfrage(BGB, EREIGNIS, d(2026, 1, 31), Monate(1), BE)
        },
        d(2026, 2, 28),
        d(2026, 2, 28),
    ),
    frist(
        "R02",
        REICHWEITE,
        "VwVfG mit Hinweis auf bestimmten Tag: keine Verschiebung",
        "§ 31 Abs. 3 Satz 2 VwVfG",
        Anfrage {
            hinweis_auf_bestimmten_tag: true,
            ..anfrage(VWVFG, EREIGNIS, d(2026, 1, 31), Monate(1), BE)
        },
        d(2026, 2, 28),
        d(2026, 2, 28),
    ),
    frist(
        "R03",
        REICHWEITE,
        "VwVfG ohne Hinweis: Verschiebung auf Montag",
        "§ 31 Abs. 3 Satz 1 VwVfG",
        anfrage(VWVFG, EREIGNIS, d(2026, 1, 31), Monate(1), BE),
        d(2026, 2, 28),
        d(2026, 3, 2),
    ),
    frist(
        "R04",
        REICHWEITE,
        "AO mit Hinweis auf bestimmten Tag: § 108 Abs. 3 AO kennt keinen Satz 2 → Verschiebung",
        "§ 108 Abs. 3 AO",
        Anfrage {
            hinweis_auf_bestimmten_tag: true,
            ..anfrage(AO, EREIGNIS, d(2026, 1, 31), Monate(1), BE)
        },
        d(2026, 2, 28),
        d(2026, 3, 2),
    ),
    frist(
        "R05",
        REICHWEITE,
        "AO, behördlicher Leistungszeitraum: endet auch am Sonnabend",
        "§ 108 Abs. 4 AO",
        Anfrage {
            behoerdlicher_leistungszeitraum: true,
            ..anfrage(AO, EREIGNIS, d(2026, 1, 31), Monate(1), BE)
        },
        d(2026, 2, 28),
        d(2026, 2, 28),
    ),
    frist(
        "R06",
        REICHWEITE,
        "VwVfG, behördlicher Leistungszeitraum: endet auch am Sonnabend",
        "§ 31 Abs. 4 VwVfG",
        Anfrage {
            behoerdlicher_leistungszeitraum: true,
            ..anfrage(VWVFG, EREIGNIS, d(2026, 1, 31), Monate(1), BE)
        },
        d(2026, 2, 28),
        d(2026, 2, 28),
    ),
    frist(
        "R07",
        REICHWEITE,
        "ZPO: Werktagsregel unbedingt, auch ohne Willenserklärung/Leistung",
        "§ 222 Abs. 2 ZPO",
        Anfrage {
            erklaerung_oder_leistung: false,
            ..anfrage(ZPO, EREIGNIS, d(2026, 1, 31), Monate(1), BE)
        },
        d(2026, 2, 28),
        d(2026, 3, 2),
    ),
    frist(
        "R08",
        REICHWEITE,
        "BGB-Kündigung an Weihnachten: auch Feiertage verschieben nicht",
        "§ 193 BGB (Tatbestand)",
        Anfrage {
            erklaerung_oder_leistung: false,
            ..anfrage(BGB, EREIGNIS, d(2026, 11, 25), Monate(1), BE)
        },
        d(2026, 12, 25),
        d(2026, 12, 25),
    ),
    // ── Bekanntgabefiktion ─────────────────────────────────────────────────────────────
    bekanntgabe(
        "F01",
        "Aufgabe 02.12.2026: vierter Tag Sonntag → Bekanntgabe 07.12., Einspruchsende 07.01.2027",
        BE,
        d(2026, 12, 2),
        d(2026, 12, 7),
        d(2027, 1, 7),
    ),
    bekanntgabe(
        "F02",
        "Aufgabe 27.10.2025 in Sachsen: vierter Tag Reformationstag → 03.11., Einspruchsende 03.12.",
        SN,
        d(2025, 10, 27),
        d(2025, 11, 3),
        d(2025, 12, 3),
    ),
    bekanntgabe(
        "F03",
        "Aufgabe 27.10.2025 in Berlin: Bekanntgabe 31.10., Einspruchsende 30.11. (Sonntag) → 01.12.",
        BE,
        d(2025, 10, 27),
        d(2025, 10, 31),
        d(2025, 12, 1),
    ),
    bekanntgabe(
        "F04",
        "Aufgabe 31.05.2026 in Bayern: vierter Tag Fronleichnam → 05.06., Einspruchsende 05.07. (Sonntag) → 06.07.",
        BY,
        d(2026, 5, 31),
        d(2026, 6, 5),
        d(2026, 7, 6),
    ),
    bekanntgabe(
        "F05",
        "Aufgabe 21.12.2026: vierter Tag 1. Weihnachtstag → 28.12., Einspruchsende 28.01.2027",
        BE,
        d(2026, 12, 21),
        d(2026, 12, 28),
        d(2027, 1, 28),
    ),
    bekanntgabe(
        "F06",
        "Aufgabe 03.03.2027 in Berlin: Sonntag und Frauentag → 09.03., Einspruchsende 09.04.2027",
        BE,
        d(2027, 3, 3),
        d(2027, 3, 9),
        d(2027, 4, 9),
    ),
    bekanntgabe(
        "F07",
        "Aufgabe 03.03.2027 in Bayern: Sonntag → 08.03., Einspruchsende 08.04.2027",
        BY,
        d(2027, 3, 3),
        d(2027, 3, 8),
        d(2027, 4, 8),
    ),
    // PostModG: Aufgabe bis 31.12.2024 dritter Tag, ab 01.01.2025 vierter Tag.
    bekanntgabe(
        "F08",
        "Aufgabe 31.12.2024 in Berlin: Dreitagesfiktion (vor PostModG) → Freitag 03.01.2025, Einspruchsende 03.02.2025",
        BE,
        d(2024, 12, 31),
        d(2025, 1, 3),
        d(2025, 2, 3),
    ),
    bekanntgabe(
        "F09",
        "Aufgabe 02.01.2025 in Berlin: Viertagesfiktion (PostModG) → Montag 06.01., Einspruchsende 06.02.2025",
        BE,
        d(2025, 1, 2),
        d(2025, 1, 6),
        d(2025, 2, 6),
    ),
    bekanntgabe(
        "F10",
        "Aufgabe 02.01.2025 in Bayern: vierter Tag Heilige Drei Könige → 07.01., Einspruchsende 07.02.2025",
        BY,
        d(2025, 1, 2),
        d(2025, 1, 7),
        d(2025, 2, 7),
    ),
];

/// Einspruchsfrist nach Bekanntgabe am Ort `ort` (§ 355 Abs. 1 AO).
pub fn einspruch(ort: Ort, bekanntgabe: Datum) -> Anfrage {
    Anfrage::neu(
        Rechtsgebiet::Ao,
        FristArt::Ereignisfrist,
        bekanntgabe,
        Dauer::Monate(1),
        ort,
    )
}

/// Tabellenexport (TSV) für unabhängige Gegenrechnung.
pub fn tsv() -> String {
    let mut s = String::from(
        "id\tart\tgebiet\tfristart\tanker\tdauer\tland\tmh\tff\tfl\terkl\thinweis\tleistung\tsoll1\tsoll2\n",
    );
    for f in FAELLE {
        match f.pruefung {
            Pruefung::Frist {
                anfrage: a,
                roh,
                ende,
            } => {
                let (art, n) = match a.dauer {
                    Dauer::Tage(n) => ("tage", n),
                    Dauer::Wochen(n) => ("wochen", n),
                    Dauer::Monate(n) => ("monate", n),
                    Dauer::Jahre(n) => ("jahre", n),
                };
                s.push_str(&format!(
                    "{}\tfrist\t{}\t{}\t{}\t{art}:{n}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                    f.id,
                    a.gebiet.kuerzel(),
                    match a.art {
                        FristArt::Ereignisfrist => "ereignis",
                        FristArt::Beginnfrist => "beginn",
                    },
                    a.anker.iso(),
                    a.ort.land.kuerzel(),
                    u8::from(a.ort.mariae_himmelfahrt),
                    u8::from(a.ort.friedensfest),
                    u8::from(a.ort.fronleichnam),
                    u8::from(a.erklaerung_oder_leistung),
                    u8::from(a.hinweis_auf_bestimmten_tag),
                    u8::from(a.behoerdlicher_leistungszeitraum),
                    roh.iso(),
                    ende.iso()
                ));
            }
            Pruefung::Bekanntgabe {
                ort,
                aufgabe,
                bekanntgabe,
                einspruch_ende,
            } => {
                s.push_str(&format!(
                    "{}\tbekanntgabe\tAO\tereignis\t{}\tmonate:1\t{}\t{}\t{}\t{}\t1\t0\t0\t{}\t{}\n",
                    f.id,
                    aufgabe.iso(),
                    ort.land.kuerzel(),
                    u8::from(ort.mariae_himmelfahrt),
                    u8::from(ort.friedensfest),
                    u8::from(ort.fronleichnam),
                    bekanntgabe.iso(),
                    einspruch_ende.iso()
                ));
            }
        }
    }
    s
}
