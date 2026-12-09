//! `fristen-verify`: prüft den Fristenkern gegen Quellen, Lean-Konstanten und Grenzfälle und
//! schreibt `results/fristen_verify.json`.
//!
//! ```text
//! fristen-verify [--data-dir data/gii] [--out results/fristen_verify.json] [--lean-dir lean]
//!                [--emit-lean] [--faelle-tsv]
//! ```
//!
//! * `--emit-lean` schreibt `<lean-dir>/LeanRecht/Fristen/Faelle.lean` aus der Falltabelle neu.
//! * `--faelle-tsv` gibt die Falltabelle als TSV aus (für unabhängige Gegenrechnung).
//!
//! Exit-Code 1, wenn ein Anker, eine Prüfsumme, ein Grenzfall oder der Lean-Scan scheitert.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use leanrecht_fristen::faelle::{self, FAELLE, Pruefung};
use leanrecht_fristen::feiertage::{Bundesland, Feiertag, Ort, feiertage_im_jahr};
use leanrecht_fristen::frist::{
    Anfrage, Dauer, FristArt, Rechtsgebiet, bekanntgabe_ao, berechne, fristende_datum,
};
use leanrecht_fristen::json::Wert;
use leanrecht_fristen::kalender::{Datum, von_tagen, zu_tagen};
use leanrecht_fristen::lean_gen::{self, FAELLE_PFAD};
use leanrecht_fristen::lean_pruefung;
use leanrecht_fristen::quellen::{self, GESETZE};
use leanrecht_fristen::sweep;

struct Optionen {
    data_dir: PathBuf,
    out: PathBuf,
    lean_dir: PathBuf,
    emit_lean: bool,
    faelle_tsv: bool,
}

fn optionen() -> Result<Optionen, String> {
    let mut o = Optionen {
        data_dir: PathBuf::from("data/gii"),
        out: PathBuf::from("results/fristen_verify.json"),
        lean_dir: PathBuf::from("lean"),
        emit_lean: false,
        faelle_tsv: false,
    };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut wert = |name: &str| args.next().ok_or(format!("{name} erwartet einen Wert"));
        match a.as_str() {
            "--data-dir" => o.data_dir = wert("--data-dir")?.into(),
            "--out" => o.out = wert("--out")?.into(),
            "--lean-dir" => o.lean_dir = wert("--lean-dir")?.into(),
            "--emit-lean" => o.emit_lean = true,
            "--faelle-tsv" => o.faelle_tsv = true,
            "-h" | "--help" => {
                return Err(
                    "fristen-verify [--data-dir DIR] [--out DATEI] [--lean-dir DIR] [--emit-lean] [--faelle-tsv]"
                        .into(),
                );
            }
            _ => return Err(format!("unbekannte Option {a}")),
        }
    }
    Ok(o)
}

fn datum(d: Datum) -> Wert {
    Wert::text(d.iso())
}

fn ort_wert(o: Ort) -> Wert {
    Wert::objekt([
        ("land", Wert::text(o.land.kuerzel())),
        ("mariae_himmelfahrt", Wert::Bool(o.mariae_himmelfahrt)),
        ("friedensfest", Wert::Bool(o.friedensfest)),
        ("fronleichnam", Wert::Bool(o.fronleichnam)),
    ])
}

fn anfrage_wert(a: &Anfrage) -> Wert {
    Wert::objekt([
        ("gebiet", Wert::text(a.gebiet.kuerzel())),
        ("art", Wert::text(a.art.norm())),
        ("anker", datum(a.anker)),
        ("dauer", Wert::text(a.dauer.text())),
        ("ort", ort_wert(a.ort)),
        (
            "erklaerung_oder_leistung",
            Wert::Bool(a.erklaerung_oder_leistung),
        ),
        (
            "hinweis_auf_bestimmten_tag",
            Wert::Bool(a.hinweis_auf_bestimmten_tag),
        ),
        (
            "behoerdlicher_leistungszeitraum",
            Wert::Bool(a.behoerdlicher_leistungszeitraum),
        ),
    ])
}

fn quellen_wert(data_dir: &Path, fehler: &mut Vec<String>) -> Wert {
    let mut liste = Vec::new();
    for g in &GESETZE {
        match quellen::pruefe(data_dir, g) {
            Ok(b) => {
                for a in b.anker.iter().filter(|a| !a.ok) {
                    fehler.push(format!("{} {}: {}", g.kuerzel, a.anker.norm, a.grund));
                }
                let anker = b
                    .anker
                    .iter()
                    .map(|a| {
                        Wert::objekt([
                            ("norm", Wert::text(a.anker.norm)),
                            ("absatz", a.anker.absatz.map_or(Wert::Null, Wert::text)),
                            ("zitat", Wert::text(a.anker.zitat)),
                            ("vorhanden", Wert::Bool(a.anker.vorhanden)),
                            ("lean", Wert::text(a.anker.lean)),
                            ("ok", Wert::Bool(a.ok)),
                            ("befund", Wert::text(&a.grund)),
                        ])
                    })
                    .collect();
                let normen = b
                    .normen()
                    .into_iter()
                    .map(|n| {
                        Wert::objekt([
                            ("enbez", Wert::text(&n.enbez)),
                            ("titel", Wert::text(&n.titel)),
                            ("builddate", Wert::text(&n.builddate)),
                            (
                                "absaetze",
                                Wert::Liste(n.absaetze.iter().map(Wert::text).collect()),
                            ),
                        ])
                    })
                    .collect();
                liste.push(Wert::objekt([
                    ("gesetz", Wert::text(g.kuerzel)),
                    ("jurabk", Wert::text(&b.dokument.jurabk)),
                    ("datei", Wert::text(g.datei)),
                    ("sha256", Wert::text(&b.sha256)),
                    ("bytes", Wert::Zahl(b.bytes)),
                    ("builddate", Wert::text(&b.dokument.builddate)),
                    (
                        "stand",
                        Wert::Liste(
                            b.dokument
                                .stand
                                .iter()
                                .map(|(t, k)| {
                                    Wert::objekt([("typ", Wert::text(t)), ("text", Wert::text(k))])
                                })
                                .collect(),
                        ),
                    ),
                    ("anker_ok", Wert::Bool(b.ok())),
                    ("anker", Wert::Liste(anker)),
                    ("normen", Wert::Liste(normen)),
                ]));
            }
            Err(e) => {
                fehler.push(format!("{}: {} nicht lesbar ({e})", g.kuerzel, g.datei));
                liste.push(Wert::objekt([
                    ("gesetz", Wert::text(g.kuerzel)),
                    ("datei", Wert::text(g.datei)),
                    ("fehler", Wert::text(e.to_string())),
                ]));
            }
        }
    }
    Wert::Liste(liste)
}

fn faelle_wert(fehler: &mut Vec<String>) -> (Wert, u64) {
    let mut ok_zahl = 0;
    let liste = FAELLE
        .iter()
        .map(|f| {
            let (eingabe, soll, ist, ok) = match f.pruefung {
                Pruefung::Frist { anfrage, roh, ende } => {
                    let e = berechne(&anfrage);
                    let ok = e.roh == roh && e.ende == ende;
                    let ist = Wert::objekt([
                        ("roh", datum(e.roh)),
                        ("ende", datum(e.ende)),
                        ("werktagsregel", Wert::Bool(e.werktagsregel)),
                        (
                            "uebersprungen",
                            Wert::Liste(
                                e.uebersprungen
                                    .iter()
                                    .map(|(d, g)| Wert::text(format!("{} {g}", d.iso())))
                                    .collect(),
                            ),
                        ),
                    ]);
                    let soll = Wert::objekt([("roh", datum(roh)), ("ende", datum(ende))]);
                    (anfrage_wert(&anfrage), soll, ist, ok)
                }
                Pruefung::Bekanntgabe {
                    ort,
                    aufgabe,
                    bekanntgabe,
                    einspruch_ende,
                } => {
                    let b = bekanntgabe_ao(ort, aufgabe);
                    let ende = fristende_datum(&faelle::einspruch(ort, b));
                    let ok = b == bekanntgabe && ende == einspruch_ende;
                    let eingabe = Wert::objekt([
                        ("aufgabe_zur_post", datum(aufgabe)),
                        ("ort", ort_wert(ort)),
                    ]);
                    let soll = Wert::objekt([
                        ("bekanntgabe", datum(bekanntgabe)),
                        ("einspruch_ende", datum(einspruch_ende)),
                    ]);
                    let ist =
                        Wert::objekt([("bekanntgabe", datum(b)), ("einspruch_ende", datum(ende))]);
                    (eingabe, soll, ist, ok)
                }
            };
            if ok {
                ok_zahl += 1;
            } else {
                fehler.push(format!("Fall {} weicht ab", f.id));
            }
            Wert::objekt([
                ("id", Wert::text(f.id)),
                ("gruppe", Wert::text(f.gruppe)),
                ("titel", Wert::text(f.titel)),
                ("normen", Wert::text(f.normen)),
                ("lean_satz", Wert::text(lean_gen::satzname(f))),
                ("eingabe", eingabe),
                ("soll", soll),
                ("rust", ist),
                ("ok", Wert::Bool(ok)),
            ])
        })
        .collect();
    (Wert::Liste(liste), ok_zahl)
}

struct Szenario {
    titel: &'static str,
    gebiet: Rechtsgebiet,
    anker: Datum,
    dauer: Dauer,
}

const SZENARIEN: [Szenario; 8] = [
    Szenario {
        titel: "Heilige Drei Könige 2026",
        gebiet: Rechtsgebiet::Ao,
        anker: Datum::new(2025, 12, 6),
        dauer: Dauer::Monate(1),
    },
    Szenario {
        titel: "Frauentag 2027",
        gebiet: Rechtsgebiet::Ao,
        anker: Datum::new(2027, 2, 8),
        dauer: Dauer::Monate(1),
    },
    Szenario {
        titel: "Fronleichnam 2026",
        gebiet: Rechtsgebiet::Ao,
        anker: Datum::new(2026, 5, 4),
        dauer: Dauer::Monate(1),
    },
    Szenario {
        titel: "Mariä Himmelfahrt 2028",
        gebiet: Rechtsgebiet::Zpo,
        anker: Datum::new(2028, 8, 1),
        dauer: Dauer::Wochen(2),
    },
    Szenario {
        titel: "Weltkindertag 2027",
        gebiet: Rechtsgebiet::Ao,
        anker: Datum::new(2027, 8, 20),
        dauer: Dauer::Monate(1),
    },
    Szenario {
        titel: "Reformationstag 2028",
        gebiet: Rechtsgebiet::Zpo,
        anker: Datum::new(2028, 10, 17),
        dauer: Dauer::Wochen(2),
    },
    Szenario {
        titel: "Allerheiligen 2027",
        gebiet: Rechtsgebiet::Ao,
        anker: Datum::new(2027, 10, 1),
        dauer: Dauer::Monate(1),
    },
    Szenario {
        titel: "Buß- und Bettag 2026",
        gebiet: Rechtsgebiet::Ao,
        anker: Datum::new(2026, 10, 18),
        dauer: Dauer::Monate(1),
    },
];

fn divergenz_wert() -> Wert {
    let szenarien = SZENARIEN
        .iter()
        .map(|s| {
            let ende: Vec<(String, Wert)> = sweep::pruef_orte()
                .into_iter()
                .map(|o| {
                    let a = Anfrage::neu(s.gebiet, FristArt::Ereignisfrist, s.anker, s.dauer, o);
                    (o.bezeichnung(), datum(fristende_datum(&a)))
                })
                .collect();
            let roh = von_tagen(
                Anfrage::neu(
                    s.gebiet,
                    FristArt::Ereignisfrist,
                    s.anker,
                    s.dauer,
                    Ort::nur_land(Bundesland::BE),
                )
                .roh(),
            );
            Wert::objekt([
                ("titel", Wert::text(s.titel)),
                ("gebiet", Wert::text(s.gebiet.kuerzel())),
                ("anker", datum(s.anker)),
                ("dauer", Wert::text(s.dauer.text())),
                ("rohes_ende", datum(roh)),
                ("ende_je_ort", Wert::Objekt(ende)),
            ])
        })
        .collect();

    // Paarmatrix: an wie vielen Ankertagen 2024–2030 endet die Einspruchsfrist
    // (§ 355 Abs. 1, § 108 Abs. 3 AO) in Land i an einem anderen Tag als in Land j?
    let von = zu_tagen(Datum::new(2024, 1, 1));
    let bis = zu_tagen(Datum::new(2030, 12, 31));
    let enden: Vec<Vec<u64>> = Bundesland::ALLE
        .iter()
        .map(|&l| {
            (von..=bis)
                .map(|z| {
                    let a = faelle::einspruch(Ort::nur_land(l), von_tagen(z));
                    leanrecht_fristen::frist::fristende(&a)
                })
                .collect()
        })
        .collect();
    let matrix = (0..16)
        .map(|i| {
            Wert::Liste(
                (0..16)
                    .map(|j| {
                        Wert::Zahl(
                            enden[i]
                                .iter()
                                .zip(&enden[j])
                                .filter(|(x, y)| x != y)
                                .count() as u64,
                        )
                    })
                    .collect(),
            )
        })
        .collect();
    let feiertage_2026 = Bundesland::ALLE
        .iter()
        .map(|&l| {
            let liste = feiertage_im_jahr(Ort::nur_land(l), 2026);
            (
                l.kuerzel().to_string(),
                Wert::Liste(
                    liste
                        .iter()
                        .map(|(f, d): &(Feiertag, Datum)| {
                            Wert::text(format!("{} {}", d.iso(), f.name()))
                        })
                        .collect(),
                ),
            )
        })
        .collect();
    Wert::objekt([
        ("szenarien", Wert::Liste(szenarien)),
        (
            "paarmatrix",
            Wert::objekt([
                (
                    "beschreibung",
                    Wert::text(
                        "Anzahl der Ankertage 2024-01-01 … 2030-12-31, an denen die Einspruchsfrist (1 Monat, § 108 Abs. 3 AO) in Land i und Land j verschieden endet",
                    ),
                ),
                ("ankertage", Wert::Zahl(bis - von + 1)),
                (
                    "laender",
                    Wert::Liste(
                        Bundesland::ALLE
                            .iter()
                            .map(|l| Wert::text(l.kuerzel()))
                            .collect(),
                    ),
                ),
                ("werte", Wert::Liste(matrix)),
            ]),
        ),
        ("feiertage_2026", Wert::Objekt(feiertage_2026)),
    ])
}

fn main() -> ExitCode {
    let o = match optionen() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if o.faelle_tsv {
        print!("{}", faelle::tsv());
        return ExitCode::SUCCESS;
    }
    if o.emit_lean {
        let pfad = o.lean_dir.join(FAELLE_PFAD);
        if let Err(e) = std::fs::write(&pfad, lean_gen::faelle_lean()) {
            eprintln!("{}: {e}", pfad.display());
            return ExitCode::FAILURE;
        }
        println!("{} geschrieben ({} Fälle)", pfad.display(), FAELLE.len());
        return ExitCode::SUCCESS;
    }

    let mut fehler = Vec::new();
    let quellen = quellen_wert(&o.data_dir, &mut fehler);
    let (faelle_json, faelle_ok) = faelle_wert(&mut fehler);

    let lean = lean_pruefung::pruefe(&o.lean_dir);
    let lean_konstanten = lean
        .as_ref()
        .map(|l| l.pruefsummen.clone())
        .unwrap_or_default();
    let kernel_konstanten = lean
        .as_ref()
        .map(|l| l.kernel_pruefsummen.clone())
        .unwrap_or_default();
    let pruefsummen: Vec<Wert> = sweep::alle()
        .iter()
        .map(|&(name, rust)| {
            let lean_wert = lean_konstanten
                .iter()
                .find(|(n, _)| n == name)
                .map(|&(_, v)| v);
            let kernel_wert = kernel_konstanten
                .iter()
                .find(|(n, _)| n == name)
                .map(|&(_, v)| v);
            let gleich = lean_wert == Some(rust) && kernel_wert.is_none_or(|k| k == rust);
            if !gleich {
                fehler.push(format!(
                    "Prüfsumme {name}: Rust {rust}, Lean {lean_wert:?}, Kernel {kernel_wert:?}"
                ));
            }
            Wert::objekt([
                ("name", Wert::text(name)),
                ("rust", Wert::Zahl(rust)),
                ("lean_guard", lean_wert.map_or(Wert::Null, Wert::Zahl)),
                (
                    "lean_kernel_satz",
                    kernel_wert.map_or(Wert::Null, |_| Wert::text(format!("{name}_kernel"))),
                ),
                ("gleich", Wert::Bool(gleich)),
            ])
        })
        .collect();
    let anzahl_pruefsummen = pruefsummen.len();

    let lean_json = match &lean {
        Ok(l) => {
            for v in &l.verstoesse {
                fehler.push(format!("Lean-Scan: {v}"));
            }
            let faelle_aktuell = l.faelle_lean.as_deref() == Some(lean_gen::faelle_lean().as_str());
            if !faelle_aktuell {
                fehler.push(format!(
                    "{FAELLE_PFAD} entspricht nicht der Falltabelle (--emit-lean)"
                ));
            }
            Wert::objekt([
                ("toolchain", Wert::text(&l.toolchain)),
                (
                    "module",
                    Wert::Liste(
                        l.module
                            .iter()
                            .map(|m| {
                                Wert::objekt([
                                    ("datei", Wert::text(&m.datei)),
                                    ("saetze", Wert::Zahl(m.saetze.len() as u64)),
                                ])
                            })
                            .collect(),
                    ),
                ),
                ("anzahl_saetze", Wert::Zahl(l.anzahl_saetze() as u64)),
                (
                    "verbotene_konstrukte",
                    Wert::Liste(l.verstoesse.iter().map(Wert::text).collect()),
                ),
                (
                    "achsenpruefung",
                    Wert::text(
                        "LeanRecht/Fristen.lean: #pruefe_fristen_achsen bricht die Elaboration ab, sobald ein Satz unter LeanRecht.Fristen eine Achse außer propext, Classical.choice, Quot.sound nutzt",
                    ),
                ),
                ("faelle_lean_aktuell", Wert::Bool(faelle_aktuell)),
                (
                    "saetze",
                    Wert::Liste(
                        l.module
                            .iter()
                            .flat_map(|m| {
                                m.saetze
                                    .iter()
                                    .map(move |s| Wert::text(format!("{}: {s}", m.modul)))
                            })
                            .collect(),
                    ),
                ),
            ])
        }
        Err(e) => {
            fehler.push(format!("Lean-Verzeichnis: {e}"));
            Wert::objekt([("fehler", Wert::text(e.to_string()))])
        }
    };

    let bericht = Wert::objekt([
        ("schema", Wert::text("leanrecht.fristen_verify/1")),
        (
            "werkzeug",
            Wert::text(concat!("fristen-verify ", env!("CARGO_PKG_VERSION"))),
        ),
        ("ok", Wert::Bool(fehler.is_empty())),
        (
            "fehler",
            Wert::Liste(fehler.iter().map(Wert::text).collect()),
        ),
        ("quellen", quellen),
        ("lean", lean_json),
        (
            "differential",
            Wert::objekt([
                ("pruefsummen", Wert::Liste(pruefsummen)),
                ("faelle", Wert::Zahl(FAELLE.len() as u64)),
                ("faelle_ok", Wert::Zahl(faelle_ok)),
            ]),
        ),
        ("faelle", faelle_json),
        ("bundesland_divergenz", divergenz_wert()),
    ]);

    if let Some(dir) = o.out.parent().filter(|d| !d.as_os_str().is_empty())
        && let Err(e) = std::fs::create_dir_all(dir)
    {
        eprintln!("{}: {e}", dir.display());
        return ExitCode::FAILURE;
    }
    if let Err(e) = std::fs::write(&o.out, bericht.schoen()) {
        eprintln!("{}: {e}", o.out.display());
        return ExitCode::FAILURE;
    }
    println!(
        "{} geschrieben: {} Fälle ({} ok), {} Prüfsummen, {} Fehler",
        o.out.display(),
        FAELLE.len(),
        faelle_ok,
        anzahl_pruefsummen,
        fehler.len()
    );
    for f in &fehler {
        eprintln!("FEHLER: {f}");
    }
    if fehler.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
