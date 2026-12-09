//! Spiegel der Lean-Theoreme und Stichproben gegen von Hand nachgerechnete Werte.

use leanrecht_transfer::gesetz::{
    ANNAHMEN, BELEGE, GESETZ, N, faktor_f, geringfuegigkeitsgrenze, gesamtsv_satz,
};
use leanrecht_transfer::kurve::{
    PUNKTE, Vorschrift, abschalten, einordnung, episoden, fallen, kurve, monoton,
};
use leanrecht_transfer::lean::gegenproben_ok;
use leanrecht_transfer::modell::{
    Regime, be_satz1, be_satz6, bedarf, emb12_wohnanteil_prozent, est_splitting, est_tarif,
    haushalte, kiz_wohnanteil_eltern, rechne, sv_beitraege, wogg_miete,
};

fn haushalt(id: &str) -> leanrecht_transfer::modell::HaushaltsAnnahme {
    haushalte().into_iter().find(|h| h.id == id).unwrap()
}

/// Spiegel von `estTarif_an_den_grenzen`.
#[test]
fn tarif_an_den_zonengrenzen() {
    let g = &GESETZ;
    let soll = [
        (12_348, 0),
        (12_349, 0),
        (17_799, 1_034),
        (17_800, 1_035),
        (69_878, 18_213),
        (69_879, 18_213),
        (277_825, 105_550),
        (277_826, 105_551),
    ];
    for (x, st) in soll {
        assert_eq!(est_tarif(g, x), st, "zvE {x}");
    }
    assert_eq!(est_splitting(g, 2 * 17_799), 2 * 1_034);
}

/// Spiegel von `estTarif_schritt` (in Lean für alle x bewiesen, hier bis 400 000 € geprüft).
#[test]
fn tarif_monoton_und_sprungfrei() {
    let g = &GESETZ;
    let mut vorher = est_tarif(g, 0);
    for x in 1..=400_000 {
        let jetzt = est_tarif(g, x);
        assert!(
            vorher <= jetzt && jetzt <= vorher + 1,
            "zvE {x}: {vorher} -> {jetzt}"
        );
        vorher = jetzt;
    }
}

#[test]
fn netto_ist_summe_der_komponenten() {
    for h in haushalte() {
        for e in kurve(&GESETZ, &ANNAHMEN, &h) {
            let summe = e.brutto as i128 - e.steuer.monat as i128 - e.sv.summe() as i128
                + (e.grundsicherungsgeld
                    + e.sofortzuschlag
                    + e.wohngeld
                    + e.kinderzuschlag
                    + e.kindergeld) as i128;
            assert_eq!(
                summe, e.netto as i128,
                "Haushalt {}, Brutto {}",
                h.id, e.brutto
            );
            match e.regime {
                Regime::Grundsicherung => {
                    assert_eq!(e.wohngeld + e.kinderzuschlag, 0, "§ 7 WoGG, § 6a BKGG")
                }
                Regime::Vorrang => {
                    assert_eq!(e.grundsicherungsgeld + e.sofortzuschlag, 0, "§ 12a SGB II")
                }
            }
        }
    }
}

#[test]
fn stichproben_von_hand_nachgerechnet() {
    let g = &GESETZ;
    let a = haushalt("A");
    // § 8 Abs. 1a SGB IV: 13,90 · 130 / 3 = 602,33 → 603 €.
    assert_eq!(geringfuegigkeitsgrenze(g), 60_300);
    // Bedarf A: 563 + 36 % · 563 (202,68) + 357 + 740 KdU = 1 862,68 €.
    assert_eq!(bedarf(g, &a), 186_268);
    // WoGG-Miete A (2 Personen, Stufe IV): min(650, 619 + 24,80 Klima) + 142,60 Heizkosten = 786,40 €.
    assert_eq!(wogg_miete(g, &a), 78_640);
    // KiZ-Wohnanteil (DA-KiZ / § 6a Abs. 5 S. 4 BKGG): 77 % von 740 € = 569,80 €.
    assert_eq!(kiz_wohnanteil_eltern(&ANNAHMEN, &a), 56_980);
    assert_eq!(kiz_wohnanteil_eltern(&ANNAHMEN, &haushalt("B")), 69_580);
    // 2 000 € Brutto (Obergrenze Übergangsbereich): volle AN-Beiträge 21,15 % = 423 €.
    let e = rechne(g, &ANNAHMEN, &a, 200_000);
    assert_eq!(e.sv.summe(), 42_300);
    assert_eq!(e.steuer.monat, 1_841);
    assert_eq!(e.wohngeld, 41_700);
    assert_eq!(e.kinderzuschlag, 29_700);
    assert_eq!(e.netto, 253_159);
    // Minijob 10 €: RV-Mindestbeitrag 18,6 % · 175 € − 15 % · 10 € = 31,05 € (§ 163 Abs. 8 SGB VI).
    let m = rechne(g, &ANNAHMEN, &a, 1_000);
    assert_eq!(m.sv.rv, 3_105);
    assert_eq!(m.netto, 188_768 - 2_105);
}

#[test]
fn fallen_und_gegenproben() {
    assert!(gegenproben_ok());
    let alle: Vec<_> = haushalte()
        .iter()
        .flat_map(|h| fallen(&GESETZ, &ANNAHMEN, h))
        .collect();
    assert_eq!(alle.len(), 43);
    let verlust = |id: &str| alle.iter().find(|f| f.id() == id).unwrap().episode.verlust;
    assert_eq!(verlust("A1"), 2_105); // § 163 Abs. 8 SGB VI
    assert_eq!(verlust("A2"), 2_372); // § 72 SGB II
    assert_eq!(verlust("A6"), 2_130); // Kumulation KiZ + Wohngeld, § 21 Nr. 1 WoGG (vorher A8, 20,86 €)
    assert_eq!(verlust("B2"), 4_752); // § 72 SGB II, zwei Kinder
    assert_eq!(verlust("B35"), 526); // § 21 Nr. 1 WoGG (vorher B3)
    assert_eq!(verlust("C2"), 518); // § 21 Nr. 1 WoGG
    for f in &alle {
        assert!(f.episode.verlust > 0 && f.episode.von < f.episode.bis);
        assert!(
            f.episode.erholung.is_some(),
            "{} erholt sich im Gitter",
            f.id()
        );
        assert!(
            !f.schalter.is_empty(),
            "{} hat eine abschaltbare Ursache",
            f.id()
        );
    }
}

/// Spiegel von `fallen_vollstaendig_X`: jeder fallende Schritt liegt in einer Episode.
#[test]
fn fallen_vollstaendig() {
    for h in haushalte() {
        let k = kurve(&GESETZ, &ANNAHMEN, &h);
        let eps = episoden(&k);
        for i in 0..PUNKTE - 1 {
            if k[i + 1].netto < k[i].netto {
                assert!(
                    eps.iter().any(|e| e.von <= i && i < e.erholung.unwrap()),
                    "{} Schritt {i}",
                    h.id
                );
            }
        }
    }
}

/// Ohne die vier Auslöser gibt es auf dem ganzen Gitter keine Falle mehr.
#[test]
fn ohne_ausloeser_keine_fallen() {
    let alle = [
        Vorschrift::Sofortzuschlag,
        Vorschrift::WoggMindestbetrag,
        Vorschrift::KizMinderung,
        Vorschrift::MinijobMindestbemessung,
    ];
    let g = abschalten(&GESETZ, &alle);
    for h in haushalte() {
        let k = kurve(&g, &ANNAHMEN, &h);
        assert!(monoton(&k, 0, PUNKTE - 1), "Haushalt {}", h.id);
    }
}

#[test]
fn nat_semantik() {
    use leanrecht_transfer::gesetz::{rdiv, sub};
    assert_eq!(sub(3, 5), 0);
    assert_eq!(rdiv(5, 10), 1); // 0,5 → 1
    assert_eq!(rdiv(4, 10), 0);
    assert_eq!(rdiv(15, 10), 2);
    let _: N = 0;
}

/// Spiegel von `uebergangsbereich_2026` und `pv_uebergangsbereich_1500`.
#[test]
fn faktor_f_und_bemessungsgrundlagen() {
    let g = &GESETZ;
    assert_eq!(gesamtsv_satz(g, &ANNAHMEN), 4_230);
    assert_eq!(faktor_f(g, &ANNAHMEN), 6_619);
    assert_eq!(be_satz1(g, &ANNAHMEN, 60_300), 39_913);
    assert_eq!(be_satz1(g, &ANNAHMEN, 200_000), 200_000);
    assert_eq!(be_satz6(g, 60_300), 0);
    assert_eq!(be_satz6(g, 200_000), 200_000);
    assert_eq!(be_satz1(g, &ANNAHMEN, 150_000), 142_703);
    assert_eq!(be_satz6(g, 150_000), 128_418);
    // § 2 Abs. 2 S. 6 BVV: Kinderlosenzuschlag 0,6 % auf die BE nach § 20 Abs. 2a S. 1 SGB IV.
    assert_eq!(
        sv_beitraege(g, &ANNAHMEN, &haushalt("C"), 150_000).pv,
        2_312 + 856
    );
    assert_eq!(
        sv_beitraege(g, &ANNAHMEN, &haushalt("A"), 150_000).pv,
        2_312
    );
    // § 2 Abs. 2 S. 7 BVV: Abschlag 0,25 % auf die BE nach S. 6, getrennt gerundet.
    assert_eq!(
        sv_beitraege(g, &ANNAHMEN, &haushalt("B"), 150_000).pv,
        2_312 - 321
    );
    for h in haushalte() {
        for ae in (60_400..=200_000).step_by(100) {
            assert!(
                be_satz1(g, &ANNAHMEN, ae) >= be_satz6(g, ae),
                "BE S. 1 ≥ BE S. 6 bei {ae}"
            );
        }
        let _ = h;
    }
}

/// Spiegel von `kizWohnanteil_tabelle_emb12`: DA-KiZ-Tabelle = gerundetes Verhältnis des 12. Berichts.
#[test]
fn da_kiz_tabelle_aus_emb12() {
    for n in 1..=5 {
        assert_eq!(
            ANNAHMEN.kiz_wohnanteil_prozent_alleinstehend[n - 1],
            emb12_wohnanteil_prozent(&ANNAHMEN, 1, n as N)
        );
        assert_eq!(
            ANNAHMEN.kiz_wohnanteil_prozent_paar[n - 1],
            emb12_wohnanteil_prozent(&ANNAHMEN, 2, n as N)
        );
    }
}

/// Spiegel von `kinderzuschlag_volle_euro` (§ 11 Abs. 2 BKGG).
#[test]
fn kinderzuschlag_in_vollen_euro() {
    for h in haushalte() {
        for e in kurve(&GESETZ, &ANNAHMEN, &h) {
            assert_eq!(
                e.kiz_berechnet % 100,
                0,
                "Haushalt {}, Brutto {}",
                h.id,
                e.brutto
            );
        }
    }
}

/// Einordnung: Minijob- und Regimewechsel-Fallen sind bedingt, die übrigen Neubewilligungsvergleiche;
/// jede Voraussetzung verweist auf einen in der XML geprüften Beleg.
#[test]
fn fallen_einordnung() {
    for h in haushalte() {
        let k = kurve(&GESETZ, &ANNAHMEN, &h);
        for f in fallen(&GESETZ, &ANNAHMEN, &h) {
            let e = einordnung(&f, &k);
            let normen: Vec<&str> = e.voraussetzungen.iter().map(|v| v.norm).collect();
            match f.id().as_str() {
                "A1" | "B1" | "C1" => {
                    assert_eq!(e.klassifikation, "bedingt");
                    assert_eq!(normen, ["§ 6 Abs. 1b SGB VI"]);
                }
                "A2" | "B2" => {
                    assert_eq!(e.klassifikation, "bedingt");
                    assert!(
                        normen.contains(&"§ 12a Satz 2 Nr. 2 SGB II")
                            && normen.contains(&"§ 6a Abs. 1a BKGG")
                    );
                }
                "B35" | "C2" => assert_eq!(normen, ["§ 27 Abs. 2 WoGG"]),
                id => {
                    assert_eq!(e.klassifikation, "neubewilligungsvergleich", "{id}");
                    for n in ["§ 6a Abs. 7 BKGG", "§ 6a Abs. 8 BKGG", "§ 6a Abs. 3 BKGG"] {
                        assert!(normen.contains(&n), "{id}: {n}");
                    }
                }
            }
            for v in &e.voraussetzungen {
                assert!(
                    BELEGE.iter().any(|b| b.parameter == v.beleg),
                    "{}: Beleg {} fehlt",
                    f.id(),
                    v.beleg
                );
            }
        }
    }
}
