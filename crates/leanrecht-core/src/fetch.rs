//! Polite HTTP/1.1 fetcher for gesetze-im-internet.de with retry/backoff and a SHA-256 manifest.
//!
//! Layout under `data_dir`: `gii-toc.xml`, `zips/<slug>.zip`, `xml/<slug>/*.xml`,
//! `manifest.jsonl` (one line per download) and `manifest.json` (current state per slug).
//! Every file is written to a temporary name first and renamed into place.

use crate::gii::sha256_hex;
use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const TOC_URL: &str = "https://www.gesetze-im-internet.de/gii-toc.xml";
const USER_AGENT: &str = concat!(
    "leanrecht/",
    env!("CARGO_PKG_VERSION"),
    " (+https://leanrecht.de)"
);

#[derive(Debug, Clone)]
pub struct FetchOptionen {
    pub data_dir: PathBuf,
    pub toc_url: String,
    pub only: Vec<String>,
    pub limit: Option<usize>,
    pub concurrency: usize,
    pub delay: Duration,
    pub retries: u32,
    pub force: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TocEintrag {
    pub slug: String,
    pub titel: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XmlDatei {
    pub name: String,
    pub sha256: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestEintrag {
    pub slug: String,
    pub url: String,
    pub zip_sha256: String,
    pub zip_bytes: u64,
    pub xml: Vec<XmlDatei>,
    pub abgerufen_unix: u64,
    pub versuche: u32,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct FetchBericht {
    pub toc_eintraege: usize,
    pub ausgewaehlt: usize,
    pub geladen: usize,
    pub uebersprungen: usize,
    pub fehler: Vec<(String, String)>,
    pub bytes: u64,
    pub dauer_ms: u128,
}

static ITEM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<item>\s*<title>(.*?)</title>\s*<link>\s*(\S+?/([^/\s]+)/xml\.zip)\s*</link>")
        .unwrap()
});

fn xml_unescape(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

pub fn parse_toc(xml: &str) -> Vec<TocEintrag> {
    ITEM.captures_iter(xml)
        .map(|c| TocEintrag {
            titel: xml_unescape(c[1].trim()),
            url: c[2].replacen("http://", "https://", 1),
            slug: c[3].to_string(),
        })
        .collect()
}

fn jetzt() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Writes `bytes` to `ziel` via a sibling temp file and an atomic rename.
pub fn atomar_schreiben(ziel: &Path, bytes: &[u8]) -> Result<()> {
    let dir = ziel.parent().context("Zielpfad ohne Verzeichnis")?;
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(
        ".{}.tmp-{}",
        ziel.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
        std::process::id()
    ));
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, ziel).with_context(|| format!("{} → {}", tmp.display(), ziel.display()))
}

pub fn client() -> Result<reqwest::blocking::Client> {
    Ok(reqwest::blocking::Client::builder()
        .http1_only()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(120))
        .connect_timeout(Duration::from_secs(20))
        .build()?)
}

fn fehler_kette(e: &(dyn std::error::Error + 'static)) -> String {
    let mut teile = vec![e.to_string()];
    let mut cur = e.source();
    while let Some(s) = cur {
        teile.push(s.to_string());
        cur = s.source();
    }
    teile.join(": ")
}

/// GET with exponential backoff on transport errors, 429 and 5xx.
pub fn get_mit_retry(
    c: &reqwest::blocking::Client,
    url: &str,
    retries: u32,
) -> Result<(Vec<u8>, u32)> {
    let mut warte = Duration::from_millis(500);
    let mut letzter = String::new();
    for versuch in 0..=retries {
        if versuch > 0 {
            std::thread::sleep(warte);
            warte = (warte * 2).min(Duration::from_secs(30));
        }
        match c.get(url).send() {
            Ok(r) if r.status().is_success() => {
                let mut buf = Vec::new();
                match r.take(512 * 1024 * 1024).read_to_end(&mut buf) {
                    Ok(_) => return Ok((buf, versuch + 1)),
                    Err(e) => letzter = format!("Body: {e}"),
                }
            }
            Ok(r) => {
                let s = r.status();
                letzter = format!("HTTP {s}");
                if !(s.as_u16() == 429 || s.is_server_error()) {
                    break;
                }
            }
            Err(e) => letzter = fehler_kette(&e),
        }
    }
    bail!("{url}: {letzter}")
}

/// Extracts the XML members of a GII zip (paths sanitised with `enclosed_name`).
pub fn entpacken(zip_bytes: &[u8], ziel_dir: &Path) -> Result<Vec<XmlDatei>> {
    let mut archiv = zip::ZipArchive::new(std::io::Cursor::new(zip_bytes)).context("ZIP lesen")?;
    let parent = ziel_dir
        .parent()
        .context("Zielverzeichnis ohne Elternverzeichnis")?;
    std::fs::create_dir_all(parent)?;
    let tmp = parent.join(format!(
        ".{}.tmp-{}",
        ziel_dir
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
        std::process::id()
    ));
    if tmp.exists() {
        std::fs::remove_dir_all(&tmp)?;
    }
    std::fs::create_dir_all(&tmp)?;
    let mut out = Vec::new();
    for i in 0..archiv.len() {
        let mut f = archiv.by_index(i)?;
        if f.is_dir() {
            continue;
        }
        let Some(rel) = f.enclosed_name() else {
            continue;
        };
        let Some(name) = rel.file_name().map(|n| n.to_string_lossy().to_string()) else {
            continue;
        };
        if !name.to_ascii_lowercase().ends_with(".xml") {
            continue;
        }
        let mut buf = Vec::with_capacity(f.size() as usize);
        f.read_to_end(&mut buf)?;
        std::fs::write(tmp.join(&name), &buf)?;
        out.push(XmlDatei {
            sha256: sha256_hex(&buf),
            bytes: buf.len() as u64,
            name,
        });
    }
    if out.is_empty() {
        std::fs::remove_dir_all(&tmp)?;
        bail!("ZIP enthält keine XML-Datei");
    }
    if ziel_dir.exists() {
        std::fs::remove_dir_all(ziel_dir)?;
    }
    std::fs::rename(&tmp, ziel_dir)?;
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

fn lade_slug(
    c: &reqwest::blocking::Client,
    o: &FetchOptionen,
    e: &TocEintrag,
) -> Result<ManifestEintrag> {
    let (bytes, versuche) = get_mit_retry(c, &e.url, o.retries)?;
    let xml = entpacken(&bytes, &o.data_dir.join("xml").join(&e.slug))?;
    atomar_schreiben(
        &o.data_dir.join("zips").join(format!("{}.zip", e.slug)),
        &bytes,
    )?;
    Ok(ManifestEintrag {
        slug: e.slug.clone(),
        url: e.url.clone(),
        zip_sha256: sha256_hex(&bytes),
        zip_bytes: bytes.len() as u64,
        xml,
        abgerufen_unix: jetzt(),
        versuche,
    })
}

pub fn manifest_laden(data_dir: &Path) -> BTreeMap<String, ManifestEintrag> {
    let mut m = BTreeMap::new();
    if let Ok(s) = std::fs::read_to_string(data_dir.join("manifest.jsonl")) {
        for l in s.lines() {
            if let Ok(e) = serde_json::from_str::<ManifestEintrag>(l) {
                m.insert(e.slug.clone(), e);
            }
        }
    }
    m
}

pub fn fetch(o: &FetchOptionen) -> Result<FetchBericht> {
    let t0 = Instant::now();
    let c = client()?;
    let (toc_bytes, _) = get_mit_retry(&c, &o.toc_url, o.retries)?;
    atomar_schreiben(&o.data_dir.join("gii-toc.xml"), &toc_bytes)?;
    let toc = parse_toc(&String::from_utf8_lossy(&toc_bytes));
    let mut bericht = FetchBericht {
        toc_eintraege: toc.len(),
        ..Default::default()
    };
    let mut auswahl: Vec<TocEintrag> = toc
        .into_iter()
        .filter(|e| o.only.is_empty() || o.only.iter().any(|s| s == &e.slug))
        .collect();
    if let Some(l) = o.limit {
        auswahl.truncate(l);
    }
    bericht.ausgewaehlt = auswahl.len();
    let queue: Mutex<VecDeque<TocEintrag>> = Mutex::new(
        auswahl
            .into_iter()
            .filter(|e| {
                o.force
                    || !(o
                        .data_dir
                        .join("zips")
                        .join(format!("{}.zip", e.slug))
                        .exists()
                        && o.data_dir.join("xml").join(&e.slug).is_dir())
            })
            .collect(),
    );
    bericht.uebersprungen = bericht.ausgewaehlt - queue.lock().unwrap().len();
    let manifest_jsonl = Mutex::new(
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(o.data_dir.join("manifest.jsonl"))?,
    );
    let ergebnis = Mutex::new(bericht);
    std::thread::scope(|s| {
        for _ in 0..o.concurrency.max(1) {
            s.spawn(|| {
                loop {
                    let Some(e) = queue.lock().unwrap().pop_front() else {
                        break;
                    };
                    match lade_slug(&c, o, &e) {
                        Ok(m) => {
                            if let Ok(line) = serde_json::to_string(&m) {
                                let mut f = manifest_jsonl.lock().unwrap();
                                let _ = writeln!(f, "{line}");
                            }
                            let mut b = ergebnis.lock().unwrap();
                            b.geladen += 1;
                            b.bytes += m.zip_bytes;
                        }
                        Err(err) => ergebnis
                            .lock()
                            .unwrap()
                            .fehler
                            .push((e.slug.clone(), format!("{err:#}"))),
                    }
                    std::thread::sleep(o.delay);
                }
            });
        }
    });
    let manifest = manifest_laden(&o.data_dir);
    atomar_schreiben(
        &o.data_dir.join("manifest.json"),
        serde_json::to_string_pretty(&manifest)?.as_bytes(),
    )?;
    let mut b = ergebnis.into_inner().unwrap();
    b.dauer_ms = t0.elapsed().as_millis();
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toc_and_zip_roundtrip() {
        let toc = r#"<items><item>
<title>Gesetz &quot;A&quot; &amp; B</title>
<link>http://www.gesetze-im-internet.de/a_b_2000/xml.zip</link>
</item></items>"#;
        let t = parse_toc(toc);
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].slug, "a_b_2000");
        assert_eq!(t[0].titel, "Gesetz \"A\" & B");
        assert!(t[0].url.starts_with("https://"));

        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut w = zip::ZipWriter::new(&mut buf);
            let opt = zip::write::SimpleFileOptions::default();
            w.start_file("BJNR1.xml", opt).unwrap();
            w.write_all(b"<dokumente/>").unwrap();
            w.start_file("../evil.xml", opt).unwrap();
            w.write_all(b"x").unwrap();
            w.start_file("bild.jpg", opt).unwrap();
            w.write_all(b"x").unwrap();
            w.finish().unwrap();
        }
        let dir = std::env::temp_dir().join(format!("leanrecht-fetch-test-{}", std::process::id()));
        let ziel = dir.join("xml").join("a_b_2000");
        let files = entpacken(buf.get_ref(), &ziel).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].name, "BJNR1.xml");
        assert_eq!(files[0].sha256, sha256_hex(b"<dokumente/>"));
        assert!(!dir.join("xml").join("evil.xml").exists());
        atomar_schreiben(&dir.join("m.json"), b"{}").unwrap();
        assert_eq!(std::fs::read(dir.join("m.json")).unwrap(), b"{}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
