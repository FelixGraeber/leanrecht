//! Parser für das bayerische Landesrecht (`data/bayern/<slug>/*.md`, gesetze-bayern.de).
//!
//! Ein Verzeichnis = ein Gesetz; `000-titel.md` trägt Titel, Kurzbezeichnung und Stand,
//! `README.md` die Liste aller Vorschriften mit Datei, je Vorschrift eine Datei
//! (`art-003.md`, `par-001.md`) mit Überschrift `# Art. 3 …`. Ergebnis ist derselbe
//! vierwertige [`NormIndex`] wie für das Bundesrecht (Slug `by_<verzeichnis>`).
//!
//! Provenienz: `source_sha256` ist der SHA-256 über die nach Dateinamen sortierte Verkettung
//! aller `.md`-Dateien des Verzeichnisses; je Einheit stehen Datei, Datei-SHA-256 und der
//! Byte-Span **innerhalb dieser Datei** in [`EinheitDatei`].

use crate::gliederung::{gliedern, titel_mit_wegfall};
use crate::text::zeilen;
use anyhow::{Context, Result};
use leanrecht_core::gii::{clean_ws, sha256_hex};
use leanrecht_core::model::{EinheitStatus, NormEinheit, NormIndex};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static EINHEIT_KOPF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^# (Art\.|§)\s?(\d{1,3}[a-z]{0,2})\b\s*(.*)$").unwrap());
static README_ZEILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\| ([^|]+?) \| \[([^\]]+)\]\(([^)]+)\)").unwrap());
static README_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"<(https://www\.gesetze-bayern\.de/Content/Document/([A-Za-z0-9_\-]+))>").unwrap()
});
/// Zweite Titelzeile „(Bayerisches Naturschutzgesetz – BayNatSchG)“ bzw. „(KAG)“; Fundstellen
/// wie „(GVBl. S. 82)“ oder „(BayRS II S. 241)“ sind keine Kurzbezeichnung.
static KUERZEL_ZEILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\(([^()]{2,140})\)$").unwrap());
static FUNDSTELLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:GVBl\.|BayRS|BayBS|GBl\.|S\. \d)").unwrap());

/// „Bayerisches Naturschutzgesetz – BayNatSchG“ → (Some("Bayerisches Naturschutzgesetz"),
/// "BayNatSchG"); „KAG“ → (None, "KAG").
fn kurzbezeichnung(zeile: &str) -> (Option<String>, String) {
    match zeile
        .rsplit_once(" – ")
        .or_else(|| zeile.rsplit_once(" - "))
    {
        Some((lang, kurz)) => (Some(clean_ws(lang)), clean_ws(kurz)),
        None => (None, clean_ws(zeile)),
    }
}
static ZULETZT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"zuletzt (?:durch|am)[^.]*?geändert worden ist").unwrap());

#[derive(Debug, Clone, Serialize)]
pub struct EinheitDatei {
    pub datei: String,
    pub datei_sha256: String,
    /// Byte-Span der Einheit innerhalb von `datei`.
    pub byte_span: (usize, usize),
}

/// Ein bayerisches Gesetz bzw. eine Verordnung.
#[derive(Debug, Clone, Serialize)]
pub struct Landesgesetz {
    /// Verzeichnisname („baykag“).
    pub verzeichnis: String,
    pub titel: String,
    /// Kurzbezeichnung aus dem Titel („KAG“, „BayNatSchG“).
    pub kuerzel: Option<String>,
    /// Amtliche Kurzform des Titels vor dem Kürzel („Bayerisches Naturschutzgesetz“).
    pub kurztitel: Option<String>,
    /// Dokumentkennung von gesetze-bayern.de („BayKAG“).
    pub dokument_id: Option<String>,
    pub quelle_url: Option<String>,
    pub fassung_stand: String,
    pub source_sha256: String,
    pub dateien: usize,
    pub vorschriften_readme: usize,
    pub einheiten: usize,
    pub weggefallen: usize,
    pub vollstaendig: bool,
    pub unvollstaendig_grund: Option<String>,
    #[serde(skip)]
    pub index: NormIndex,
    #[serde(skip)]
    pub einheit_dateien: BTreeMap<String, EinheitDatei>,
}

pub fn by_slug(verzeichnis: &str) -> String {
    format!("by_{verzeichnis}")
}

/// Parst ein Gesetzesverzeichnis.
pub fn parse_verzeichnis(dir: &Path) -> Result<Landesgesetz> {
    let verzeichnis = dir
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .with_context(|| format!("{}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    files.sort();
    let mut alles: Vec<u8> = Vec::new();
    let mut inhalte: Vec<(String, String)> = Vec::new();
    for f in &files {
        let b = std::fs::read(f).with_context(|| format!("{}", f.display()))?;
        alles.extend_from_slice(&b);
        let name = f
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        inhalte.push((name, String::from_utf8_lossy(&b).into_owned()));
    }
    let source_sha256 = sha256_hex(&alles);
    let mut grund: Vec<String> = Vec::new();

    let titel_md = inhalte
        .iter()
        .find(|(n, _)| n == "000-titel.md")
        .map(|(_, t)| t.as_str())
        .unwrap_or("");
    let tz: Vec<&str> = titel_md.lines().map(str::trim).collect();
    let titel = tz
        .first()
        .and_then(|l| l.strip_prefix("# "))
        .map(clean_ws)
        .unwrap_or_else(|| verzeichnis.clone());
    let (kurztitel, kuerzel) = tz
        .iter()
        .skip(1)
        .take(3)
        .find_map(|l| {
            KUERZEL_ZEILE
                .captures(l)
                .filter(|c| !FUNDSTELLE.is_match(&c[1]))
                .map(|c| kurzbezeichnung(&c[1]))
        })
        .map_or((None, None), |(lang, kurz)| (lang, Some(kurz)));
    let fassung_stand = tz
        .iter()
        .find(|l| ZULETZT.is_match(l))
        .map(|l| clean_ws(l))
        .unwrap_or_else(|| "Stand unbekannt".into());

    let readme = inhalte
        .iter()
        .find(|(n, _)| n == "README.md")
        .map(|(_, t)| t.as_str())
        .unwrap_or("");
    let (quelle_url, dokument_id) = README_URL
        .captures(readme)
        .map(|c| (Some(c[1].to_string()), Some(c[2].to_string())))
        .unwrap_or((None, None));
    let readme_dateien: Vec<(String, String)> = readme
        .lines()
        .filter_map(|l| {
            README_ZEILE
                .captures(l)
                .map(|c| (c[1].trim().to_string(), c[3].trim().to_string()))
        })
        .collect();
    if readme_dateien.is_empty() {
        grund.push("README ohne Vorschriftenliste".into());
    }
    for (prov, datei) in &readme_dateien {
        if !inhalte.iter().any(|(n, _)| n == datei) {
            grund.push(format!("{prov}: Datei {datei} fehlt"));
        }
    }

    let mut einheiten: Vec<NormEinheit> = Vec::new();
    let mut einheit_dateien = BTreeMap::new();
    for (name, text) in &inhalte {
        if name == "README.md" || name == "000-titel.md" {
            continue;
        }
        let datei_sha = sha256_hex(text.as_bytes());
        let z = zeilen(text);
        let koepfe: Vec<usize> = z
            .iter()
            .enumerate()
            .filter(|(_, l)| l.text.starts_with('#'))
            .map(|(i, _)| i)
            .collect();
        for (k, &i) in koepfe.iter().enumerate() {
            let Some(m) = EINHEIT_KOPF.captures(z[i].text) else {
                continue;
            };
            let enbez = format!("{} {}", &m[1], &m[2]);
            let titel_e = clean_ws(&m[3]);
            let ende = koepfe.get(k + 1).copied().unwrap_or(z.len());
            let koerper = &z[i + 1..ende];
            let g = gliedern(koerper);
            let weg = titel_mit_wegfall(&titel_e) || g.nur_wegfall;
            let status = if weg {
                EinheitStatus::Weggefallen
            } else {
                EinheitStatus::Aktiv
            };
            let letzte = koerper
                .iter()
                .rev()
                .find(|l| !l.leer())
                .map(|l| l.ende)
                .unwrap_or(z[i].ende);
            einheit_dateien.insert(
                enbez.clone(),
                EinheitDatei {
                    datei: format!("{verzeichnis}/{name}"),
                    datei_sha256: datei_sha.clone(),
                    byte_span: (z[i].start, letzte),
                },
            );
            let absaetze: Vec<String> = g.absaetze.iter().map(|a| a.label.clone()).collect();
            let nummern = g
                .absaetze
                .iter()
                .flat_map(|a| {
                    a.nummern
                        .iter()
                        .map(move |n| format!("{}/{}", a.label, n.label))
                })
                .collect();
            einheiten.push(NormEinheit {
                enbez: enbez.clone(),
                enbez_roh: z[i].text.trim_start_matches("# ").to_string(),
                doknr: format!("{verzeichnis}/{name}"),
                titel: (!titel_e.is_empty()).then_some(titel_e),
                status,
                absaetze: if weg { Vec::new() } else { absaetze },
                nummern: if weg { Vec::new() } else { nummern },
                gliederung_bekannt: g.bekannt && !weg,
                gliederung: if weg { Vec::new() } else { g.absaetze },
                text: g.text,
                fussnoten: String::new(),
                kursiv: Vec::new(),
                byte_span: (z[i].start, letzte),
                aus_bereich: None,
            });
        }
    }
    // Reihenfolge des README (amtliche Gliederung), sonst Dateiname.
    let rang: BTreeMap<String, usize> = readme_dateien
        .iter()
        .enumerate()
        .map(|(i, (p, _))| (p.clone(), i))
        .collect();
    einheiten.sort_by_key(|e| rang.get(&e.enbez).copied().unwrap_or(usize::MAX));
    let mut gesehen = std::collections::BTreeSet::new();
    let doppelt: Vec<String> = einheiten
        .iter()
        .filter(|e| !gesehen.insert(e.enbez.clone()))
        .map(|e| e.enbez.clone())
        .collect();
    if !doppelt.is_empty() {
        grund.push(format!("doppelte Einheiten {}", doppelt.join(", ")));
    }
    if einheiten.is_empty() {
        grund.push("keine Einheiten".into());
    }
    let vollstaendig = grund.is_empty();
    let weggefallen = einheiten
        .iter()
        .filter(|e| e.status == EinheitStatus::Weggefallen)
        .count();
    // Anzeige: zwei- und dreibuchstabige Landeskürzel („GO“, „KAG“, „KG“) kollidieren mit
    // Bundesbezeichnungen; dann gilt die Dokumentkennung von gesetze-bayern.de („BayGO“).
    let jurabk = match (&kuerzel, &dokument_id) {
        (Some(k), Some(d)) if k.chars().count() <= 3 && *d == format!("Bay{k}") => d.clone(),
        (Some(k), _) => k.clone(),
        (None, Some(d)) => d.clone(),
        (None, None) => verzeichnis.clone(),
    };
    let index = NormIndex {
        bjnr_doknr: dokument_id
            .clone()
            .unwrap_or_else(|| format!("BY-{verzeichnis}")),
        gii_slug: by_slug(&verzeichnis),
        source_path: dir.to_string_lossy().to_string(),
        source_sha256: source_sha256.clone(),
        source_bytes: alles.len(),
        builddate: String::new(),
        jurabk,
        amtabk: dokument_id.clone(),
        kurzue: kuerzel.clone(),
        langue: Some(titel.clone()),
        ausfertigung_datum: None,
        fassung_stand: fassung_stand.clone(),
        standangaben: Vec::new(),
        vollstaendig,
        unvollstaendig_grund: (!vollstaendig).then(|| grund.join("; ")),
        einheiten,
        bereiche: Vec::new(),
        goldlabels: Vec::new(),
    };
    Ok(Landesgesetz {
        verzeichnis,
        titel,
        kuerzel,
        kurztitel,
        dokument_id,
        quelle_url,
        fassung_stand,
        source_sha256,
        dateien: files.len(),
        vorschriften_readme: readme_dateien.len(),
        einheiten: index.einheiten.len(),
        weggefallen,
        vollstaendig,
        unvollstaendig_grund: index.unvollstaendig_grund.clone(),
        index,
        einheit_dateien,
    })
}

/// Parst alle Gesetzesverzeichnisse unter `bayern_dir` parallel, sortiert nach Verzeichnis.
pub fn laden(bayern_dir: &Path) -> Result<Vec<Landesgesetz>> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(bayern_dir)
        .with_context(|| format!("{}", bayern_dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    let mut v: Vec<Landesgesetz> = dirs
        .par_iter()
        .map(|d| parse_verzeichnis(d))
        .collect::<Result<_>>()?;
    v.sort_by(|a, b| a.verzeichnis.cmp(&b.verzeichnis));
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use leanrecht_core::model::{Pfad, PruefStatus, pruefe_pfad};

    fn schreiben(dir: &Path, name: &str, text: &str) {
        std::fs::write(dir.join(name), text).unwrap();
    }

    #[test]
    fn kurzbezeichnung_statt_fundstelle() {
        assert_eq!(
            kurzbezeichnung("Bayerisches Naturschutzgesetz – BayNatSchG"),
            (
                Some("Bayerisches Naturschutzgesetz".into()),
                "BayNatSchG".into()
            )
        );
        assert_eq!(kurzbezeichnung("KAG"), (None, "KAG".into()));
        for f in ["GVBl. S. 82", "BayRS II S. 241", "GVBl. S. 366; 2014 S. 20"] {
            assert!(FUNDSTELLE.is_match(f), "{f}");
        }
        assert!(!FUNDSTELLE.is_match("Gemeindeordnung – GO"));
    }

    #[test]
    fn verzeichnis_mit_wegfall_und_absaetzen() {
        let base = std::env::temp_dir().join(format!("leanrecht_by_{}", std::process::id()));
        let dir = base.join("baytestg");
        std::fs::create_dir_all(&dir).unwrap();
        schreiben(
            &dir,
            "000-titel.md",
            "# Testgesetz\n(TestG)\nin der Fassung vom 1. Januar 2000\nTestgesetz (TestG) …, das zuletzt durch Gesetz vom 1. Mai 2025 (GVBl. S. 1) geändert worden ist\n",
        );
        schreiben(
            &dir,
            "README.md",
            "# Testgesetz\n\nTestG · 1 versions · <https://www.gesetze-bayern.de/Content/Document/BayTestG>\n\n| Provision | File | Changes | Last changed |\n| --- | --- | ---: | --- |\n| Titel | [000-titel.md](000-titel.md) | 0 |  |\n| Art. 1 | [art-001.md](art-001.md) | 0 |  |\n| Art. 2 | [art-002.md](art-002.md) | 0 |  |\n",
        );
        schreiben(
            &dir,
            "art-001.md",
            "## I. Abschnitt\n# Art. 1 Grundsatz\n(1) Satz.\n(2) Mit Geldbuße kann belegt werden, wer\n1. eins,\n2. zwei.\n",
        );
        schreiben(&dir, "art-002.md", "# Art. 2 (aufgehoben)\n");
        let g = parse_verzeichnis(&dir).unwrap();
        assert!(g.vollstaendig, "{:?}", g.unvollstaendig_grund);
        assert_eq!(g.kuerzel.as_deref(), Some("TestG"));
        assert_eq!(g.kurztitel, None);
        assert_eq!(g.dokument_id.as_deref(), Some("BayTestG"));
        assert_eq!(g.index.gii_slug, "by_baytestg");
        assert_eq!(g.weggefallen, 1);
        let p = Pfad {
            absatz: Some("2".into()),
            nummer: Some("3".into()),
            ..Pfad::default()
        };
        assert_eq!(
            pruefe_pfad(&g.index, "Art. 1", &p),
            PruefStatus::ZielFehltInVollstaendigemDokument
        );
        assert_eq!(
            pruefe_pfad(&g.index, "Art. 2", &Pfad::default()),
            PruefStatus::ZielAufgehoben
        );
        assert_eq!(
            pruefe_pfad(&g.index, "Art. 9", &Pfad::default()),
            PruefStatus::ZielFehltInVollstaendigemDokument
        );
        let d = &g.einheit_dateien["Art. 1"];
        let roh = std::fs::read_to_string(dir.join("art-001.md")).unwrap();
        assert!(roh[d.byte_span.0..d.byte_span.1].starts_with("# Art. 1 Grundsatz"));
        // Fehlende Datei → unvollständig, nie „fehlt“ behaupten.
        std::fs::remove_file(dir.join("art-002.md")).unwrap();
        let g = parse_verzeichnis(&dir).unwrap();
        assert!(!g.vollstaendig);
        assert_eq!(
            pruefe_pfad(&g.index, "Art. 9", &Pfad::default()),
            PruefStatus::DatenlageOffen
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}
