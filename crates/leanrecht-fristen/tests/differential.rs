//! Differentialtests Rust ↔ Lean.
//!
//! * Grenzfälle: Rust = Sollwert; dieselben Sollwerte beweist Lean in `Faelle.lean`, und die
//!   eingecheckte Datei muss exakt der Falltabelle entsprechen.
//! * Flächenprüfsummen: Rust = `#guard`-Konstanten in `Differential.lean`.
//! * Die allgemeinen Lean-Sätze werden auf großen Bereichen in Rust nachgeprüft.

use std::collections::BTreeSet;
use std::path::PathBuf;

use leanrecht_fristen::faelle::{self, FAELLE, Pruefung};
use leanrecht_fristen::feiertage::{Bundesland, Ort, ist_feiertag, ist_werktag};
use leanrecht_fristen::frist::{
    Anfrage, Dauer, FristArt, POSTMODG_STICHTAG, Rechtsgebiet, bekanntgabe_ao, bekanntgabe_tage_ao,
    fristende, fristende_datum, naechster_werktag, rohes_fristende, werktagsregel_gilt,
};
use leanrecht_fristen::kalender::{Datum, von_tagen, wochentag, zu_tagen};
use leanrecht_fristen::{lean_gen, lean_pruefung, quellen, sweep};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn lean_dir() -> PathBuf {
    repo().join("lean")
}

fn d(j: u64, m: u64, t: u64) -> Datum {
    Datum::new(j, m, t)
}

#[test]
fn faelle_rust_gleich_soll() {
    assert!(FAELLE.len() >= 50, "mindestens 50 Grenzfälle");
    let ids: BTreeSet<_> = FAELLE.iter().map(|f| f.id).collect();
    assert_eq!(ids.len(), FAELLE.len(), "Fall-IDs eindeutig");
    let mut abweichungen = Vec::new();
    for f in FAELLE {
        match f.pruefung {
            Pruefung::Frist { anfrage, roh, ende } => {
                let ist = (von_tagen(anfrage.roh()), fristende_datum(&anfrage));
                if ist != (roh, ende) {
                    abweichungen.push(format!("{}: soll {roh:?}/{ende:?}, ist {ist:?}", f.id));
                }
            }
            Pruefung::Bekanntgabe {
                ort,
                aufgabe,
                bekanntgabe,
                einspruch_ende,
            } => {
                let b = bekanntgabe_ao(ort, aufgabe);
                let e = fristende_datum(&faelle::einspruch(ort, b));
                if (b, e) != (bekanntgabe, einspruch_ende) {
                    abweichungen.push(format!("{}: ist {b:?}/{e:?}", f.id));
                }
            }
        }
    }
    assert!(abweichungen.is_empty(), "{abweichungen:#?}");
}

#[test]
fn faelle_lean_ist_aktuell() {
    let pfad = lean_dir().join(lean_gen::FAELLE_PFAD);
    let eingecheckt = std::fs::read_to_string(&pfad).expect("Faelle.lean lesbar");
    assert!(
        eingecheckt == lean_gen::faelle_lean(),
        "{} veraltet: `cargo run --release -- --emit-lean` ausführen",
        pfad.display()
    );
    let saetze = lean_pruefung::saetze(&eingecheckt);
    let erwartet: Vec<String> = FAELLE.iter().map(lean_gen::satzname).collect();
    assert_eq!(saetze, erwartet);
}

#[test]
fn pruefsummen_gleich_lean_guards() {
    let quelle = std::fs::read_to_string(lean_dir().join("LeanRecht/Fristen/Differential.lean"))
        .expect("Differential.lean lesbar");
    let lean = lean_pruefung::guard_konstanten(&quelle);
    let rust: Vec<(String, u64)> = sweep::alle()
        .iter()
        .map(|&(n, v)| (n.to_string(), v))
        .collect();
    assert_eq!(lean, rust);
    let kernel = lean_pruefung::kernel_konstanten(&quelle);
    assert_eq!(
        kernel.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
        ["kalenderPruefsumme", "osterPruefsumme"]
    );
    for k in &kernel {
        assert!(
            rust.contains(k),
            "Kernel-Satz {k:?} weicht vom Rust-Wert ab"
        );
    }
}

#[test]
fn lean_quellen_sauber_und_vollstaendig() {
    let b = lean_pruefung::pruefe(&lean_dir()).expect("Lean-Module lesbar");
    assert!(b.verstoesse.is_empty(), "{:#?}", b.verstoesse);
    assert_eq!(b.toolchain, "leanprover/lean4:v4.36.0");
    let alle: BTreeSet<&str> = b
        .module
        .iter()
        .flat_map(|m| m.saetze.iter().map(String::as_str))
        .collect();
    for satz in [
        "zuTagen_vonTagen",
        "vonTagen_zuTagen",
        "ostersonntag_ist_sonntag",
        "ostersonntag_2024_bis_2030",
        "werktag_binnen_neun_tagen",
        "fristende_nie_wochenende_oder_feiertag",
        "ereignis_vs_beginn_unterschied",
        "monatsende_kappung_2026_und_2024",
        "bundesland_divergenz_beweis",
        "kommunale_divergenz_bayern",
        "rechtsgebiete_paritaet",
        "vwvfg_31_abs3_satz2",
        "ao_108_abs3_unbedingt",
    ] {
        assert!(alle.contains(satz), "Satz {satz} fehlt");
    }
    let wurzel = std::fs::read_to_string(lean_dir().join("LeanRecht/Fristen.lean")).unwrap();
    assert!(wurzel.contains("\n#pruefe_fristen_achsen\n"));
    assert!(wurzel.contains("#print axioms fristende_nie_wochenende_oder_feiertag"));
    for m in &lean_pruefung::MODULE[..5] {
        let import = format!("import LeanRecht.{}", m.replace('/', "."));
        assert!(wurzel.contains(&import), "{import} fehlt in Fristen.lean");
    }
}

/// Spiegel von `fristende_nie_wochenende_oder_feiertag`, `naechsterWerktag_minimal` und
/// `naechsterWerktag_schranken` über 13 Jahre, 20 Orte, beide Fristarten, alle Dauerformen.
#[test]
fn fristende_werktag_minimal_und_beschraenkt() {
    let dauern = [
        Dauer::Tage(1),
        Dauer::Tage(10),
        Dauer::HALBER_MONAT,
        Dauer::Wochen(1),
        Dauer::Wochen(2),
        Dauer::Monate(1),
        Dauer::VIERTELJAHR,
        Dauer::HALBES_JAHR,
        Dauer::Jahre(1),
    ];
    let mut geprueft = 0u64;
    for o in sweep::pruef_orte() {
        for z in zu_tagen(d(2020, 1, 1))..=zu_tagen(d(2032, 12, 31)) {
            let anker = von_tagen(z);
            for art in [FristArt::Ereignisfrist, FristArt::Beginnfrist] {
                for dauer in dauern {
                    let a = Anfrage::neu(Rechtsgebiet::Bgb, art, anker, dauer, o);
                    let roh = a.roh();
                    let ende = fristende(&a);
                    assert!(ist_werktag(o, ende), "{a:?}");
                    assert!(roh <= ende && ende <= roh + 8, "{a:?}");
                    assert!((roh..ende).all(|k| !ist_werktag(o, k)), "{a:?}");
                    geprueft += 1;
                }
            }
        }
    }
    assert_eq!(geprueft, 20 * 4749 * 2 * 9);
}

/// Spiegel von `werktag_binnen_neun_tagen`: der Suchvorrat von neun Tagen genügt immer.
#[test]
fn werktag_binnen_neun_tagen_1900_bis_2200() {
    for o in sweep::pruef_orte() {
        for z in zu_tagen(d(1900, 1, 1))..=zu_tagen(d(2200, 12, 31)) {
            assert!(
                (0..9).any(|k| ist_werktag(o, z + k)),
                "{o:?} {:?}",
                von_tagen(z)
            );
            assert!(ist_werktag(o, naechster_werktag(o, z)));
        }
    }
}

/// Spiegel von `ereignis_vs_beginn_unterschied` und `ereignis_gleich_beginn_folgetag`.
#[test]
fn ereignis_und_beginnfrist() {
    for z in zu_tagen(d(1999, 1, 1))..=zu_tagen(d(2041, 12, 31)) {
        let anker = von_tagen(z);
        let folgetag = von_tagen(z + 1);
        for n in [1, 2, 3, 7, 14, 30, 365] {
            for dauer in [Dauer::Tage(n), Dauer::Wochen(n)] {
                let e = rohes_fristende(FristArt::Ereignisfrist, anker, dauer);
                assert_eq!(e, rohes_fristende(FristArt::Beginnfrist, anker, dauer) + 1);
                assert_eq!(e, rohes_fristende(FristArt::Beginnfrist, folgetag, dauer));
            }
        }
    }
}

/// Spiegel von `rechtsgebiete_paritaet`, `bgb_193_tatbestand`, `ao_108_abs3_unbedingt`,
/// `zpo_222_abs2_unbedingt`, `vwvfg_31_abs3_satz2` und `leistungszeitraum_ohne_verschiebung`.
#[test]
fn reichweite_der_werktagsregel() {
    for h in [false, true] {
        for v in [false, true] {
            for e in [false, true] {
                let a = |gebiet| Anfrage {
                    erklaerung_oder_leistung: e,
                    hinweis_auf_bestimmten_tag: h,
                    behoerdlicher_leistungszeitraum: v,
                    ..Anfrage::neu(
                        gebiet,
                        FristArt::Ereignisfrist,
                        d(2026, 1, 31),
                        Dauer::Monate(1),
                        Ort::nur_land(Bundesland::BE),
                    )
                };
                assert_eq!(werktagsregel_gilt(&a(Rechtsgebiet::Bgb)), e);
                assert_eq!(werktagsregel_gilt(&a(Rechtsgebiet::Ao)), !v);
                assert!(werktagsregel_gilt(&a(Rechtsgebiet::Zpo)));
                assert_eq!(werktagsregel_gilt(&a(Rechtsgebiet::VwVfG)), !v && !h);
            }
        }
    }
}

fn einspruch(bekanntgabe: Datum, l: Bundesland) -> Datum {
    fristende_datum(&faelle::einspruch(Ort::nur_land(l), bekanntgabe))
}

fn beschwerde(zustellung: Datum, l: Bundesland) -> Datum {
    fristende_datum(&Anfrage::neu(
        Rechtsgebiet::Zpo,
        FristArt::Ereignisfrist,
        zustellung,
        Dauer::Wochen(2),
        Ort::nur_land(l),
    ))
}

/// Dieselben Werte wie `bundesland_divergenz_beweis` in `Bgb187.lean`.
#[test]
fn bundesland_divergenz_wie_lean() {
    use Bundesland::{BE, BY, SN};
    assert_eq!(einspruch(d(2027, 2, 8), BE), d(2027, 3, 9));
    assert_eq!(einspruch(d(2027, 2, 8), BY), d(2027, 3, 8));
    assert_eq!(einspruch(d(2027, 2, 8), SN), d(2027, 3, 8));
    assert_eq!(einspruch(d(2026, 5, 4), BY), d(2026, 6, 5));
    assert_eq!(einspruch(d(2026, 5, 4), BE), d(2026, 6, 4));
    assert_eq!(einspruch(d(2026, 5, 4), SN), d(2026, 6, 4));
    assert_eq!(beschwerde(d(2028, 10, 17), SN), d(2028, 11, 1));
    assert_eq!(beschwerde(d(2028, 10, 17), BE), d(2028, 10, 31));
    assert_eq!(beschwerde(d(2028, 10, 17), BY), d(2028, 10, 31));
    assert_eq!(einspruch(d(2027, 10, 1), BY), d(2027, 11, 2));
    assert_eq!(einspruch(d(2027, 10, 1), BE), d(2027, 11, 1));
    assert_eq!(einspruch(d(2027, 10, 1), SN), d(2027, 11, 1));
    assert_eq!(einspruch(d(2026, 10, 18), SN), d(2026, 11, 19));
    assert_eq!(einspruch(d(2026, 10, 18), BE), d(2026, 11, 18));
    assert_eq!(einspruch(d(2026, 10, 18), BY), d(2026, 11, 18));
    assert_eq!(einspruch(d(2025, 12, 6), BY), d(2026, 1, 7));
    assert_eq!(einspruch(d(2025, 12, 6), BE), d(2026, 1, 6));
    assert_eq!(einspruch(d(2025, 12, 6), SN), d(2026, 1, 6));
    let bg = |l| bekanntgabe_ao(Ort::nur_land(l), d(2025, 10, 27));
    assert_eq!(bg(SN), d(2025, 11, 3));
    assert_eq!(bg(BE), d(2025, 10, 31));
    assert_eq!(bg(BY), d(2025, 10, 31));
    assert_eq!(einspruch(bg(SN), SN), d(2025, 12, 3));
    assert_eq!(einspruch(bg(BE), BE), d(2025, 12, 1));
    assert_eq!(einspruch(bg(BY), BY), d(2025, 12, 1));
}

/// Jedes Land weicht von jedem anderen in mindestens einem Ankertag 2024–2030 ab – außer
/// Länderpaaren mit identischem Feiertagskalender in diesem Zeitraum.
#[test]
fn divergenzmatrix_symmetrisch_und_plausibel() {
    let von = zu_tagen(d(2024, 1, 1));
    let bis = zu_tagen(d(2030, 12, 31));
    let ende =
        |l: Bundesland, z: u64| fristende(&faelle::einspruch(Ort::nur_land(l), von_tagen(z)));
    let abw =
        |a: Bundesland, b: Bundesland| (von..=bis).filter(|&z| ende(a, z) != ende(b, z)).count();
    assert_eq!(abw(Bundesland::BE, Bundesland::BE), 0);
    assert_eq!(
        abw(Bundesland::BY, Bundesland::SN),
        abw(Bundesland::SN, Bundesland::BY)
    );
    // HB, HH, NI, SH haben seit 2018 denselben Kalender.
    assert_eq!(abw(Bundesland::HB, Bundesland::NI), 0);
    assert_eq!(abw(Bundesland::HH, Bundesland::SH), 0);
    assert!(abw(Bundesland::BY, Bundesland::BE) > 0);
    assert!(abw(Bundesland::SN, Bundesland::TH) > 0);
}

#[test]
fn bekanntgabe_ist_werktag_und_nach_drei_oder_vier_tagen() {
    let stichtag = zu_tagen(POSTMODG_STICHTAG);
    for o in sweep::pruef_orte() {
        for z in zu_tagen(d(2024, 1, 1))..=zu_tagen(d(2030, 12, 31)) {
            let tage = bekanntgabe_tage_ao(von_tagen(z));
            assert_eq!(tage, if z < stichtag { 3 } else { 4 });
            let b = zu_tagen(bekanntgabe_ao(o, von_tagen(z)));
            assert!(ist_werktag(o, b));
            assert!(z + tage <= b && b <= z + tage + 8);
        }
    }
}

/// Dieselben Werte wie `bekanntgabe_postmodg_stichtag` in `Bgb187.lean`: 31.12.2024 noch
/// Dreitagesfiktion (Freitag 03.01.2025), 02.01.2025 schon Viertagesfiktion.
#[test]
fn bekanntgabe_postmodg_stichtag_wie_lean() {
    use Bundesland::{BE, BY};
    let bg = |l, a| bekanntgabe_ao(Ort::nur_land(l), a);
    assert_eq!(bekanntgabe_tage_ao(d(2024, 12, 31)), 3);
    assert_eq!(bg(BE, d(2024, 12, 31)), d(2025, 1, 3));
    assert_eq!(wochentag(zu_tagen(d(2025, 1, 3))).name(), "Freitag");
    // Die Viertagesfiktion ergäbe Sonnabend 04.01. ⇒ Montag 06.01.2025.
    assert_eq!(
        von_tagen(naechster_werktag(
            Ort::nur_land(BE),
            zu_tagen(d(2024, 12, 31)) + 4
        )),
        d(2025, 1, 6)
    );
    assert_eq!(bekanntgabe_tage_ao(d(2025, 1, 2)), 4);
    assert_eq!(bg(BE, d(2025, 1, 2)), d(2025, 1, 6));
    assert_eq!(bg(BY, d(2025, 1, 2)), d(2025, 1, 7));
}

#[test]
fn kommunale_feiertage_nur_mit_flag() {
    let by = Ort::nur_land(Bundesland::BY);
    let mh = Ort {
        mariae_himmelfahrt: true,
        ..by
    };
    let augsburg = Ort {
        friedensfest: true,
        ..mh
    };
    for y in 2024..=2030 {
        let z = zu_tagen(d(y, 8, 15));
        assert!(!ist_feiertag(by, z) && ist_feiertag(mh, z));
        let f = zu_tagen(d(y, 8, 8));
        assert!(!ist_feiertag(mh, f) && ist_feiertag(augsburg, f));
    }
}

/// Wortlautanker gegen die amtlichen XML-Dateien (übersprungen, wenn `data/gii` fehlt).
#[test]
fn quellen_wortlaut() {
    let daten = repo().join("data/gii");
    if !daten.join(quellen::GESETZE[0].datei).exists() {
        eprintln!("data/gii fehlt – Wortlautprüfung übersprungen");
        return;
    }
    for g in &quellen::GESETZE {
        let b = quellen::pruefe(&daten, g).expect("XML lesbar");
        let fehler: Vec<_> = b.anker.iter().filter(|a| !a.ok).collect();
        assert!(fehler.is_empty(), "{}: {fehler:#?}", g.kuerzel);
        assert_eq!(b.sha256.len(), 64);
    }
}
