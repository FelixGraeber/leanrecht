//! Live-Abgleich mit dem Münchner Stadtrat (OParl 1.0, muenchen-transparent.de).
//!
//! Gemessenes Verhalten des Endpunkts (Dezember 2026):
//! * `GET /oparl/v1.0` liefert das System, `…/list/body` die Körperschaften; der Body verweist
//!   für Drucksachen auf `…/oparl/v1.0/list/paper` — **diese URL antwortet mit 404 (HTML)**.
//! * Funktionsfähig ist `…/oparl/v1.0/body/0/list/paper`: 100 Papiere je Seite, Cursor-Paginierung
//!   über `links.next` (`?id=<letzte id>`), aufsteigend nach interner ID, nicht nach Datum.
//! * `created_since=<ISO-8601>` filtert serverseitig und bleibt in `links.next` erhalten;
//!   `?page=1` wird ignoriert bzw. liefert keine neueren Papiere.
//!
//! Der Abgleich ordnet Papiere, deren Titel „Satzung“, „Verordnung“ oder „Stadtrecht“ enthält,
//! den 348 Vorschriften des Münchner Stadtrechts zu (Langname, Kurztitel, Namensstamm).

use crate::stadtrecht::Satzung;
use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const BASIS: &str = "https://www.muenchen-transparent.de/oparl/v1.0";
const USER_AGENT: &str = "leanrecht-oparl/0.1 (+https://leanrecht.de)";

static RELEVANT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)satzung|verordnung|stadtrecht").unwrap());
static LANGNAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(([^()]{6,120}?)\s+[-–]\s+[^()]{2,30}\)\s*$").unwrap());
static STAMM_ENDE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:satzung|verordnung|ordnung)$").unwrap());

#[derive(Debug, Clone, Serialize)]
pub struct Papier {
    pub id: String,
    pub name: String,
    pub reference: Option<String>,
    pub paper_type: Option<String>,
    pub date: Option<String>,
    pub created: Option<String>,
    pub modified: Option<String>,
    pub web: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Zuordnung {
    pub stadtrecht_nr: String,
    pub kurztitel: String,
    pub titel: String,
    pub quelle_url: String,
    pub gueltig_ab: String,
    pub grund: String,
    pub staerke: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Treffer {
    pub papier: Papier,
    pub zuordnungen: Vec<Zuordnung>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Endpunkt {
    pub system: String,
    pub body: Option<String>,
    pub paper_laut_body: Option<String>,
    pub paper_laut_body_status: Option<u16>,
    pub paper_liste: String,
    pub hinweis: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct OparlBericht {
    pub abgerufen_am: String,
    pub live: bool,
    pub endpunkt: Endpunkt,
    pub created_since: String,
    pub max_seiten: usize,
    pub seiten_geladen: usize,
    pub gesamtseiten_laut_server: Option<u64>,
    pub papiere_geladen: usize,
    pub papiere_relevant: usize,
    pub papiere_zugeordnet: usize,
    pub satzungen_im_register: usize,
    pub zuordnungen_je_satzung: BTreeMap<String, usize>,
    pub treffer: Vec<Treffer>,
    pub relevant_ohne_zuordnung: Vec<Papier>,
    pub fehler: Vec<String>,
}

/// Heutiges Datum (UTC) als `JJJJ-MM-TT`, ohne externe Zeitbibliothek.
pub fn datum_heute_minus(tage: i64) -> String {
    let sek = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (j, m, t) = zivil_aus_tagen(sek.div_euclid(86_400) - tage);
    format!("{j:04}-{m:02}-{t:02}")
}

/// Tage seit 1970-01-01 → (Jahr, Monat, Tag) nach H. Hinnant.
pub fn zivil_aus_tagen(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn client() -> Result<reqwest::blocking::Client> {
    Ok(reqwest::blocking::Client::builder()
        .http1_only()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(90))
        .connect_timeout(Duration::from_secs(20))
        .build()?)
}

fn get_json(c: &reqwest::blocking::Client, url: &str) -> Result<(u16, Option<Value>)> {
    let mut letzte = None;
    for versuch in 0..3 {
        match c.get(url).send() {
            Ok(r) => {
                let status = r.status().as_u16();
                let ist_json = r
                    .headers()
                    .get(reqwest::header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .is_some_and(|v| v.contains("json"));
                if status >= 500 || status == 429 {
                    letzte = Some(anyhow::anyhow!("HTTP {status} für {url}"));
                } else {
                    let text = r.text()?;
                    return Ok((
                        status,
                        if ist_json {
                            serde_json::from_str(&text).ok()
                        } else {
                            None
                        },
                    ));
                }
            }
            Err(e) => letzte = Some(e.into()),
        }
        std::thread::sleep(Duration::from_millis(800 * (versuch + 1)));
    }
    Err(letzte.unwrap_or_else(|| anyhow::anyhow!("GET {url} fehlgeschlagen")))
}

fn s(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(|x| x.as_str()).map(str::to_string)
}

pub fn papier_aus(v: &Value) -> Option<Papier> {
    Some(Papier {
        id: s(v, "id")?,
        name: s(v, "name").unwrap_or_default(),
        reference: s(v, "reference"),
        paper_type: s(v, "paperType"),
        date: s(v, "date"),
        created: s(v, "created"),
        modified: s(v, "modified"),
        web: s(v, "web"),
    })
}

/// Schlüssel einer Satzung für den Titelabgleich.
#[derive(Debug, Clone)]
pub struct Schluessel {
    pub index: usize,
    pub langname: Option<String>,
    pub kurztitel: Option<String>,
    pub stamm: Option<String>,
}

pub fn schluessel(satzungen: &[Satzung]) -> Vec<Schluessel> {
    satzungen
        .iter()
        .enumerate()
        .map(|(i, st)| {
            let langname = LANGNAME
                .captures(&st.titel)
                .map(|c| c[1].trim().to_string())
                .filter(|l| l.chars().count() >= 12 && !l.contains(' '));
            let kurztitel = Some(st.kurztitel.clone()).filter(|k| {
                k.chars().count() >= 4
                    && !k.contains(' ')
                    && k.chars().skip(1).any(|c| c.is_uppercase())
            });
            let stamm = langname
                .as_deref()
                .map(|l| {
                    STAMM_ENDE
                        .replace(l, "")
                        .trim_end_matches(['-', 's'])
                        .to_string()
                })
                .filter(|s| s.chars().count() >= 10);
            Schluessel {
                index: i,
                langname,
                kurztitel,
                stamm,
            }
        })
        .collect()
}

fn wort(text: &str, w: &str) -> bool {
    text.match_indices(w).any(|(i, _)| {
        let vor = text[..i].chars().next_back();
        let nach = text[i + w.len()..].chars().next();
        vor.is_none_or(|c| !c.is_alphanumeric()) && nach.is_none_or(|c| !c.is_alphanumeric())
    })
}

/// Ordnet ein Papier den Satzungen zu (leer, wenn nichts passt).
pub fn zuordnen(p: &Papier, satzungen: &[Satzung], keys: &[Schluessel]) -> Vec<Zuordnung> {
    let name = p.name.replace('\n', " ");
    let klein = name.to_lowercase();
    let mut out = Vec::new();
    for k in keys {
        let st = &satzungen[k.index];
        let (grund, staerke) = if let Some(l) = &k.langname
            && klein.contains(&l.to_lowercase())
        {
            (format!("Langname „{l}“ im Titel"), "hoch")
        } else if let Some(kt) = &k.kurztitel
            && wort(&name, kt)
        {
            (format!("Kurztitel „{kt}“ im Titel"), "mittel")
        } else if let Some(sm) = &k.stamm
            && klein.contains(&sm.to_lowercase())
        {
            (format!("Namensstamm „{sm}“ im Titel"), "mittel")
        } else {
            continue;
        };
        out.push(Zuordnung {
            stadtrecht_nr: st.nr.clone(),
            kurztitel: st.kurztitel.clone(),
            titel: st.titel.clone(),
            quelle_url: st.quelle_url.clone(),
            gueltig_ab: st.gueltig_ab.clone(),
            grund,
            staerke: staerke.into(),
        });
    }
    // Starke Zuordnungen verdrängen schwache.
    if out.iter().any(|z| z.staerke == "hoch") {
        out.retain(|z| z.staerke == "hoch");
    }
    out
}

pub struct OparlOptionen {
    pub basis: String,
    pub created_since: String,
    pub max_seiten: usize,
    pub pause: Duration,
}

/// Lädt Papiere seit `created_since` und gleicht sie mit dem Register ab.
pub fn abgleich(opt: &OparlOptionen, satzungen: &[Satzung]) -> Result<OparlBericht> {
    let c = client()?;
    let mut fehler = Vec::new();
    let (st, system) = get_json(&c, &opt.basis)?;
    let Some(system) = system else {
        bail!(
            "OParl-System {} antwortet nicht mit JSON (HTTP {st})",
            opt.basis
        );
    };
    let body_liste = s(&system, "body");
    let mut body_id = None;
    let mut paper_laut_body = None;
    if let Some(bl) = &body_liste {
        match get_json(&c, bl) {
            Ok((_, Some(v))) => {
                let erster = v
                    .get("data")
                    .and_then(|d| d.as_array())
                    .and_then(|a| a.first())
                    .cloned();
                if let Some(b) = erster {
                    body_id = s(&b, "id");
                    paper_laut_body = s(&b, "paper");
                }
            }
            Ok((code, None)) => fehler.push(format!("Body-Liste {bl}: HTTP {code}, kein JSON")),
            Err(e) => fehler.push(format!("Body-Liste {bl}: {e:#}")),
        }
    }
    if body_id.is_none() {
        // Fallback: Body direkt.
        let b = format!("{}/body/0", opt.basis);
        if let Ok((_, Some(v))) = get_json(&c, &b) {
            body_id = s(&v, "id");
            paper_laut_body = s(&v, "paper");
        }
    }
    let mut paper_laut_body_status = None;
    let mut liste = None;
    if let Some(pl) = &paper_laut_body {
        match get_json(&c, pl) {
            Ok((code, v)) => {
                paper_laut_body_status = Some(code);
                if v.as_ref().is_some_and(|v| v.get("data").is_some()) {
                    liste = Some(pl.clone());
                }
            }
            Err(e) => fehler.push(format!("Papierliste laut Body {pl}: {e:#}")),
        }
    }
    let hinweis;
    let liste = match liste {
        Some(l) => {
            hinweis = "Papierliste laut Body funktioniert".to_string();
            l
        }
        None => {
            let b = body_id
                .clone()
                .unwrap_or_else(|| format!("{}/body/0", opt.basis));
            hinweis = format!(
                "Papierliste laut Body ({}) antwortet mit HTTP {} ohne JSON; verwendet wird {b}/list/paper",
                paper_laut_body.as_deref().unwrap_or("–"),
                paper_laut_body_status
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| "–".into())
            );
            format!("{b}/list/paper")
        }
    };
    let erste = format!(
        "{liste}?created_since={}T00:00:00%2B01:00",
        opt.created_since
    );
    let mut url = Some(erste);
    let mut seiten = 0;
    let mut papiere: Vec<Papier> = Vec::new();
    let mut gesamtseiten = None;
    while let Some(u) = url.take() {
        if seiten >= opt.max_seiten {
            break;
        }
        let (code, v) = get_json(&c, &u).with_context(|| format!("Seite {u}"))?;
        let Some(v) = v else {
            fehler.push(format!("{u}: HTTP {code}, kein JSON"));
            break;
        };
        seiten += 1;
        if gesamtseiten.is_none() {
            gesamtseiten = v
                .get("pagination")
                .and_then(|p| p.get("totalPages"))
                .and_then(|x| x.as_u64());
        }
        if let Some(d) = v.get("data").and_then(|d| d.as_array()) {
            papiere.extend(d.iter().filter_map(papier_aus));
        }
        url = v
            .get("links")
            .and_then(|l| l.get("next"))
            .and_then(|n| n.as_str())
            .map(str::to_string);
        std::thread::sleep(opt.pause);
    }
    let keys = schluessel(satzungen);
    let mut treffer = Vec::new();
    let mut ohne = Vec::new();
    let mut relevant = 0;
    let mut je: BTreeMap<String, usize> = BTreeMap::new();
    for p in &papiere {
        if !RELEVANT.is_match(&p.name) {
            continue;
        }
        relevant += 1;
        let z = zuordnen(p, satzungen, &keys);
        if z.is_empty() {
            ohne.push(p.clone());
        } else {
            for x in &z {
                *je.entry(format!("{} ({})", x.stadtrecht_nr, x.kurztitel))
                    .or_default() += 1;
            }
            treffer.push(Treffer {
                papier: p.clone(),
                zuordnungen: z,
            });
        }
    }
    Ok(OparlBericht {
        abgerufen_am: datum_heute_minus(0),
        live: !papiere.is_empty(),
        endpunkt: Endpunkt {
            system: opt.basis.clone(),
            body: body_id,
            paper_laut_body,
            paper_laut_body_status,
            paper_liste: liste,
            hinweis,
        },
        created_since: opt.created_since.clone(),
        max_seiten: opt.max_seiten,
        seiten_geladen: seiten,
        gesamtseiten_laut_server: gesamtseiten,
        papiere_geladen: papiere.len(),
        papiere_relevant: relevant,
        papiere_zugeordnet: treffer.len(),
        satzungen_im_register: satzungen.len(),
        zuordnungen_je_satzung: je,
        treffer,
        relevant_ohne_zuordnung: ohne,
        fehler,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stadtrecht::parse_satzung;

    #[test]
    fn datum_rechnung() {
        assert_eq!(zivil_aus_tagen(0), (1970, 1, 1));
        assert_eq!(zivil_aus_tagen(20_801), (2026, 12, 14));
        assert_eq!(zivil_aus_tagen(19_782), (2024, 2, 29));
    }

    #[test]
    fn titelabgleich() {
        let roh = "# ZweitwohnungsteuerS\n\n- Stadtrecht Nr.: 997\n- Fassung gültig ab: 2022-01-01\n- Quelle: https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/997.html (x)\n\n---\n\nSatzung über die Erhebung einer Zweitwohnungsteuer in der Landeshauptstadt München (Zweitwohnungsteuersatzung - ZwStS)\n\n§ 1 Steuergegenstand\n\nText.\n";
        let s = parse_satzung(roh, "0997", "x.md").unwrap();
        let st = std::slice::from_ref(&s);
        let keys = schluessel(st);
        assert_eq!(
            keys[0].langname.as_deref(),
            Some("Zweitwohnungsteuersatzung")
        );
        assert_eq!(keys[0].stamm.as_deref(), Some("Zweitwohnungsteuer"));
        let p = |n: &str| Papier {
            id: "x".into(),
            name: n.into(),
            reference: None,
            paper_type: None,
            date: None,
            created: None,
            modified: None,
            web: None,
        };
        let z = zuordnen(&p("Änderung der Zweitwohnungsteuersatzung"), st, &keys);
        assert_eq!(z.len(), 1);
        assert_eq!(z[0].staerke, "hoch");
        let z = zuordnen(&p("Neufassung ZwStS 2027"), st, &keys);
        assert_eq!(z[0].staerke, "mittel");
        assert!(zuordnen(&p("Hundesteuersatzung"), st, &keys).is_empty());
        assert!(!wort("ZwStSx", "ZwStS"));
    }
}
