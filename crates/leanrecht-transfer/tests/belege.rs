//! Belege gegen die GII-XML und Reproduzierbarkeit des JSON-Exports.
//! Ohne `data/gii` (frischer Checkout ohne Rohdaten) werden diese Tests übersprungen.

use std::path::PathBuf;
use std::process::Command;

use leanrecht_transfer::belege::{bilder_pruefen, normalisieren, pruefen};
use leanrecht_transfer::gesetz::BELEGE;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn data_dir() -> Option<PathBuf> {
    let d = root().join("data/gii");
    if d.join("xml").is_dir() {
        Some(d)
    } else {
        eprintln!("data/gii fehlt – Belegtests übersprungen");
        None
    }
}

#[test]
fn normalisierung_wie_im_export() {
    assert_eq!(
        normalisieren("<P>1. bis 12&#160;348</P>\n  <P>Euro</P>"),
        " 1. bis 12&#160;348 Euro "
    );
    assert_eq!(normalisieren("a<br/>b"), "a b");
}

#[test]
fn alle_belege_stehen_woertlich_in_der_xml() {
    let Some(d) = data_dir() else { return };
    let (dateien, fund) = pruefen(&d).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(fund.len(), BELEGE.len());
    assert_eq!(dateien.len(), 16);
    let sha = |g: &str| {
        dateien
            .iter()
            .find(|x| x.gesetz == g)
            .unwrap()
            .sha256
            .clone()
    };
    assert_eq!(
        sha("estg"),
        "4fe840484ba536a3fc53c61333ad1e92b96d0c3e739d9f1cf6ed3e256638cb51"
    );
    assert_eq!(
        sha("sgb_2"),
        "cc8dcb90d60d89dd389233629d8051d5fff537907a69e2bbfb6257bda0f3d3df"
    );
    assert_eq!(
        sha("wogg"),
        "3d0a31c4eecf0351b0b9e4e2639329cf77493d55b11f44ed70d046643f464ba9"
    );
    assert_eq!(
        sha("bkgg_1996"),
        "5df8172355832dfd4b418f8bb1ef4848aff29bd5b0135cba60b6fd663a2be8b8"
    );
    // § 11 Abs. 2 BKGG steht wörtlich (ohne Tags dazwischen) im Rohtext der XML.
    let rundung = fund
        .iter()
        .find(|f| f.beleg.parameter == "KiZ-Rundung Auszahlung")
        .unwrap();
    assert!(rundung.text_von.is_some() && rundung.norm_von <= rundung.text_von.unwrap());
    assert!(rundung.text_bis.unwrap() <= rundung.norm_bis);
}

#[test]
fn formelbilder_des_uebergangsbereichs() {
    let Some(d) = data_dir() else { return };
    let bilder = bilder_pruefen(&d).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(bilder.len(), 2);
    assert!(bilder.iter().all(|b| b.sha256.len() == 64 && b.bytes > 0));
}

#[test]
fn export_ist_reproduzierbar() {
    let Some(d) = data_dir() else { return };
    let ziel = root().join("results/transfer_2026.json");
    let tmp = std::env::temp_dir().join(format!("transfer_2026_{}.json", std::process::id()));
    let status = Command::new(env!("CARGO_BIN_EXE_transfer-export"))
        .args([
            "--data-dir".as_ref(),
            d.as_os_str(),
            "--out".as_ref(),
            tmp.as_os_str(),
        ])
        .status()
        .expect("transfer-export startet");
    assert!(status.success());
    let neu = std::fs::read_to_string(&tmp).unwrap();
    let _ = std::fs::remove_file(&tmp);
    for feld in [
        "\"brutto_von\"",
        "\"netto_verlust_eur\"",
        "\"ursache_paragrafen\"",
        "\"lean_theorem\"",
        "\"grenzbelastung_prozent\"",
        "\"sha256\"",
    ] {
        assert!(neu.contains(feld), "{feld} fehlt");
    }
    if let Ok(alt) = std::fs::read_to_string(&ziel) {
        assert!(
            alt == neu,
            "results/transfer_2026.json veraltet: transfer-export neu ausführen"
        );
    }
}
