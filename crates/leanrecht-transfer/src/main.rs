//! `transfer-export`: prüft die Belege gegen die GII-XML und schreibt `results/transfer_2026.json`.
//!
//! ```text
//! transfer-export --data-dir data/gii --out results/transfer_2026.json [--lean-gitter lean/LeanRecht/Transfer/Gitter2026.lean]
//! ```

use std::path::PathBuf;
use std::process::ExitCode;

use leanrecht_transfer::belege;
use leanrecht_transfer::gesetz::{
    ANNAHMEN, EXTERNE_QUELLEN, GESETZ, N, faktor_f, geringfuegigkeitsgrenze, gesamtsv_satz,
};
use leanrecht_transfer::json::{Json, dezimal};
use leanrecht_transfer::kurve::{
    SCHRITT, einordnung, fallen, grenzbelastung_promille, kurve, pruefsumme,
};
use leanrecht_transfer::lean;
use leanrecht_transfer::modell::{
    HaushaltsAnnahme, Regime, bedarf, haushalte, kiz_elternbedarf, kiz_wohnanteil_eltern,
    kiz_wohnanteil_prozent, wogg_miete,
};

struct Argumente {
    data_dir: PathBuf,
    out: PathBuf,
    lean_gitter: Option<PathBuf>,
}

fn argumente() -> Result<Argumente, String> {
    let mut data_dir = None;
    let mut out = None;
    let mut lean_gitter = None;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let mut wert = || {
            it.next()
                .map(PathBuf::from)
                .ok_or_else(|| format!("{a} braucht einen Wert"))
        };
        match a.as_str() {
            "--data-dir" => data_dir = Some(wert()?),
            "--out" => out = Some(wert()?),
            "--lean-gitter" => lean_gitter = Some(wert()?),
            "-h" | "--help" => {
                return Err("transfer-export --data-dir <data/gii> --out <datei.json> [--lean-gitter <Gitter2026.lean>]".into());
            }
            _ => return Err(format!("unbekanntes Argument {a}")),
        }
    }
    Ok(Argumente {
        data_dir: data_dir.ok_or("--data-dir fehlt")?,
        out: out.ok_or("--out fehlt")?,
        lean_gitter,
    })
}

fn regime(r: Regime) -> Json {
    Json::text(match r {
        Regime::Grundsicherung => "grundsicherungsgeld",
        Regime::Vorrang => "vorrang",
    })
}

fn haushalt_json(h: &HaushaltsAnnahme) -> Json {
    let k = kurve(&GESETZ, &ANNAHMEN, h);
    let punkte: Vec<Json> = k
        .iter()
        .enumerate()
        .map(|(i, e)| {
            Json::objekt(vec![
                ("brutto", Json::euro(e.brutto as i128)),
                ("steuern", Json::euro(e.steuer.monat as i128)),
                ("sozialabgaben", Json::euro(e.sv.summe() as i128)),
                (
                    "buergergeld",
                    Json::euro((e.grundsicherungsgeld + e.sofortzuschlag) as i128),
                ),
                ("davon_sofortzuschlag", Json::euro(e.sofortzuschlag as i128)),
                ("wohngeld", Json::euro(e.wohngeld as i128)),
                ("kinderzuschlag", Json::euro(e.kinderzuschlag as i128)),
                ("kindergeld", Json::euro(e.kindergeld as i128)),
                ("netto_gesamt", Json::euro(e.netto as i128)),
                (
                    "grenzbelastung_prozent",
                    grenzbelastung_promille(&k, i)
                        .map_or(Json::Null, |p| Json::Zahl(dezimal(p, 1))),
                ),
                ("regime", regime(e.regime)),
            ])
        })
        .collect();
    let kinder: Vec<Json> = h.kinder_alter.iter().map(|a| Json::nat(*a)).collect();
    Json::objekt(vec![
        ("id", Json::text(h.id)),
        ("name", Json::text(h.name)),
        (
            "lean_haushalt",
            Json::text(format!("LeanRecht.Transfer.haushalt{}", h.id)),
        ),
        (
            "haushalts_annahme",
            Json::objekt(vec![
                ("erwachsene", Json::nat(h.erwachsene)),
                ("kinder_alter", Json::Liste(kinder)),
                ("bruttokaltmiete_eur", Json::euro(h.bruttokaltmiete as i128)),
                ("heizkosten_eur", Json::euro(h.heizkosten as i128)),
                ("mietenstufe", Json::nat(h.mietenstufe)),
                (
                    "freibetraege_verdoppelt",
                    Json::Bool(h.freibetraege_verdoppelt),
                ),
                (
                    "kiz_wohnkostenanteil_eltern_prozent",
                    Json::nat(kiz_wohnanteil_prozent(&ANNAHMEN, h)),
                ),
                (
                    "kiz_wohnkostenanteil_quelle",
                    Json::text(if h.kinder() == 0 {
                        "kein Kinderzuschlag (keine Kinder)"
                    } else {
                        "DA-KiZ / § 6a Abs. 5 Satz 4 BKGG (Tabelle der Familienkasse, gerundetes Verhältnis des 12. Existenzminimumberichts)"
                    }),
                ),
            ]),
        ),
        (
            "kennzahlen",
            Json::objekt(vec![
                ("bedarf_sgb2_eur", Json::euro(bedarf(&GESETZ, h) as i128)),
                ("wogg_miete_eur", Json::euro(wogg_miete(&GESETZ, h) as i128)),
                (
                    "kiz_wohnanteil_eltern_eur",
                    Json::euro(kiz_wohnanteil_eltern(&ANNAHMEN, h) as i128),
                ),
                (
                    "kiz_elternbedarf_eur",
                    Json::euro(kiz_elternbedarf(&GESETZ, &ANNAHMEN, h) as i128),
                ),
            ]),
        ),
        ("pruefsumme_lean", Json::nat(pruefsumme(&k))),
        (
            "lean_pruefsummen_theorem",
            Json::text(format!("LeanRecht.Transfer.gitter_pruefsumme_{}", h.id)),
        ),
        (
            "lean_gitter_theorem",
            Json::text(format!("LeanRecht.Transfer.Gitter2026.gitter_{}", h.id)),
        ),
        ("kurve", Json::Liste(punkte)),
    ])
}

fn fallen_json() -> Vec<Json> {
    let mut out = Vec::new();
    for h in haushalte() {
        let k = kurve(&GESETZ, &ANNAHMEN, &h);
        for f in fallen(&GESETZ, &ANNAHMEN, &h) {
            let e = &f.episode;
            let (von, bis) = (&k[e.von], &k[e.bis]);
            let db = (bis.brutto - von.brutto) as i128;
            let dn = bis.netto as i128 - von.netto as i128;
            // Mittlere Grenzbelastung von → bis in Hundertstelprozent, kaufmännisch gerundet.
            let gb = ((db - dn) * 20_000 + db) / (2 * db);
            let z = &f.zerlegung;
            let eo = einordnung(&f, &k);
            let voraussetzungen: Vec<Json> = eo
                .voraussetzungen
                .iter()
                .map(|v| {
                    Json::objekt(vec![
                        ("norm", Json::text(v.norm)),
                        ("bedingung", Json::text(v.bedingung)),
                        ("beleg", Json::text(v.beleg)),
                    ])
                })
                .collect();
            let gegenproben: Vec<Json> = f
                .gegenproben
                .iter()
                .map(|g| {
                    Json::objekt(vec![
                        (
                            "abgeschaltet",
                            Json::text(
                                g.abgeschaltet
                                    .iter()
                                    .map(|v| v.zitat())
                                    .collect::<Vec<_>>()
                                    .join(" + "),
                            ),
                        ),
                        (
                            "verbleibender_verlust_eur",
                            Json::euro(g.verbleibender_verlust as i128),
                        ),
                        (
                            "falle_verschwindet",
                            Json::Bool(g.verbleibender_verlust == 0),
                        ),
                    ])
                })
                .collect();
            out.push(Json::objekt(vec![
                ("id", Json::text(f.id())),
                ("haushalt", Json::text(h.id)),
                ("brutto_von", Json::euro(von.brutto as i128)),
                ("brutto_bis", Json::euro(bis.brutto as i128)),
                (
                    "brutto_erholung",
                    Json::euro((f.ende() as N * SCHRITT) as i128),
                ),
                ("netto_von", Json::euro(von.netto as i128)),
                ("netto_bis", Json::euro(bis.netto as i128)),
                ("netto_verlust_eur", Json::euro(e.verlust as i128)),
                ("grenzbelastung_mittel_prozent", Json::Zahl(dezimal(gb, 2))),
                ("regime_von", regime(von.regime)),
                ("regime_bis", regime(bis.regime)),
                (
                    "ursache_paragrafen",
                    Json::Liste(f.ursachen.iter().map(|u| Json::text(*u)).collect()),
                ),
                (
                    "zerlegung_eur",
                    Json::objekt(vec![
                        ("brutto", Json::euro(z.brutto)),
                        ("steuern", Json::euro(z.steuern)),
                        ("sozialabgaben", Json::euro(z.sozialabgaben)),
                        ("grundsicherungsgeld", Json::euro(z.grundsicherungsgeld)),
                        ("sofortzuschlag", Json::euro(z.sofortzuschlag)),
                        ("wohngeld", Json::euro(z.wohngeld)),
                        ("kinderzuschlag", Json::euro(z.kinderzuschlag)),
                        ("kindergeld", Json::euro(z.kindergeld)),
                        ("netto", Json::euro(z.netto)),
                    ]),
                ),
                ("gegenproben", Json::Liste(gegenproben)),
                ("klassifikation", Json::text(eo.klassifikation)),
                ("voraussetzungen", Json::Liste(voraussetzungen)),
                ("lean_theorem", Json::text(f.lean_theorem())),
                ("lean_ursache", Json::text(f.lean_ursache())),
                ("lean_gegenprobe", Json::text(f.lean_gegenprobe())),
            ]));
        }
    }
    out
}

fn run() -> Result<(), String> {
    if std::env::args().any(|a| a == "--lean-aussagen") {
        // Wartungshilfe: die Theorem-Köpfe, die `Transfer.lean` wörtlich enthalten muss.
        for a in lean::erwartete_aussagen() {
            println!("{a}\n  decide +kernel\n");
        }
        return Ok(());
    }
    let args = argumente()?;
    let (dateien, fund) = belege::pruefen(&args.data_dir)?;
    if !lean::gegenproben_ok() {
        return Err(
            "Gegenprobe fehlgeschlagen: eine Falle bleibt trotz abgeschalteter Auslöser".into(),
        );
    }

    let quellen: Vec<Json> = dateien
        .iter()
        .map(|d| {
            Json::objekt(vec![
                ("gesetz", Json::text(&d.gesetz)),
                (
                    "datei",
                    Json::text(
                        d.pfad
                            .file_name()
                            .map(|f| f.to_string_lossy().into_owned())
                            .unwrap_or_default(),
                    ),
                ),
                ("sha256", Json::text(&d.sha256)),
                ("bytes", Json::nat(d.bytes as N)),
            ])
        })
        .collect();
    let belege_json: Vec<Json> = fund
        .iter()
        .map(|f| {
            Json::objekt(vec![
                ("parameter", Json::text(f.beleg.parameter)),
                ("wert", Json::text(f.beleg.wert)),
                ("gesetz", Json::text(f.beleg.gesetz)),
                ("einheit", Json::text(f.beleg.einheit)),
                ("textstelle", Json::text(f.beleg.textstelle)),
                ("datei", Json::text(&f.datei)),
                ("sha256", Json::text(&f.sha256)),
                ("norm_byte_von", Json::nat(f.norm_von as N)),
                ("norm_byte_bis", Json::nat(f.norm_bis as N)),
                (
                    "textstelle_byte_von",
                    f.text_von.map_or(Json::Null, |v| Json::nat(v as N)),
                ),
                (
                    "textstelle_byte_bis",
                    f.text_bis.map_or(Json::Null, |v| Json::nat(v as N)),
                ),
            ])
        })
        .collect();
    let bilder: Vec<Json> = belege::bilder_pruefen(&args.data_dir)?
        .iter()
        .map(|b| {
            Json::objekt(vec![
                ("parameter", Json::text(b.bild.parameter)),
                ("gesetz", Json::text(b.bild.gesetz)),
                ("einheit", Json::text(b.bild.einheit)),
                ("datei", Json::text(b.bild.datei)),
                ("formel", Json::text(b.bild.formel)),
                ("sha256", Json::text(&b.sha256)),
                ("bytes", Json::nat(b.bytes as N)),
            ])
        })
        .collect();
    let externe: Vec<Json> = EXTERNE_QUELLEN
        .iter()
        .map(|q| {
            Json::objekt(vec![
                ("parameter", Json::text(q.parameter)),
                ("wert", Json::text(q.wert)),
                ("rechtsgrundlage", Json::text(q.rechtsgrundlage)),
                ("quelle", Json::text(q.quelle)),
                ("sha256", q.sha256.map_or(Json::Null, Json::text)),
            ])
        })
        .collect();
    let fallen = fallen_json();
    let anzahl_fallen = fallen.len();
    let doc = Json::objekt(vec![
        ("schema", Json::text("leanrecht.transfer_2026/v1")),
        (
            "beschreibung",
            Json::text(
                "Grenzbelastung von Erwerbseinkommen 2026 (Einkommensteuer, Solidaritätszuschlag, Sozialversicherung, \
                 Grundsicherungsgeld nach SGB II, Wohngeld, Kinderzuschlag, Kindergeld) in exakter Ganzzahlarithmetik; \
                 alle Fallen (Netto sinkt bei steigendem Brutto) sind in Lean 4 im Kernel bewiesen.",
            ),
        ),
        (
            "einheiten",
            Json::objekt(vec![
                (
                    "betraege",
                    Json::text("Euro je Monat, exakte Dezimalzahlen (intern Cent)"),
                ),
                (
                    "grenzbelastung_prozent",
                    Json::text("(Δbrutto − Δnetto)/Δbrutto zum vorigen Gitterpunkt, exakt"),
                ),
                (
                    "grenzbelastung_mittel_prozent",
                    Json::text("über brutto_von → brutto_bis, kaufmännisch auf 0,01 % gerundet"),
                ),
                (
                    "gitter",
                    Json::text(
                        "Bruttomonatsentgelt 0 bis 6 000 Euro in 10-Euro-Schritten (601 Punkte)",
                    ),
                ),
                (
                    "buergergeld",
                    Json::text(
                        "Grundsicherungsgeld nach SGB II (Fassung ab 1. Juli 2026) einschließlich Sofortzuschlag nach § 72 SGB II",
                    ),
                ),
            ]),
        ),
        (
            "lean",
            Json::objekt(vec![
                ("modul", Json::text("LeanRecht.Transfer")),
                ("datei", Json::text("lean/LeanRecht/Transfer.lean")),
                ("gitter", Json::text(format!("lean/{}", lean::GITTER_DATEI))),
                (
                    "pruefung",
                    Json::text("cd lean && lake env lean LeanRecht/Transfer.lean"),
                ),
                (
                    "taktik",
                    Json::text(
                        "decide +kernel (keine native_decide, kein sorry, keine eigenen Axiome)",
                    ),
                ),
            ]),
        ),
        ("quellen", Json::Liste(quellen)),
        ("belege", Json::Liste(belege_json)),
        ("formelbilder", Json::Liste(bilder)),
        ("annahme_parameter", Json::Liste(externe)),
        (
            "abgeleitete_parameter",
            Json::objekt(vec![
                (
                    "geringfuegigkeitsgrenze_eur",
                    Json::euro(geringfuegigkeitsgrenze(&GESETZ) as i128),
                ),
                (
                    "gesamtsozialversicherungsbeitragssatz_prozent",
                    Json::Zahl(dezimal(gesamtsv_satz(&GESETZ, &ANNAHMEN) as i128, 2)),
                ),
                (
                    "faktor_f",
                    Json::Zahl(dezimal(faktor_f(&GESETZ, &ANNAHMEN) as i128, 4)),
                ),
                (
                    "kv_satz_arbeitnehmer_prozent",
                    Json::Zahl(dezimal(
                        leanrecht_transfer::modell::kv_satz_an(&GESETZ, &ANNAHMEN) as i128,
                        2,
                    )),
                ),
            ]),
        ),
        (
            "haushalte",
            Json::Liste(haushalte().iter().map(haushalt_json).collect()),
        ),
        ("fallen", Json::Liste(fallen)),
    ]);

    if let Some(p) = args.out.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    std::fs::write(&args.out, doc.als_text())
        .map_err(|e| format!("{}: {e}", args.out.display()))?;
    if let Some(p) = &args.lean_gitter {
        std::fs::write(p, lean::gitter_datei()).map_err(|e| format!("{}: {e}", p.display()))?;
        eprintln!("Lean-Gitter geschrieben: {}", p.display());
    }
    eprintln!(
        "{} Belege in {} Gesetzen geprüft, {} Fallen, geschrieben: {}",
        fund.len(),
        dateien.len(),
        anzahl_fallen,
        args.out.display()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("transfer-export: {e}");
            ExitCode::FAILURE
        }
    }
}
