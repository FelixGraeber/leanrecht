//! Calculators behind the MCP tools `berechne_frist` and `transfer_2026_check`. Both call the
//! Rust mirrors of the Lean 4 models (`leanrecht-fristen`, `leanrecht-transfer`) unchanged, so
//! every answer is the value the Lean kernel checks.

use anyhow::{Result, anyhow, bail, ensure};
use serde_json::{Value, json};

use leanrecht_fristen::feiertage::{Bundesland, Ort, feiertag_am};
use leanrecht_fristen::frist::{
    Anfrage, Dauer, FristArt, POSTMODG_STICHTAG, Rechtsgebiet, bekanntgabe_ao, bekanntgabe_tage_ao,
    berechne,
};
use leanrecht_fristen::kalender::{Datum, wochentag, zu_tagen};
use leanrecht_transfer::gesetz::{ANNAHMEN, GESETZ, N};
use leanrecht_transfer::kurve::{self, PUNKTE, SCHRITT};
use leanrecht_transfer::modell::{self, Ergebnis, Regime};

/// Years the holiday law is modelled for (Tag der Deutschen Einheit since 1990, no
/// 17 June before; later changes are unknown).
pub const FRIST_JAHRE: std::ops::RangeInclusive<u64> = 1991..=2199;

/// `JJJJ-MM-TT` or `TT.MM.JJJJ`.
pub fn datum_lesen(s: &str) -> Result<Datum> {
    let s = s.trim();
    let d = if let Some(d) = Datum::parse_iso(s) {
        d
    } else {
        let teile: Vec<&str> = s.split('.').collect();
        let zahl = |t: &str| t.trim().parse::<u64>().ok();
        match teile.as_slice() {
            [t, m, j] => match (zahl(t), zahl(m), zahl(j)) {
                (Some(t), Some(m), Some(j)) => Datum::new(j, m, t),
                _ => bail!("Datum „{s}“ nicht lesbar (JJJJ-MM-TT oder TT.MM.JJJJ)"),
            },
            _ => bail!("Datum „{s}“ nicht lesbar (JJJJ-MM-TT oder TT.MM.JJJJ)"),
        }
    };
    ensure!(d.gueltig(), "„{s}“ ist kein gültiges Kalenderdatum");
    ensure!(
        FRIST_JAHRE.contains(&d.jahr),
        "Jahr {} außerhalb des modellierten Bereichs {}–{}",
        d.jahr,
        FRIST_JAHRE.start(),
        FRIST_JAHRE.end()
    );
    Ok(d)
}

fn text<'a>(a: &'a Value, name: &str) -> Option<&'a str> {
    a.get(name)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn schalter(a: &Value, name: &str, standard: bool) -> Result<bool> {
    match a.get(name) {
        None | Some(Value::Null) => Ok(standard),
        Some(Value::Bool(b)) => Ok(*b),
        Some(v) => bail!("Argument „{name}“ muss true oder false sein, nicht {v}"),
    }
}

fn tag_json(d: Datum) -> Value {
    json!({
        "datum": d.iso(),
        "deutsch": d.deutsch(),
        "wochentag": wochentag(zu_tagen(d)).name(),
    })
}

/// `berechne_frist`: end of a period under §§ 187–193 BGB, § 108 AO, § 222 ZPO or § 31 VwVfG,
/// optionally after the postal notification fiction of § 122 Abs. 2 Nr. 1 AO.
pub fn berechne_frist(a: &Value) -> Result<(String, Value)> {
    let land_roh = text(a, "land").ok_or_else(|| anyhow!("Argument „land“ fehlt"))?;
    let land = Bundesland::von_kuerzel(&land_roh.to_uppercase()).ok_or_else(|| {
        anyhow!(
            "Unbekanntes Land „{land_roh}“ (erwartet: {})",
            Bundesland::ALLE.map(Bundesland::kuerzel).join(", ")
        )
    })?;
    let ort = Ort {
        land,
        mariae_himmelfahrt: schalter(a, "mariae_himmelfahrt", false)?,
        friedensfest: schalter(a, "friedensfest", false)?,
        fronleichnam: schalter(a, "fronleichnam", false)?,
    };
    let aufgabe = text(a, "aufgabe_zur_post").map(datum_lesen).transpose()?;
    let gebiet = match text(a, "rechtsgebiet").map(str::to_uppercase).as_deref() {
        None if aufgabe.is_some() => Rechtsgebiet::Ao,
        None | Some("BGB") => Rechtsgebiet::Bgb,
        Some("AO") => Rechtsgebiet::Ao,
        Some("ZPO") => Rechtsgebiet::Zpo,
        Some("VWVFG") => Rechtsgebiet::VwVfG,
        Some(x) => bail!("Unbekanntes Rechtsgebiet „{x}“ (BGB, AO, ZPO, VwVfG)"),
    };
    let art = match text(a, "fristart").map(str::to_lowercase).as_deref() {
        None | Some("ereignis") | Some("ereignisfrist") => FristArt::Ereignisfrist,
        Some("beginn") | Some("beginnfrist") => FristArt::Beginnfrist,
        Some(x) => bail!("Unbekannte Fristart „{x}“ (ereignis, beginn)"),
    };
    let n = a
        .get("dauer")
        .and_then(Value::as_u64)
        .ok_or_else(|| anyhow!("Argument „dauer“ fehlt (ganze Zahl ≥ 1)"))?;
    ensure!((1..=1200).contains(&n), "Dauer {n} außerhalb von 1–1200");
    let dauer = match text(a, "einheit").map(str::to_lowercase).as_deref() {
        Some("tage") | Some("tag") => Dauer::Tage(n),
        Some("wochen") | Some("woche") => Dauer::Wochen(n),
        Some("monate") | Some("monat") => Dauer::Monate(n),
        Some("jahre") | Some("jahr") => Dauer::Jahre(n),
        None => bail!("Argument „einheit“ fehlt (tage, wochen, monate, jahre)"),
        Some(x) => bail!("Unbekannte Einheit „{x}“ (tage, wochen, monate, jahre)"),
    };

    let (anker, bekanntgabe) = match aufgabe {
        Some(post) => {
            ensure!(
                gebiet == Rechtsgebiet::Ao,
                "aufgabe_zur_post modelliert § 122 Abs. 2 Nr. 1 AO und setzt rechtsgebiet AO voraus"
            );
            ensure!(
                art == FristArt::Ereignisfrist,
                "Nach Bekanntgabe läuft eine Ereignisfrist (§ 187 Abs. 1 BGB)"
            );
            ensure!(
                text(a, "startdatum").is_none(),
                "Entweder startdatum oder aufgabe_zur_post angeben, nicht beides"
            );
            let tage = bekanntgabe_tage_ao(post);
            let b = bekanntgabe_ao(ort, post);
            (
                b,
                Some(json!({
                    "aufgabe_zur_post": post.iso(),
                    "fiktion_tage": tage,
                    "postmodg_stichtag": POSTMODG_STICHTAG.iso(),
                    "norm": if tage == 3 {
                        "§ 122 Abs. 2 Nr. 1 AO a. F. (Aufgabe bis 31.12.2024: dritter Tag)"
                    } else {
                        "§ 122 Abs. 2 Nr. 1 AO i. d. F. des PostModG (Aufgabe ab 01.01.2025: vierter Tag)"
                    },
                    "verschiebung": "§ 108 Abs. 3 AO",
                    "bekanntgabe": tag_json(b),
                    "lean": format!(
                        "bekanntgabeAO ({}) ⟨{}, {}, {}⟩ = ⟨{}, {}, {}⟩",
                        ort.lean(), post.jahr, post.monat, post.tag, b.jahr, b.monat, b.tag
                    ),
                })),
            )
        }
        None => {
            let s = text(a, "startdatum")
                .ok_or_else(|| anyhow!("Argument „startdatum“ oder „aufgabe_zur_post“ fehlt"))?;
            (datum_lesen(s)?, None)
        }
    };

    let anfrage = Anfrage {
        erklaerung_oder_leistung: schalter(a, "erklaerung_oder_leistung", true)?,
        hinweis_auf_bestimmten_tag: schalter(a, "hinweis_auf_bestimmten_tag", false)?,
        behoerdlicher_leistungszeitraum: schalter(a, "behoerdlicher_leistungszeitraum", false)?,
        ..Anfrage::neu(gebiet, art, anker, dauer, ort)
    };
    let e = berechne(&anfrage);
    ensure!(
        FRIST_JAHRE.contains(&e.ende.jahr),
        "Fristende {} außerhalb des modellierten Bereichs",
        e.ende.iso()
    );
    let uebersprungen: Vec<Value> = e
        .uebersprungen
        .iter()
        .map(|(d, grund)| json!({ "datum": d.iso(), "grund": grund }))
        .collect();
    let feiertag_am_ende = feiertag_am(ort, zu_tagen(e.ende)).map(|f| f.name());
    let ende = tag_json(e.ende);
    let zusammenfassung = format!(
        "Fristende: {}, {} ({}{}).",
        ende["wochentag"].as_str().unwrap_or_default(),
        e.ende.deutsch(),
        if e.verschoben {
            format!(
                "rechnerisch {}, verschoben nach {}",
                e.roh.deutsch(),
                gebiet.werktagsnorm()
            )
        } else {
            format!("{}, {}", art.norm(), dauer.text())
        },
        if feiertag_am_ende.is_some() {
            " – Achtung: Feiertag"
        } else {
            ""
        }
    );
    Ok((
        zusammenfassung,
        json!({
            "rechtsgebiet": gebiet.kuerzel(),
            "fristart": if art == FristArt::Ereignisfrist { "ereignis" } else { "beginn" },
            "fristbeginn_norm": art.norm(),
            "dauer": dauer.text(),
            "ort": { "land": land.kuerzel(), "name": land.name(), "bezeichnung": ort.bezeichnung() },
            "bekanntgabe": bekanntgabe,
            "anker": tag_json(anker),
            "rohes_fristende": tag_json(e.roh),
            "fristende": ende,
            "werktagsregel": e.werktagsregel,
            "werktagsnorm": gebiet.werktagsnorm(),
            "verschoben": e.verschoben,
            "uebersprungen": uebersprungen,
            "lean": {
                "anfrage": anfrage.lean(),
                "satz": format!(
                    "fristendeDatum {} = ⟨{}, {}, {}⟩",
                    anfrage.lean(), e.ende.jahr, e.ende.monat, e.ende.tag
                ),
                "modul": "LeanRecht.Fristen",
                "hinweis": "Die Aussage ist per `decide +kernel` im Lean-Kernel prüfbar; der Rust-Kern ist differentiell gegen Lean und ein unabhängiges Python-Orakel geprüft.",
            },
        }),
    ))
}

fn euro(cent: N) -> f64 {
    cent as f64 / 100.0
}

fn regime(r: Regime) -> &'static str {
    match r {
        Regime::Grundsicherung => "grundsicherungsgeld",
        Regime::Vorrang => "vorrang",
    }
}

fn aufschluesselung(e: &Ergebnis) -> Value {
    json!({
        "brutto": euro(e.brutto),
        "steuern": euro(e.steuer.monat),
        "sozialabgaben": euro(e.sv.summe()),
        "grundsicherungsgeld": euro(e.grundsicherungsgeld),
        "davon_sofortzuschlag": euro(e.sofortzuschlag),
        "wohngeld": euro(e.wohngeld),
        "kinderzuschlag": euro(e.kinderzuschlag),
        "kindergeld": euro(e.kindergeld),
        "netto": euro(e.netto),
        "regime": regime(e.regime),
    })
}

/// `transfer_2026_check`: household net income at a gross wage under the 2026 law, the marginal
/// burden over the last 10 € and the proved traps (net falls although gross rises) nearby.
pub fn transfer_2026_check(a: &Value) -> Result<(String, Value)> {
    let id = text(a, "haushalt")
        .ok_or_else(|| anyhow!("Argument „haushalt“ fehlt (A, B oder C)"))?
        .to_uppercase();
    let haushalte = modell::haushalte();
    let h = haushalte
        .iter()
        .find(|h| h.id == id)
        .ok_or_else(|| anyhow!("Unbekannter Haushalt „{id}“ (A, B oder C)"))?;
    let max_euro = ((PUNKTE - 1) as N * SCHRITT / 100) as f64;
    let brutto = a
        .get("brutto_euro")
        .and_then(Value::as_f64)
        .ok_or_else(|| anyhow!("Argument „brutto_euro“ fehlt"))?;
    ensure!(
        (0.0..=max_euro).contains(&brutto),
        "brutto_euro {brutto} außerhalb von 0–{max_euro}"
    );
    let ae = (brutto * 100.0).round() as N;
    let e = modell::rechne(&GESETZ, &ANNAHMEN, h, ae);
    let grenz = (ae >= SCHRITT).then(|| {
        let vorher = modell::rechne(&GESETZ, &ANNAHMEN, h, ae - SCHRITT);
        let dn = e.netto as i128 - vorher.netto as i128;
        (SCHRITT as i128 - dn) as f64 / SCHRITT as f64 * 100.0
    });
    let k = kurve::kurve(&GESETZ, &ANNAHMEN, h);
    let mut fallen: Vec<(N, bool, Value)> = kurve::fallen(&GESETZ, &ANNAHMEN, h)
        .iter()
        .map(|f| {
            let von = f.episode.von as N * SCHRITT;
            let ende = f.ende() as N * SCHRITT;
            let drin = von < ae && ae < ende;
            let abstand = if drin {
                0
            } else if ae <= von {
                von - ae
            } else {
                ae - ende
            };
            let einordnung = kurve::einordnung(f, &k);
            (
                abstand,
                drin,
                json!({
                    "id": f.id(),
                    "brutto_von": euro(von),
                    "brutto_tiefpunkt": euro(f.episode.bis as N * SCHRITT),
                    "brutto_erholung": f.episode.erholung.map(|i| euro(i as N * SCHRITT)),
                    "netto_verlust": euro(f.episode.verlust),
                    "klassifikation": einordnung.klassifikation,
                    "ursachen": f.ursachen,
                    "brutto_liegt_in_falle": drin,
                    "lean_theorem": f.lean_theorem(),
                }),
            )
        })
        .collect();
    fallen.sort_by_key(|(abstand, _, v)| (*abstand, v["id"].as_str().unwrap_or("").to_string()));
    let in_falle = fallen.iter().filter(|(_, drin, _)| *drin).count();
    let naechste: Vec<Value> = fallen.into_iter().take(5).map(|(_, _, v)| v).collect();
    let gitter = ae.is_multiple_of(SCHRITT);
    let vergleich = match a.get("vergleich_brutto_euro").and_then(Value::as_f64) {
        Some(b2) => {
            ensure!(
                (0.0..=max_euro).contains(&b2),
                "vergleich_brutto_euro {b2} außerhalb von 0–{max_euro}"
            );
            let e2 = modell::rechne(&GESETZ, &ANNAHMEN, h, (b2 * 100.0).round() as N);
            let db = e2.brutto as i128 - e.brutto as i128;
            let dn = e2.netto as i128 - e.netto as i128;
            Some(json!({
                "ergebnis": aufschluesselung(&e2),
                "delta_brutto": db as f64 / 100.0,
                "delta_netto": dn as f64 / 100.0,
                "transferentzugsrate_prozent": (db != 0).then(|| (db - dn) as f64 / db as f64 * 100.0),
            }))
        }
        None => None,
    };
    let zusammenfassung = format!(
        "Haushalt {} ({}), Brutto {:.2} €: Netto {:.2} € ({}){}{}",
        h.id,
        h.name,
        euro(e.brutto),
        euro(e.netto),
        regime(e.regime),
        grenz
            .map(|g| format!(", Grenzbelastung der letzten 10 €: {g:.1} %"))
            .unwrap_or_default(),
        if in_falle > 0 {
            " – liegt in einer bewiesenen Falle (Netto sinkt trotz höherem Brutto)"
        } else {
            ""
        }
    );
    Ok((
        zusammenfassung,
        json!({
            "haushalt": { "id": h.id, "name": h.name },
            "ergebnis": aufschluesselung(&e),
            "grenzbelastung_letzte_10_euro_prozent": grenz,
            "fallen_in_der_naehe": naechste,
            "vergleich": vergleich,
            "lean": {
                "haushalt": format!("LeanRecht.Transfer.haushalt{}", h.id),
                "gitter_theorem": gitter.then(|| format!("LeanRecht.Transfer.Gitter2026.gitter_{}", h.id)),
                "hinweis": if gitter {
                    "Brutto liegt auf dem 10-€-Gitter: Der Wert ist Teil der im Lean-Kernel geprüften Gittertabelle."
                } else {
                    "Brutto liegt zwischen Gitterpunkten: gleicher Rechenweg wie in Lean (Rust-Spiegel), aber kein eigener Kernel-Satz."
                },
            },
            "annahmen": "Rechtsstand 2026 laut results/transfer_2026.json; Miete, Heizkosten, Mietenstufe 4, Kinderalter und Zusatzbeitrag sind Modellannahmen des Haushalts.",
        }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datum_in_beiden_schreibweisen() {
        assert_eq!(datum_lesen("2025-01-02").unwrap(), Datum::new(2025, 1, 2));
        assert_eq!(datum_lesen("02.01.2025").unwrap(), Datum::new(2025, 1, 2));
        assert!(datum_lesen("31.02.2025").is_err());
        assert!(datum_lesen("1989-06-17").is_err());
    }

    #[test]
    fn frist_nach_postmodg_wie_lean() {
        // Lean: bekanntgabe_postmodg_stichtag – Aufgabe 31.12.2024 (BE) → Freitag 03.01.2025.
        let (_, v) = berechne_frist(&json!({
            "aufgabe_zur_post": "2024-12-31", "land": "BE", "dauer": 1, "einheit": "monate"
        }))
        .unwrap();
        assert_eq!(v["bekanntgabe"]["fiktion_tage"], 3);
        assert_eq!(v["bekanntgabe"]["bekanntgabe"]["datum"], "2025-01-03");
        assert_eq!(v["bekanntgabe"]["bekanntgabe"]["wochentag"], "Freitag");
        assert_eq!(v["fristende"]["datum"], "2025-02-03");
        // Ab 01.01.2025 vier Tage; in Bayern verschiebt Heilige Drei Könige um einen Tag.
        let (_, by) = berechne_frist(&json!({
            "aufgabe_zur_post": "02.01.2025", "land": "by", "dauer": 1, "einheit": "monat"
        }))
        .unwrap();
        assert_eq!(by["bekanntgabe"]["bekanntgabe"]["datum"], "2025-01-07");
        assert_eq!(by["fristende"]["datum"], "2025-02-07");
    }

    #[test]
    fn frist_verschiebt_ueber_landesfeiertag() {
        // Ereignis 08.02.2026 + 4 Wochen = So 08.03.2026; in Berlin ist Mo 09.03. kein Feiertag,
        // der Frauentag fällt auf den Sonntag selbst.
        let (z, v) = berechne_frist(&json!({
            "startdatum": "2026-02-08", "land": "BE", "dauer": 4, "einheit": "wochen",
            "rechtsgebiet": "ZPO"
        }))
        .unwrap();
        assert_eq!(v["rohes_fristende"]["datum"], "2026-03-08");
        assert_eq!(v["fristende"]["datum"], "2026-03-09");
        assert_eq!(v["werktagsnorm"], "§ 222 Abs. 2 ZPO");
        assert!(z.contains("09.03.2026"), "{z}");
        // Ein Monat ab 31.10.2025 endet am So 30.11.2025 → Mo 01.12.2025; der Reformationstag
        // (Fr 31.10.) liegt am Fristbeginn und verschiebt nichts.
        let (_, sn) = berechne_frist(&json!({
            "startdatum": "2025-10-31", "land": "SN", "dauer": 1, "einheit": "monate"
        }))
        .unwrap();
        assert_eq!(sn["fristende"]["datum"], "2025-12-01");
        assert_eq!(sn["uebersprungen"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn frist_fehler_sind_klar() {
        for (args, teil) in [
            (
                json!({ "land": "BE", "dauer": 1, "einheit": "tage" }),
                "startdatum",
            ),
            (
                json!({ "startdatum": "2026-01-01", "land": "XX", "dauer": 1, "einheit": "tage" }),
                "Land",
            ),
            (
                json!({ "startdatum": "2026-01-01", "land": "BE", "dauer": 1 }),
                "einheit",
            ),
            (
                json!({ "aufgabe_zur_post": "2026-01-01", "land": "BE", "dauer": 1,
                        "einheit": "monate", "rechtsgebiet": "ZPO" }),
                "AO",
            ),
        ] {
            let e = berechne_frist(&args).unwrap_err().to_string();
            assert!(e.contains(teil), "{e}");
        }
    }

    #[test]
    fn transfer_falle_a6_wie_lean() {
        // A6: 2.510 € → 3.240 € kostet 21,30 € Netto (results/transfer_2026.json).
        let (z, v) = transfer_2026_check(&json!({
            "haushalt": "a", "brutto_euro": 2510, "vergleich_brutto_euro": 3240
        }))
        .unwrap();
        assert_eq!(v["ergebnis"]["netto"], 2613.38);
        assert_eq!(v["ergebnis"]["wohngeld"], 255.0);
        assert_eq!(v["vergleich"]["delta_netto"], -21.3);
        assert!(
            v["vergleich"]["transferentzugsrate_prozent"]
                .as_f64()
                .unwrap()
                > 100.0
        );
        assert_eq!(v["grenzbelastung_letzte_10_euro_prozent"], 91.2);
        assert_eq!(
            v["lean"]["gitter_theorem"],
            "LeanRecht.Transfer.Gitter2026.gitter_A"
        );
        let a6 = v["fallen_in_der_naehe"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["id"] == "A6")
            .expect("A6 in der Nähe");
        assert_eq!(a6["netto_verlust"], 21.3);
        assert_eq!(a6["lean_theorem"], "LeanRecht.Transfer.falle_A6");
        assert!(z.contains("2613.38"), "{z}");

        let (_, mitte) =
            transfer_2026_check(&json!({ "haushalt": "A", "brutto_euro": 2800 })).unwrap();
        assert_eq!(mitte["fallen_in_der_naehe"][0]["id"], "A6");
        assert_eq!(
            mitte["fallen_in_der_naehe"][0]["brutto_liegt_in_falle"],
            true
        );
        assert!(transfer_2026_check(&json!({ "haushalt": "D", "brutto_euro": 1 })).is_err());
        assert!(transfer_2026_check(&json!({ "haushalt": "A", "brutto_euro": 7000 })).is_err());
    }
}
