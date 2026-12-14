//! Lean-4-Zertifikate für Münchner Befunde unter `lean/LeanRecht/Muenchen/Certs/`.
//!
//! Jedes Modul importiert nur `LeanRecht.Muenchen.Kernel`, trägt Zitat, Quell-SHA-256 und
//! Byte-Span und beweist den exakten Prüfstatus mit `decide +kernel`:
//! `pruefeVerweisDreistufig zielIndex verweis = …` bzw. `pruefeErlass register stichtag n = …`.

use crate::erlasse::{STICHTAG, TOTE_ERLASSE};
use crate::scan::{Befund, Stufe};
use crate::stadtrecht::muc_slug;
use anyhow::Result;
use leanrecht_core::lean_gen::{
    Auswahl, Zertifikat, dokument_index, gegenbeleg, lean_str, modulname, normort, pruef_status,
    verweis,
};
use leanrecht_core::model::NormIndex;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

pub const MARKER: &str = "-- leanrecht:generated (muenchen-scan)";
pub const CERT_DIR: &str = "LeanRecht/Muenchen/Certs";

fn kommentar(s: &str) -> String {
    s.replace("-/", "- /").replace("/-", "/ -")
}

/// Kopfkommentar mit Provenienz und geöffneter Namespace des Zertifikatsmoduls.
fn kopf(s: &mut String, b: &Befund, modul: &str, titel: &str) {
    let _ = writeln!(s, "{MARKER} — nicht von Hand bearbeiten");
    let _ = writeln!(s, "import LeanRecht.Muenchen.Kernel\n");
    let _ = writeln!(s, "/-!\n# Münchner Befund `{}`\n", kommentar(&b.id));
    let _ = writeln!(s, "{}\n", kommentar(titel));
    let _ = writeln!(
        s,
        "* Satzung: Stadtrecht Nr. {} ({}) — {}",
        b.satzung_nr,
        kommentar(&b.satzung_kurztitel),
        b.quelle_url
    );
    let _ = writeln!(
        s,
        "* Kategorie: `{:?}`, Konfidenz: `{:?}`",
        b.kategorie, b.konfidenz
    );
    let _ = writeln!(s, "* Fundtext: „{}“", kommentar(&b.fundtext));
    let _ = writeln!(s, "* Zitat: „{}“", kommentar(&b.zitat));
    let _ = writeln!(
        s,
        "* Quelle: `{}` (SHA-256 `{}`), Bytes [{}, {})",
        kommentar(&b.source_path),
        b.source_sha256,
        b.byte_span.0,
        b.byte_span.1
    );
    if let Some(z) = &b.ziel {
        let _ = writeln!(
            s,
            "* Ziel: {} {}{} — {} (SHA-256 `{}`{})",
            kommentar(&z.bezeichnung),
            kommentar(&z.einheit),
            kommentar(&z.pfad),
            kommentar(&z.detail),
            z.source_sha256,
            z.datei
                .as_ref()
                .map(|d| format!(
                    ", Datei `{}` SHA-256 `{}`",
                    kommentar(d),
                    z.datei_sha256.clone().unwrap_or_default()
                ))
                .unwrap_or_default()
        );
        let _ = writeln!(s, "* Fassung des Ziels: {}", kommentar(&z.fassung_stand));
    }
    if let Some(e) = &b.erlass {
        let _ = writeln!(
            s,
            "* Aufgehoben ab {} — Nachfolger: {} — Beleg: {}",
            e.aufgehoben_ab,
            kommentar(&e.nachfolger),
            kommentar(&e.beleg)
        );
    }
    let _ = writeln!(s, "* Gegenbeleg: {}", kommentar(&gegenbeleg(&b.gegenbeleg)));
    if b.erlassbehoerde.fremd {
        let _ = writeln!(
            s,
            "* Erlassbehörde: {} (nicht die Landeshauptstadt)",
            kommentar(&b.erlassbehoerde.name)
        );
    }
    if let Some(a) = &b.audit {
        let _ = writeln!(
            s,
            "* Live-Audit {} ({}): `{}`{} — {}",
            a.live_geprueft,
            a.live_url,
            a.urteil.name(),
            a.nachfolgenorm
                .as_ref()
                .map(|n| format!(", Nachfolgenorm {}", kommentar(n)))
                .unwrap_or_default(),
            kommentar(&a.begruendung)
        );
        let _ = writeln!(
            s,
            "* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das \
             juristische Urteil stammt aus dem Live-Audit, nicht aus Lean."
        );
    }
    let _ = writeln!(s, "-/\n");
    let _ = writeln!(
        s,
        "namespace LeanRecht.Muenchen.Certs.{modul}\nopen LeanRecht LeanRecht.Muenchen\n"
    );
}

/// Schließt den Namespace und legt den Zieldateipfad fest.
fn abschluss(lean_dir: &Path, modul: &str, mut s: String) -> Zertifikat {
    let _ = writeln!(s, "end LeanRecht.Muenchen.Certs.{modul}");
    Zertifikat {
        datei: lean_dir.join(CERT_DIR).join(format!("{modul}.lean")),
        modul: format!("LeanRecht.Muenchen.Certs.{modul}"),
        inhalt: s,
    }
}

/// Zertifikat für einen Verweisbefund (A: intra, B: München → Bayern / Bund).
pub fn verweis_zertifikat(lean_dir: &Path, b: &Befund, ziel: &NormIndex) -> Option<Zertifikat> {
    let v = b.verweis.as_ref()?;
    let modul = modulname("M", &b.id);
    let mut s = String::new();
    let stufe = match b.ziel.as_ref() {
        Some(z) if z.stufe == Stufe::Muenchen && z.slug != muc_slug(&b.satzung_slug) => {
            "München → andere Münchner Satzung"
        }
        Some(z) if z.stufe == Stufe::Muenchen => "innerhalb der Satzung",
        Some(z) if z.stufe == Stufe::Bayern => "München → Freistaat Bayern",
        _ => "München → Bund",
    };
    kopf(
        &mut s,
        b,
        &modul,
        &format!(
            "{} {} verweist ({stufe}) auf {} — Prüfstatus {}.",
            b.satzung_kurztitel,
            b.stelle,
            v.ziel_anzeige(),
            pruef_status(b.status)
        ),
    );
    let auswahl = Auswahl::fuer(ziel, &[v]);
    let _ = writeln!(
        s,
        "def zielIndex : DokumentIndex :=\n  {}\n",
        dokument_index(ziel, &auswahl, ziel.vollstaendig)
    );
    let _ = writeln!(s, "def verweis : Verweis :=\n  {}\n", verweis(v));
    let hinweise = b
        .ziel
        .as_ref()
        .map(|z| lean_str(&z.detail))
        .unwrap_or_default();
    let _ = writeln!(
        s,
        "def zertifikat : Zertifikat :=\n  {{ befundId := {}, verweis := verweis, status := {},\n    gegenbeleg := {},\n    hinweise := [{}] }}\n",
        lean_str(&b.id),
        pruef_status(b.status),
        gegenbeleg(&b.gegenbeleg),
        hinweise
    );
    let _ = writeln!(s, "set_option maxRecDepth 200000 in");
    let _ = writeln!(
        s,
        "theorem befund : pruefeVerweisDreistufig zielIndex verweis = {} := by decide +kernel\n",
        pruef_status(b.status)
    );
    let _ = writeln!(
        s,
        "theorem zertifikat_gilt :\n    pruefeVerweisDreistufig zielIndex zertifikat.verweis = zertifikat.status :=\n  befund\n"
    );
    Some(abschluss(lean_dir, &modul, s))
}

/// Lean-Literal des kuratierten Registers aufgehobener Gesetze.
pub fn register_literal() -> String {
    let e: Vec<String> = TOTE_ERLASSE
        .iter()
        .map(|e| {
            format!(
                "{{ id := {}, name := {}, aufgehobenAb := some {}, nachfolger := {} }}",
                lean_str(e.id),
                lean_str(e.name),
                e.aufgehoben_ab,
                lean_str(e.nachfolger)
            )
        })
        .collect();
    format!("[\n    {}]", e.join(",\n    "))
}

/// Zertifikat für die dynamische Nennung eines aufgehobenen Gesetzes.
pub fn erlass_zertifikat(lean_dir: &Path, b: &Befund, quelle: &NormIndex) -> Option<Zertifikat> {
    let e = b.erlass.as_ref()?;
    let modul = modulname("E", &b.id);
    let mut s = String::new();
    kopf(
        &mut s,
        b,
        &modul,
        &format!(
            "{} {} nennt dynamisch das {} (aufgehoben ab {}) — Prüfstatus {}.",
            b.satzung_kurztitel,
            b.stelle,
            e.name,
            e.aufgehoben_ab,
            pruef_status(b.status)
        ),
    );
    let _ = writeln!(
        s,
        "/-- Kuratiertes Register (Stand {STICHTAG}); Namen außerhalb bleiben `datenlageOffen`. -/"
    );
    let _ = writeln!(
        s,
        "def register : List ErlassEintrag := {}\n",
        register_literal()
    );
    let ort = quelle.ort(&b.einheit, b.pfad.clone(), b.byte_span);
    let _ = writeln!(
        s,
        "def nennung : ErlassNennung :=\n  {{ quelle := {},\n    zitat := {},\n    erlassId := {}, zeitbindung := .dynamisch }}\n",
        normort(&ort),
        lean_str(&b.zitat),
        lean_str(&e.id)
    );
    let _ = writeln!(
        s,
        "theorem befund : pruefeErlass register {STICHTAG} nennung = {} := by decide +kernel\n",
        pruef_status(b.status)
    );
    let _ = writeln!(
        s,
        "/-- Dieselbe Nennung als statische Fassung wäre nie ein Bruch. -/\ntheorem statisch_waere_offen :\n    pruefeErlass register {STICHTAG} {{ nennung with zeitbindung := .statisch \"vom …\" }} = .datenlageOffen := by\n  decide +kernel\n"
    );
    Some(abschluss(lean_dir, &modul, s))
}

/// Entfernt früher erzeugte Münchner Zertifikate (nie handgeschriebene Dateien).
pub fn alte_entfernen(lean_dir: &Path, behalten: &BTreeSet<PathBuf>) -> Result<usize> {
    let dir = lean_dir.join(CERT_DIR);
    let mut n = 0;
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return Ok(0);
    };
    for e in rd {
        let p = e?.path();
        if p.extension().is_none_or(|x| x != "lean") || behalten.contains(&p) {
            continue;
        }
        let kopf = std::fs::read_to_string(&p).unwrap_or_default();
        if kopf.lines().next().is_some_and(|l| l.starts_with(MARKER)) {
            std::fs::remove_file(&p)?;
            n += 1;
        }
    }
    Ok(n)
}

/// Schreibt `LeanRecht/Muenchen/AllCerts.lean` mit allen Modulen unter `Certs/`.
pub fn all_certs_schreiben(lean_dir: &Path) -> Result<Vec<String>> {
    let dir = lean_dir.join(CERT_DIR);
    std::fs::create_dir_all(&dir)?;
    let mut module: Vec<String> = std::fs::read_dir(&dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "lean"))
        .filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().to_string()))
        .map(|s| format!("LeanRecht.Muenchen.Certs.{s}"))
        .collect();
    module.sort();
    let mut s = String::from(
        "-- leanrecht:generated (Muenchen.AllCerts) — von `leanrecht muenchen-scan` erzeugt\nimport LeanRecht.Muenchen.Kernel\n",
    );
    for m in &module {
        let _ = writeln!(s, "import {m}");
    }
    std::fs::write(lean_dir.join("LeanRecht/Muenchen/AllCerts.lean"), s)?;
    Ok(module)
}
