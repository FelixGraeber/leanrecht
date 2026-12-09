//! Fristberechnung – 1:1-Spiegel von `lean/LeanRecht/Fristen/Bgb187.lean`.

use crate::feiertage::{Ort, ist_werktag};
use crate::kalender::{Datum, tage_im_monat, von_tagen, zu_tagen};

/// Lean: `sucheWerktag`.
pub fn suche_werktag(o: Ort, n: u64, z: u64) -> u64 {
    let mut z = z;
    for _ in 0..n {
        if ist_werktag(o, z) {
            return z;
        }
        z += 1;
    }
    z
}

/// Lean: `naechsterWerktag` (neun Kandidaten; Lean beweist, dass sie genügen).
pub fn naechster_werktag(o: Ort, z: u64) -> u64 {
    suche_werktag(o, 9, z)
}

/// Lean: `FristArt`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FristArt {
    /// § 187 Abs. 1 BGB.
    Ereignisfrist,
    /// § 187 Abs. 2 BGB.
    Beginnfrist,
}

impl FristArt {
    pub fn lean(self) -> &'static str {
        match self {
            FristArt::Ereignisfrist => ".ereignisfrist",
            FristArt::Beginnfrist => ".beginnfrist",
        }
    }

    pub fn norm(self) -> &'static str {
        match self {
            FristArt::Ereignisfrist => "§ 187 Abs. 1 BGB",
            FristArt::Beginnfrist => "§ 187 Abs. 2 BGB",
        }
    }
}

/// Lean: `Dauer`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dauer {
    Tage(u64),
    Wochen(u64),
    Monate(u64),
    Jahre(u64),
}

impl Dauer {
    /// § 189 Abs. 1 BGB.
    pub const HALBES_JAHR: Dauer = Dauer::Monate(6);
    /// § 189 Abs. 1 BGB.
    pub const VIERTELJAHR: Dauer = Dauer::Monate(3);
    /// § 189 Abs. 1 BGB.
    pub const HALBER_MONAT: Dauer = Dauer::Tage(15);

    pub fn lean(self) -> String {
        match self {
            Dauer::Tage(n) => format!("(.tage {n})"),
            Dauer::Wochen(n) => format!("(.wochen {n})"),
            Dauer::Monate(n) => format!("(.monate {n})"),
            Dauer::Jahre(n) => format!("(.jahre {n})"),
        }
    }

    pub fn text(self) -> String {
        match self {
            Dauer::Tage(n) => format!("{n} Tag(e)"),
            Dauer::Wochen(n) => format!("{n} Woche(n)"),
            Dauer::Monate(n) => format!("{n} Monat(e)"),
            Dauer::Jahre(n) => format!("{n} Jahr(e)"),
        }
    }
}

/// Lean: `Rechtsgebiet`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rechtsgebiet {
    /// §§ 187–193 BGB.
    Bgb,
    /// § 108 Abs. 1, 3 AO.
    Ao,
    /// § 222 Abs. 1, 2 ZPO.
    Zpo,
    /// § 31 Abs. 1, 3 VwVfG.
    VwVfG,
}

impl Rechtsgebiet {
    pub const ALLE: [Rechtsgebiet; 4] = [
        Rechtsgebiet::Bgb,
        Rechtsgebiet::Ao,
        Rechtsgebiet::Zpo,
        Rechtsgebiet::VwVfG,
    ];

    pub fn lean(self) -> &'static str {
        match self {
            Rechtsgebiet::Bgb => ".BGB",
            Rechtsgebiet::Ao => ".AO",
            Rechtsgebiet::Zpo => ".ZPO",
            Rechtsgebiet::VwVfG => ".VwVfG",
        }
    }

    pub fn kuerzel(self) -> &'static str {
        match self {
            Rechtsgebiet::Bgb => "BGB",
            Rechtsgebiet::Ao => "AO",
            Rechtsgebiet::Zpo => "ZPO",
            Rechtsgebiet::VwVfG => "VwVfG",
        }
    }

    /// Norm der Werktagsregel.
    pub fn werktagsnorm(self) -> &'static str {
        match self {
            Rechtsgebiet::Bgb => "§ 193 BGB",
            Rechtsgebiet::Ao => "§ 108 Abs. 3 AO",
            Rechtsgebiet::Zpo => "§ 222 Abs. 2 ZPO",
            Rechtsgebiet::VwVfG => "§ 31 Abs. 3 Satz 1 VwVfG",
        }
    }
}

/// Lean: `Anfrage`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Anfrage {
    pub gebiet: Rechtsgebiet,
    pub art: FristArt,
    pub anker: Datum,
    pub dauer: Dauer,
    pub ort: Ort,
    /// § 193 BGB: Willenserklärung abzugeben oder Leistung zu bewirken.
    pub erklaerung_oder_leistung: bool,
    /// § 31 Abs. 3 Satz 2 VwVfG.
    pub hinweis_auf_bestimmten_tag: bool,
    /// § 108 Abs. 4 AO, § 31 Abs. 4 VwVfG.
    pub behoerdlicher_leistungszeitraum: bool,
}

impl Anfrage {
    /// Anfrage mit den Lean-Standardwerten (`true, false, false`).
    pub const fn neu(
        gebiet: Rechtsgebiet,
        art: FristArt,
        anker: Datum,
        dauer: Dauer,
        ort: Ort,
    ) -> Self {
        Anfrage {
            gebiet,
            art,
            anker,
            dauer,
            ort,
            erklaerung_oder_leistung: true,
            hinweis_auf_bestimmten_tag: false,
            behoerdlicher_leistungszeitraum: false,
        }
    }

    /// Lean: `Anfrage.roh`.
    pub fn roh(&self) -> u64 {
        rohes_fristende(self.art, self.anker, self.dauer)
    }

    /// Lean-Ausdruck (anonymer Konstruktor, alle Felder).
    pub fn lean(&self) -> String {
        format!(
            "⟨{}, {}, ⟨{}, {}, {}⟩, {}, {}, {}, {}, {}⟩",
            self.gebiet.lean(),
            self.art.lean(),
            self.anker.jahr,
            self.anker.monat,
            self.anker.tag,
            self.dauer.lean(),
            self.ort.lean(),
            self.erklaerung_oder_leistung,
            self.hinweis_auf_bestimmten_tag,
            self.behoerdlicher_leistungszeitraum
        )
    }
}

/// Lean: `zielmonat`.
pub fn zielmonat(d: Datum, n: u64) -> (u64, u64) {
    let idx = d.monat.saturating_sub(1) + n;
    (d.jahr + idx / 12, idx % 12 + 1)
}

/// Lean: `tagesfristEnde`.
pub fn tagesfrist_ende(art: FristArt, a: u64, n: u64) -> u64 {
    match art {
        FristArt::Ereignisfrist => a + n,
        FristArt::Beginnfrist => (a + n).saturating_sub(1),
    }
}

/// Lean: `monatsfristEnde` – § 188 Abs. 2 und 3 BGB.
pub fn monatsfrist_ende(art: FristArt, anker: Datum, n: u64) -> u64 {
    let (j, m) = zielmonat(anker, n);
    let letzter = tage_im_monat(j, m);
    match art {
        FristArt::Ereignisfrist => zu_tagen(Datum::new(j, m, anker.tag.min(letzter))),
        FristArt::Beginnfrist => {
            if anker.tag <= letzter {
                zu_tagen(Datum::new(j, m, anker.tag)).saturating_sub(1)
            } else {
                zu_tagen(Datum::new(j, m, letzter))
            }
        }
    }
}

/// Lean: `rohesFristende`.
pub fn rohes_fristende(art: FristArt, anker: Datum, dauer: Dauer) -> u64 {
    match dauer {
        Dauer::Tage(n) => tagesfrist_ende(art, zu_tagen(anker), n),
        Dauer::Wochen(n) => tagesfrist_ende(art, zu_tagen(anker), 7 * n),
        Dauer::Monate(n) => monatsfrist_ende(art, anker, n),
        Dauer::Jahre(n) => monatsfrist_ende(art, anker, 12 * n),
    }
}

/// Lean: `werktagsregelGilt`.
pub fn werktagsregel_gilt(a: &Anfrage) -> bool {
    match a.gebiet {
        Rechtsgebiet::Bgb => a.erklaerung_oder_leistung,
        Rechtsgebiet::Ao => !a.behoerdlicher_leistungszeitraum,
        Rechtsgebiet::Zpo => true,
        Rechtsgebiet::VwVfG => !a.behoerdlicher_leistungszeitraum && !a.hinweis_auf_bestimmten_tag,
    }
}

/// Lean: `fristende`.
pub fn fristende(a: &Anfrage) -> u64 {
    let roh = a.roh();
    if werktagsregel_gilt(a) {
        naechster_werktag(a.ort, roh)
    } else {
        roh
    }
}

/// Lean: `fristendeDatum`.
pub fn fristende_datum(a: &Anfrage) -> Datum {
    von_tagen(fristende(a))
}

/// Lean: `postModGStichtag` – § 122 Abs. 2 Nr. 1 AO in der Fassung des
/// Postrechtsmodernisierungsgesetzes gilt bei Aufgabe zur Post ab dem 01.01.2025.
pub const POSTMODG_STICHTAG: Datum = Datum::new(2025, 1, 1);

/// Lean: `bekanntgabeTageAO` – „am vierten Tage nach der Aufgabe zur Post“ ab dem 01.01.2025,
/// „am dritten Tage“ bei Aufgabe bis zum 31.12.2024.
pub fn bekanntgabe_tage_ao(aufgabe: Datum) -> u64 {
    if zu_tagen(aufgabe) < zu_tagen(POSTMODG_STICHTAG) {
        3
    } else {
        4
    }
}

/// Lean: `bekanntgabeAO` – Bekanntgabefiktion mit Verschiebung nach § 108 Abs. 3 AO.
pub fn bekanntgabe_ao(o: Ort, aufgabe: Datum) -> Datum {
    von_tagen(naechster_werktag(
        o,
        zu_tagen(aufgabe) + bekanntgabe_tage_ao(aufgabe),
    ))
}

/// Ergebnis mit Begründung (für MCP, WASM und Berichte).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ergebnis {
    pub roh: Datum,
    pub ende: Datum,
    pub werktagsregel: bool,
    pub verschoben: bool,
    /// Übersprungene Tage mit Grund (Sonnabend, Sonntag oder Feiertagsname).
    pub uebersprungen: Vec<(Datum, String)>,
}

/// Fristende mit Begründung.
pub fn berechne(a: &Anfrage) -> Ergebnis {
    let roh = a.roh();
    let ende = fristende(a);
    let uebersprungen = (roh..ende)
        .map(|z| {
            let grund = match crate::feiertage::feiertag_am(a.ort, z) {
                Some(f) => f.name().to_string(),
                None => crate::kalender::wochentag(z).name().to_string(),
            };
            (von_tagen(z), grund)
        })
        .collect();
    Ergebnis {
        roh: von_tagen(roh),
        ende: von_tagen(ende),
        werktagsregel: werktagsregel_gilt(a),
        verschoben: ende != roh,
        uebersprungen,
    }
}
