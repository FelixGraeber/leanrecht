//! Kurven auf dem 10-€-Gitter, Grenzbelastung und Transferentzugsraten-Fallen.
//!
//! Eine Falle ist eine Drawdown-Episode der Nettokurve: Ausgehend vom laufenden Maximum
//! (`von`) fällt das Haushaltsnetto bei steigendem Brutto unter diesen Wert, erreicht bei `bis`
//! sein Minimum und erst bei `erholung` wieder den Ausgangswert. Genau diese Definition prüft
//! `IstFalle` in `lean/LeanRecht/Transfer.lean` im Kernel.

use crate::gesetz::{AnnahmeParameter, Gesetz, N};
use crate::modell::{Ergebnis, HaushaltsAnnahme, Regime, rechne};

/// Gitterweite: 10 Euro in Cent.
pub const SCHRITT: N = 1_000;
/// Gitterpunkte 0, 10, …, 6 000 Euro.
pub const PUNKTE: usize = 601;

pub fn kurve(g: &Gesetz, a: &AnnahmeParameter, h: &HaushaltsAnnahme) -> Vec<Ergebnis> {
    (0..PUNKTE)
        .map(|i| rechne(g, a, h, i as N * SCHRITT))
        .collect()
}

/// Zeile des Lean-Gitters (`komponenten` in Lean, Brutto vorangestellt).
pub fn gitterzeile(e: &Ergebnis) -> [N; 9] {
    [
        e.brutto,
        e.steuer.monat,
        e.sv.summe(),
        e.grundsicherungsgeld,
        e.sofortzuschlag,
        e.wohngeld,
        e.kinderzuschlag,
        e.kindergeld,
        e.netto,
    ]
}

/// Prüfsumme wie `pruefsumme` in Lean: Polynom-Hash modulo 2^61 − 1 über alle Gitterwerte.
pub const PRUEF_MODUL: N = 2_305_843_009_213_693_951;
pub const PRUEF_BASIS: N = 1_000_003;

pub fn pruefsumme(k: &[Ergebnis]) -> N {
    k.iter()
        .flat_map(gitterzeile)
        .fold(0, |acc, v| (acc * PRUEF_BASIS + v) % PRUEF_MODUL)
}

/// Grenzbelastung (Rückwärtsdifferenz) am Gitterpunkt `i > 0` in Zehntelprozent:
/// `(Δbrutto − Δnetto) / Δbrutto`, bei Δbrutto = 10 € exakt mit einer Nachkommastelle.
pub fn grenzbelastung_promille(k: &[Ergebnis], i: usize) -> Option<i128> {
    if i == 0 {
        return None;
    }
    let dn = k[i].netto as i128 - k[i - 1].netto as i128;
    let db = SCHRITT as i128;
    // (db - dn) / db · 1000 ‰; db = 1000 Cent, also genau (db - dn).
    Some((db - dn) * 1000 / db)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Episode {
    /// Gitterindizes (Brutto = Index · 10 €).
    pub von: usize,
    pub bis: usize,
    /// Erster Index mit netto ≥ netto(von); `None`, wenn das Gitter vorher endet.
    pub erholung: Option<usize>,
    /// netto(von) − netto(bis), Cent.
    pub verlust: N,
}

/// Alle Drawdown-Episoden der Nettokurve (laufendes Maximum, Gleichstand verschiebt den Gipfel).
pub fn episoden(k: &[Ergebnis]) -> Vec<Episode> {
    let n: Vec<N> = k.iter().map(|e| e.netto).collect();
    let mut out = Vec::new();
    let mut gipfel = 0usize;
    let mut i = 1usize;
    while i < n.len() {
        if n[i] >= n[gipfel] {
            gipfel = i;
            i += 1;
            continue;
        }
        let mut j = i;
        while j < n.len() && n[j] < n[gipfel] {
            j += 1;
        }
        let erholung = if j < n.len() { Some(j) } else { None };
        let mut bis = i;
        for t in i..j {
            if n[t] < n[bis] {
                bis = t;
            }
        }
        out.push(Episode {
            von: gipfel,
            bis,
            erholung,
            verlust: n[gipfel] - n[bis],
        });
        match erholung {
            Some(e) => {
                gipfel = e;
                i = e + 1;
            }
            None => break,
        }
    }
    out
}

/// Abschaltbare Vorschriften für Gegenproben.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vorschrift {
    /// § 72 SGB II: Sofortzuschlag nur bei Grundsicherungsgeld.
    Sofortzuschlag,
    /// § 21 Nr. 1 WoGG: kein Wohngeld unter 10 Euro.
    WoggMindestbetrag,
    /// § 6a Abs. 6 BKGG: Minderung des Kinderzuschlags um 45 % des Elterneinkommens.
    KizMinderung,
    /// § 163 Abs. 8 SGB VI: Mindestbemessungsgrundlage 175 Euro für die RV im Minijob.
    MinijobMindestbemessung,
}

impl Vorschrift {
    pub fn zitat(self) -> &'static str {
        match self {
            Vorschrift::Sofortzuschlag => "§ 72 SGB II",
            Vorschrift::WoggMindestbetrag => "§ 21 Nr. 1 WoGG",
            Vorschrift::KizMinderung => "§ 6a Abs. 6 BKGG",
            Vorschrift::MinijobMindestbemessung => "§ 163 Abs. 8 SGB VI",
        }
    }
    /// Name der Lean-Funktion, die die Vorschrift abschaltet.
    pub fn lean(self) -> &'static str {
        match self {
            Vorschrift::Sofortzuschlag => "ohneSofortzuschlag",
            Vorschrift::WoggMindestbetrag => "ohneWoggMindestbetrag",
            Vorschrift::KizMinderung => "ohneKizMinderung",
            Vorschrift::MinijobMindestbemessung => "ohneMinijobMindestbemessung",
        }
    }
    pub fn abschalten(self, g: &Gesetz) -> Gesetz {
        match self {
            Vorschrift::Sofortzuschlag => Gesetz {
                sofortzuschlag: 0,
                ..g.clone()
            },
            Vorschrift::WoggMindestbetrag => Gesetz {
                wogg_mindestbetrag: 0,
                ..g.clone()
            },
            Vorschrift::KizMinderung => Gesetz {
                kiz_minderung_prozent: 0,
                ..g.clone()
            },
            Vorschrift::MinijobMindestbemessung => Gesetz {
                minijob_rv_mindest: 0,
                ..g.clone()
            },
        }
    }
}

pub fn abschalten(g: &Gesetz, v: &[Vorschrift]) -> Gesetz {
    v.iter().fold(g.clone(), |acc, x| x.abschalten(&acc))
}

/// Größter Rückgang der Nettokurve gegenüber dem laufenden Maximum auf `[von, bis_einschl]`.
pub fn max_drawdown(k: &[Ergebnis], von: usize, bis_einschl: usize) -> N {
    let mut max = k[von].netto;
    let mut dd = 0;
    for e in &k[von..=bis_einschl] {
        max = max.max(e.netto);
        dd = dd.max(max - e.netto);
    }
    dd
}

/// `true`, wenn die Nettokurve auf `[von, bis_einschl]` nirgends fällt.
pub fn monoton(k: &[Ergebnis], von: usize, bis_einschl: usize) -> bool {
    (von..bis_einschl).all(|i| k[i].netto <= k[i + 1].netto)
}

/// Komponentenzerlegung der Nettoänderung zwischen zwei Gitterpunkten (Cent, vorzeichenbehaftet).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Zerlegung {
    pub brutto: i128,
    pub steuern: i128,
    pub sozialabgaben: i128,
    pub grundsicherungsgeld: i128,
    pub sofortzuschlag: i128,
    pub wohngeld: i128,
    pub kinderzuschlag: i128,
    pub kindergeld: i128,
    pub netto: i128,
}

pub fn zerlegung(a: &Ergebnis, b: &Ergebnis) -> Zerlegung {
    let d = |x: N, y: N| y as i128 - x as i128;
    Zerlegung {
        brutto: d(a.brutto, b.brutto),
        steuern: d(a.steuer.monat, b.steuer.monat),
        sozialabgaben: d(a.sv.summe(), b.sv.summe()),
        grundsicherungsgeld: d(a.grundsicherungsgeld, b.grundsicherungsgeld),
        sofortzuschlag: d(a.sofortzuschlag, b.sofortzuschlag),
        wohngeld: d(a.wohngeld, b.wohngeld),
        kinderzuschlag: d(a.kinderzuschlag, b.kinderzuschlag),
        kindergeld: d(a.kindergeld, b.kindergeld),
        netto: d(a.netto, b.netto),
    }
}

/// Auslösende Vorschriften einer Episode, aus den Komponenten der Gitterschritte abgeleitet.
pub fn ursachen(g: &Gesetz, k: &[Ergebnis], ep: &Episode) -> (Vec<&'static str>, Vec<Vorschrift>) {
    let mut zitate: Vec<&'static str> = Vec::new();
    let mut schalter: Vec<Vorschrift> = Vec::new();
    let push = |z: &'static str, zs: &mut Vec<&'static str>| {
        if !zs.contains(&z) {
            zs.push(z)
        }
    };
    for t in ep.von + 1..=ep.bis {
        let (p, q) = (&k[t - 1], &k[t]);
        if q.netto >= p.netto {
            continue;
        }
        if q.brutto < g.minijob_rv_mindest && q.sv.rv > p.sv.rv {
            // RV-Mindestbeitrag im Minijob: Arbeitnehmeranteil 18,6 % von 175 € minus 15 % des Entgelts.
            push("§ 163 Abs. 8 SGB VI", &mut zitate);
            push("§ 168 Abs. 1 Nr. 1b SGB VI", &mut zitate);
            if !schalter.contains(&Vorschrift::MinijobMindestbemessung) {
                schalter.push(Vorschrift::MinijobMindestbemessung);
            }
        }
        if p.regime == Regime::Grundsicherung && q.regime == Regime::Vorrang {
            push("§ 12a SGB II", &mut zitate);
            if p.sofortzuschlag > 0 {
                push("§ 72 SGB II", &mut zitate);
                if !schalter.contains(&Vorschrift::Sofortzuschlag) {
                    schalter.push(Vorschrift::Sofortzuschlag);
                }
            }
        }
        if p.regime == Regime::Vorrang && q.regime == Regime::Vorrang {
            if p.kinderzuschlag > q.kinderzuschlag {
                push("§ 6a Abs. 6 BKGG", &mut zitate);
                if !schalter.contains(&Vorschrift::KizMinderung) {
                    schalter.push(Vorschrift::KizMinderung);
                }
            }
            if p.wohngeld > q.wohngeld {
                if q.wohngeld == 0 && q.wohngeld_berechnet.gerundet > 0 {
                    push("§ 21 Nr. 1 WoGG", &mut zitate);
                    if !schalter.contains(&Vorschrift::WoggMindestbetrag) {
                        schalter.push(Vorschrift::WoggMindestbetrag);
                    }
                } else {
                    push("§ 19 Abs. 1 WoGG", &mut zitate);
                    push("Anlage 3 Nr. 3 WoGG", &mut zitate);
                }
            }
            if p.steuer.monat < q.steuer.monat {
                push("§ 32a Abs. 1 EStG", &mut zitate);
            }
            if p.sv.summe() < q.sv.summe() {
                if q.brutto <= 200_000 {
                    push("§ 20 Abs. 2a SGB IV, § 2 Abs. 2 BVV", &mut zitate);
                } else {
                    push(
                        "§ 241 SGB V, § 55 SGB XI, § 341 SGB III, RVBeitrSBek 2026",
                        &mut zitate,
                    );
                }
            }
        }
    }
    (zitate, schalter)
}

#[derive(Clone, Debug)]
pub struct Gegenprobe {
    pub abgeschaltet: Vec<Vorschrift>,
    /// Größter verbleibender Rückgang auf `[von, erholung]` mit abgeschalteten Vorschriften (Cent).
    pub verbleibender_verlust: N,
}

#[derive(Clone, Debug)]
pub struct Falle {
    pub haushalt: &'static str,
    pub nr: usize,
    pub episode: Episode,
    pub zerlegung: Zerlegung,
    pub ursachen: Vec<&'static str>,
    pub schalter: Vec<Vorschrift>,
    pub gegenproben: Vec<Gegenprobe>,
}

impl Falle {
    pub fn id(&self) -> String {
        format!("{}{}", self.haushalt, self.nr)
    }
    /// Lean-Theorem, das die Episode im Kernel nachrechnet.
    pub fn lean_theorem(&self) -> String {
        format!("LeanRecht.Transfer.falle_{}", self.id())
    }
    pub fn lean_gegenprobe(&self) -> String {
        format!("LeanRecht.Transfer.falle_{}_gegenprobe", self.id())
    }
    pub fn lean_ursache(&self) -> String {
        format!("LeanRecht.Transfer.falle_{}_ursache", self.id())
    }
    /// Ende des Prüfbereichs (Erholung oder Gitterende), Gitterindex.
    pub fn ende(&self) -> usize {
        self.episode.erholung.unwrap_or(PUNKTE - 1)
    }
}

pub fn fallen(g: &Gesetz, a: &AnnahmeParameter, h: &HaushaltsAnnahme) -> Vec<Falle> {
    let k = kurve(g, a, h);
    episoden(&k)
        .into_iter()
        .enumerate()
        .map(|(idx, ep)| {
            let (ursachen, schalter) = ursachen(g, &k, &ep);
            let ende = ep.erholung.unwrap_or(PUNKTE - 1);
            let mut kombis: Vec<Vec<Vorschrift>> = schalter.iter().map(|v| vec![*v]).collect();
            if schalter.len() > 1 {
                kombis.push(schalter.clone());
            }
            let gegenproben = kombis
                .into_iter()
                .map(|vs| {
                    let k2 = kurve(&abschalten(g, &vs), a, h);
                    Gegenprobe {
                        verbleibender_verlust: max_drawdown(&k2, ep.von, ende),
                        abgeschaltet: vs,
                    }
                })
                .collect();
            Falle {
                haushalt: h.id,
                nr: idx + 1,
                zerlegung: zerlegung(&k[ep.von], &k[ep.bis]),
                episode: ep,
                ursachen,
                schalter,
                gegenproben,
            }
        })
        .collect()
}

/// Rechtliche Einordnung einer Falle: unter welchen gesetzlichen Bedingungen der Rückgang eintritt.
#[derive(Clone, Debug)]
pub struct Voraussetzung {
    pub norm: &'static str,
    pub bedingung: &'static str,
    /// `parameter` des Belegs in [`crate::gesetz::BELEGE`], der den Normtext in der XML nachweist.
    pub beleg: &'static str,
}

#[derive(Clone, Debug)]
pub struct Einordnung {
    /// `bedingt`: tritt nur bei einer bestimmten Wahl oder Ausgangslage ein;
    /// `neubewilligungsvergleich`: Querschnittsvergleich zweier Neufestsetzungen.
    pub klassifikation: &'static str,
    pub voraussetzungen: Vec<Voraussetzung>,
}

pub fn einordnung(f: &Falle, k: &[Ergebnis]) -> Einordnung {
    let mut v = Vec::new();
    let mut klassifikation = "neubewilligungsvergleich";
    if f.schalter.contains(&Vorschrift::MinijobMindestbemessung) {
        klassifikation = "bedingt";
        v.push(Voraussetzung {
            norm: "§ 6 Abs. 1b SGB VI",
            bedingung: "Nur ohne Befreiungsantrag: Der Minijobber bleibt rentenversicherungspflichtig und trägt die Differenz zum Mindestbeitrag auf 175 € (§ 163 Abs. 8, § 168 Abs. 1 Nr. 1b SGB VI). Mit Befreiung auf Antrag entfällt der Arbeitnehmeranteil und mit ihm die Falle.",
            beleg: "Minijob RV-Befreiung auf Antrag",
        });
    }
    if f.schalter.contains(&Vorschrift::Sofortzuschlag) {
        klassifikation = "bedingt";
        v.push(Voraussetzung {
            norm: "§ 12a Satz 2 Nr. 2 SGB II",
            bedingung: "Vergleich eines bestehenden SGB-II-Haushalts mit dem Wechsel in Kinderzuschlag und Wohngeld; die Pflicht zum Wechsel besteht nur, wenn die vorrangigen Leistungen die Hilfebedürftigkeit aller Mitglieder für mindestens drei zusammenhängende Monate beseitigen.",
            beleg: "Vorrang Wohngeld/Kinderzuschlag",
        });
        v.push(Voraussetzung {
            norm: "§ 6a Abs. 1a BKGG",
            bedingung: "Nicht modelliert: Fehlen mit Kinderzuschlag und Wohngeld höchstens 100 €, kann der Haushalt ohne SGB-II-Antrag Kinderzuschlag erhalten; wer diesen Weg wählt, bezieht unterhalb des Wechselpunkts weder Grundsicherungsgeld noch Sofortzuschlag, und die Falle entfällt für ihn.",
            beleg: "KiZ erweiterter Zugang",
        });
        v.push(Voraussetzung {
            norm: "§ 72 SGB II, § 6a Abs. 2 Satz 4 BKGG",
            bedingung: "Der Rückgang ist allein der Wegfall des SGB-II-Sofortzuschlags (25 € je Kind) am Wechselpunkt (Satz regimewechsel_ohne_sofortzuschlag). Der Kinderzuschlag-Höchstbetrag von 297 € enthält den Sofortzuschlag von 25 € bereits; er wird nicht doppelt gezählt.",
            beleg: "KiZ-Sofortzuschlag im Höchstbetrag",
        });
    }
    let (p, q) = (&k[f.episode.von], &k[f.episode.bis]);
    let wohngeld = p.wohngeld > q.wohngeld && p.regime == Regime::Vorrang;
    let kiz = p.kinderzuschlag > 0 && p.regime == Regime::Vorrang;
    if wohngeld {
        v.push(Voraussetzung {
            norm: "§ 27 Abs. 2 WoGG",
            bedingung: "Vergleich zweier jeweils neu festgesetzter Wohngeldansprüche. Im laufenden Bewilligungszeitraum wird von Amts wegen erst neu entschieden, wenn das Gesamteinkommen um mehr als 15 % steigt; eine Lohnerhöhung um 10 € ändert das bewilligte Wohngeld bis dahin nicht.",
            beleg: "Wohngeld-Neuentscheidung bei Einkommensanstieg",
        });
    }
    if kiz {
        v.push(Voraussetzung {
            norm: "§ 6a Abs. 7 BKGG",
            bedingung: "Kinderzuschlag wird für sechs Monate bewilligt; Änderungen im laufenden Bewilligungszeitraum bleiben unberücksichtigt. Der Rückgang zeigt sich erst bei der nächsten Neubewilligung.",
            beleg: "KiZ keine Änderung im Bewilligungszeitraum",
        });
        v.push(Voraussetzung {
            norm: "§ 6a Abs. 8 BKGG",
            bedingung: "Maßgeblich ist der Durchschnitt des Einkommens der sechs Monate vor Beginn des Bewilligungszeitraums; das Modell setzt dieses Einkommen gleich dem konstanten Monatsentgelt des Gitterpunkts.",
            beleg: "KiZ Einkommensdurchschnitt",
        });
        v.push(Voraussetzung {
            norm: "§ 6a Abs. 3 BKGG",
            bedingung: "Annahme: Kinder ohne eigenes Einkommen (kein Unterhalt, keine Unterhaltsvorschussleistung); sonst minderten 45 % des Kindeseinkommens den Kinderzuschlag und die Fallen verschöben sich.",
            beleg: "KiZ Einkommen des Kindes",
        });
    }
    Einordnung {
        klassifikation,
        voraussetzungen: v,
    }
}
