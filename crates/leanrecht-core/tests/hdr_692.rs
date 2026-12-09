//! The real HdR prose of BR-Drs. 692/26 compiles to exactly the hand-checked fixture.

use leanrecht_core::gii::sha256_hex;
use leanrecht_core::hdr::{self, PatchBatch, VERKUENDUNG};
use leanrecht_core::patch::{Aenderungsgesetz, Inkrafttreten, PatchOp};
use leanrecht_core::sanctions::korpus_aus_slugs;
use std::path::{Path, PathBuf};

const PROSA_SHA256: &str = "22b8618c911a8154f36b641966b22882094f9d14eda9967688b8eb53e1d84747";

fn wurzel() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn data_dir() -> Option<PathBuf> {
    let d = wurzel().join("data/gii");
    d.join("xml/ao_1977").exists().then_some(d)
}

#[test]
fn prose_fixture_is_pinned() {
    let bytes = std::fs::read(wurzel().join("fixtures/br_drs_692_26_hdr.txt")).unwrap();
    assert_eq!(sha256_hex(&bytes), PROSA_SHA256);
}

#[test]
fn br_drs_692_26_prose_compiles_to_fixture_patch_batch() {
    let Some(d) = data_dir() else { return };
    let reg = korpus_aus_slugs(&d, &["ao_1977", "gwg_2017"]).unwrap().registry;
    let (e, sha) =
        hdr::kompiliere_datei(&wurzel().join("fixtures/br_drs_692_26_hdr.txt"), &reg).unwrap();
    assert_eq!(sha, PROSA_SHA256);
    let json = Aenderungsgesetz::laden(&wurzel().join("fixtures/br_drs_692_26.json")).unwrap();

    let kompiliert: PatchBatch = hdr::patch_batch(&e.gesetz, VERKUENDUNG);
    let erwartet: PatchBatch = hdr::patch_batch(&json, VERKUENDUNG);
    assert_eq!(kompiliert, erwartet);
    assert_eq!(kompiliert.wirksam.len(), 2);
    assert_eq!(
        kompiliert.unentscheidbar,
        vec!["Art. 13 Nr. 1 Buchst. b", "Art. 23 Abs. 9", "Art. 9"]
    );
    assert_eq!(e.gesetz.inkrafttretensvorschrift, json.inkrafttretensvorschrift);
    assert_eq!(e.gesetz.drucksache, json.drucksache);
    assert_eq!(e.gesetz.titel, json.titel);
    assert_eq!(e.gesetz.quelle, json.quelle);
    assert_eq!(e.gesetz.stichtag, json.stichtag);
    // Nothing in the excerpt is unsupported; the three omissions are reported, not hidden.
    assert_eq!(e.nicht_unterstuetzt().count(), 0);
    assert_eq!(e.auslassungen, 3);
    let nr30 = e.befehle.iter().find(|b| b.gliederung == "Nr. 30").unwrap();
    assert_eq!((nr30.artikel.as_str(), nr30.seite), ("Art. 19", Some(104)));
    assert!(matches!(&nr30.op, PatchOp::InsertParagraf { enbez, .. } if enbez == "§ 50a"));
    let ereignisse = e
        .termine
        .iter()
        .filter(|t| matches!(t.inkrafttreten, Inkrafttreten::Ereignisabhaengig(_)))
        .count();
    assert_eq!(ereignisse, 3);
}
