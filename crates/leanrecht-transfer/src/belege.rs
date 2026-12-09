//! Belegprüfung gegen die GII-XML: SHA-256 je Gesetz und wörtliches Auffinden jeder Textstelle
//! im normalisierten Text der zitierten Einheit (Paragraf, Anlage).
//!
//! Normalisierung: jedes Tag wird durch ein Leerzeichen ersetzt, Leerraum wird zu einem
//! Leerzeichen zusammengezogen, Entitäten bleiben unverändert (die GII-Dateien der
//! verwendeten Gesetze enthalten in den zitierten Stellen keine).

use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::gesetz::{BELEGE, Beleg, FORMELBILDER, Formelbild};

#[derive(Clone, Debug)]
pub struct GesetzDatei {
    pub gesetz: String,
    pub pfad: PathBuf,
    pub sha256: String,
    pub bytes: usize,
}

#[derive(Clone, Debug)]
pub struct Fundstelle {
    pub beleg: &'static Beleg,
    pub sha256: String,
    pub datei: String,
    /// Byte-Spanne des `<norm>`-Elements in der XML-Datei.
    pub norm_von: usize,
    pub norm_bis: usize,
    /// Byte-Spanne der Textstelle selbst, wenn sie unverändert (ohne Tags/Umbrüche) im Rohtext steht.
    pub text_von: Option<usize>,
    pub text_bis: Option<usize>,
}

#[derive(Debug)]
pub struct Bildbeleg {
    pub bild: &'static Formelbild,
    pub sha256: String,
    pub bytes: usize,
}

pub struct Norm {
    pub enbez: String,
    pub text: String,
    pub von: usize,
    pub bis: usize,
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn sha256_hex(daten: &[u8]) -> String {
    hex(&Sha256::digest(daten))
}

/// Die eine XML-Datei eines Gesetzes unter `<data_dir>/xml/<gesetz>/`.
pub fn xml_pfad(data_dir: &Path, gesetz: &str) -> Result<PathBuf, String> {
    let dir = data_dir.join("xml").join(gesetz);
    let mut xml: Vec<PathBuf> = fs::read_dir(&dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "xml"))
        .collect();
    xml.sort();
    match xml.len() {
        1 => Ok(xml.remove(0)),
        n => Err(format!("{}: {n} XML-Dateien statt einer", dir.display())),
    }
}

pub fn normalisieren(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    let mut leer = false;
    for c in s.chars() {
        let c = if in_tag {
            if c == '>' {
                in_tag = false;
            }
            continue;
        } else if c == '<' {
            in_tag = true;
            ' '
        } else {
            c
        };
        if c.is_whitespace() {
            if !leer {
                out.push(' ');
                leer = true;
            }
        } else {
            out.push(c);
            leer = false;
        }
    }
    out
}

/// Alle `<norm>`-Elemente mit Einzelbezeichnung (`<enbez>`), normalisiertem Text und Byte-Spanne.
pub fn normen(xml: &str) -> Vec<Norm> {
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(off) = xml[pos..].find("<norm") {
        let von = pos + off;
        let nach = &xml[von + 5..];
        if !nach.starts_with(['>', ' ']) {
            pos = von + 5;
            continue;
        }
        let Some(ende) = xml[von..].find("</norm>") else {
            break;
        };
        let bis = von + ende + "</norm>".len();
        let n = &xml[von..bis];
        let enbez = match (n.find("<enbez>"), n.find("</enbez>")) {
            (Some(a), Some(b)) if a < b => n[a + 7..b].trim().to_string(),
            _ => String::new(),
        };
        out.push(Norm {
            enbez,
            text: normalisieren(n),
            von,
            bis,
        });
        pos = bis;
    }
    out
}

pub fn gesetz_datei(data_dir: &Path, gesetz: &str) -> Result<(GesetzDatei, String), String> {
    let pfad = xml_pfad(data_dir, gesetz)?;
    let daten = fs::read(&pfad).map_err(|e| format!("{}: {e}", pfad.display()))?;
    let sha256 = sha256_hex(&daten);
    let text = String::from_utf8(daten).map_err(|e| format!("{}: {e}", pfad.display()))?;
    Ok((
        GesetzDatei {
            gesetz: gesetz.to_string(),
            bytes: text.len(),
            pfad,
            sha256,
        },
        text,
    ))
}

/// Prüft alle Belege; Fehler, wenn eine Textstelle nicht wörtlich in ihrer Einheit steht.
pub fn pruefen(data_dir: &Path) -> Result<(Vec<GesetzDatei>, Vec<Fundstelle>), String> {
    let mut gesetze: Vec<&str> = BELEGE.iter().map(|b| b.gesetz).collect();
    gesetze.dedup();
    gesetze.sort();
    gesetze.dedup();
    let mut dateien = Vec::new();
    let mut fund = Vec::new();
    let mut fehler = Vec::new();
    for g in gesetze {
        let (datei, xml) = gesetz_datei(data_dir, g)?;
        let normen = normen(&xml);
        for b in BELEGE.iter().filter(|b| b.gesetz == g) {
            let treffer = normen
                .iter()
                .find(|n| n.enbez == b.einheit && n.text.contains(b.textstelle));
            match treffer {
                Some(n) => {
                    let text_von = xml[n.von..n.bis].find(b.textstelle).map(|o| n.von + o);
                    fund.push(Fundstelle {
                        beleg: b,
                        sha256: datei.sha256.clone(),
                        datei: datei
                            .pfad
                            .file_name()
                            .map(|f| f.to_string_lossy().into_owned())
                            .unwrap_or_default(),
                        norm_von: n.von,
                        norm_bis: n.bis,
                        text_von,
                        text_bis: text_von.map(|v| v + b.textstelle.len()),
                    })
                }
                None => fehler.push(format!(
                    "{} {} ({}): Textstelle nicht gefunden: {}",
                    b.gesetz, b.einheit, b.parameter, b.textstelle
                )),
            }
        }
        dateien.push(datei);
    }
    if fehler.is_empty() {
        Ok((dateien, fund))
    } else {
        Err(fehler.join("\n"))
    }
}

/// Formelbilder: Datei muss neben der XML liegen und in der zitierten Einheit referenziert sein.
pub fn bilder_pruefen(data_dir: &Path) -> Result<Vec<Bildbeleg>, String> {
    let mut out = Vec::new();
    for b in FORMELBILDER {
        let (_, xml) = gesetz_datei(data_dir, b.gesetz)?;
        let verweis = format!("SRC=\"{}\"", b.datei);
        let normen = normen(&xml);
        if !normen
            .iter()
            .any(|n| n.enbez == b.einheit && xml[n.von..n.bis].contains(&verweis))
        {
            return Err(format!(
                "{} {}: Formelbild {} nicht referenziert",
                b.gesetz, b.einheit, b.datei
            ));
        }
        let pfad = data_dir.join("xml").join(b.gesetz).join(b.datei);
        let daten = fs::read(&pfad).map_err(|e| format!("{}: {e}", pfad.display()))?;
        out.push(Bildbeleg {
            bild: b,
            sha256: sha256_hex(&daten),
            bytes: daten.len(),
        });
    }
    Ok(out)
}
