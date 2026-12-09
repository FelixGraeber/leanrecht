//! Blast-radius graph over the whole corpus: every resolved citation between units (within and
//! across laws) plus every link from a German law to an EU act, either from the GII note
//! "Amtlicher Hinweis des Normgebers auf EG-Recht … (CELEX Nr: …)" or from an inline citation
//! such as "Verordnung (EU) 2016/679". Entsprechungsklauseln of repealing EU acts ("references to
//! the repealed directive shall be construed as references to this regulation") carry links over
//! to the successor act.
//!
//! The export is one compact JSON document; [`Graph::laden`] reads it back for instant queries
//! (`leanrecht impact`, the MCP server) without re-reading the corpus.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::LazyLock;
use std::time::Instant;

use anyhow::{Context, Result};
use rayon::prelude::*;
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::cilint::verweise_aus;
use crate::gii::{clean_ws, kanonisch_enbez};
use crate::model::{EinheitStatus, NormIndex, VerweisFunktion};
use crate::sanctions::Korpus;

pub const SCHEMA: &str = "leanrecht.blast_graph/1";
pub const SCHEMA_ZUSAMMENFASSUNG: &str = "leanrecht.blast_graph_summary/1";

// ---------------------------------------------------------------------------------------------
// EU acts
// ---------------------------------------------------------------------------------------------

/// Normalises a CELEX number as GII prints it: "32015L1535", the short "398L0034" (two-digit
/// year), "393R216" (unpadded number), "2002L0057" (sector digit missing) and the GII type code
/// "32014EURL0021". Returns `None` when the year cannot be read unambiguously ("3209L1161").
pub fn celex_normalisieren(roh: &str) -> Option<String> {
    static R: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(3?)(\d{2}|\d{4})(EURL|EGRL|EWGRL|EARL|EUV|EGV|EWGV|[A-Z])(\d{1,4})$")
            .unwrap()
    });
    // Sector 2: international agreements (A) and acts of bodies set up by them (D).
    static R2: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^2(\d{4})([AD])(\d{4})$").unwrap());
    let s = roh.trim().to_ascii_uppercase();
    if let Some(m) = R2.captures(&s) {
        jahr4(&m[1])?;
        return Some(s);
    }
    let m = R.captures(&s)?;
    let jahr = jahr4(&m[2])?;
    if m[1].is_empty() && m[2].len() == 2 {
        return None;
    }
    let typ = match &m[3] {
        "EURL" | "EGRL" | "EWGRL" | "EARL" => 'L',
        "EUV" | "EGV" | "EWGV" => 'R',
        t => t.chars().next()?,
    };
    if !matches!(typ, 'L' | 'R' | 'D' | 'F' | 'H' | 'O' | 'Q') {
        return None;
    }
    let nr: u32 = m[4].parse().ok()?;
    Some(format!("3{jahr}{typ}{nr:04}"))
}

fn jahr4(s: &str) -> Option<u32> {
    let n: u32 = s.parse().ok()?;
    let j = match s.len() {
        2 if n >= 50 => 1900 + n,
        2 => 2000 + n,
        4 => n,
        _ => return None,
    };
    (1950..=2035).contains(&j).then_some(j)
}

/// Act type of a CELEX number in German.
pub fn eu_typ(celex: &str) -> &'static str {
    if celex.starts_with('2') {
        return "Übereinkommen";
    }
    match celex.as_bytes().get(5) {
        Some(b'R') => "Verordnung",
        Some(b'L') => "Richtlinie",
        Some(b'D') => "Beschluss",
        Some(b'F') => "Rahmenbeschluss",
        _ => "Rechtsakt",
    }
}

/// Citation form derived from the CELEX number ("Verordnung (EU) 2016/679", "Richtlinie
/// 95/46/EG"). The EWG/EG/EU suffix follows the year (EG from 1994, EU from 2010), which is
/// right for almost every act; the export prefers the form actually written in the corpus.
pub fn eu_bezeichnung(celex: &str) -> String {
    let (Some(jahr), Some(nr), true) = (
        celex.get(1..5).and_then(|j| j.parse::<u32>().ok()),
        celex.get(6..).and_then(|n| n.parse::<u32>().ok()),
        celex.starts_with('3'),
    ) else {
        return format!("CELEX {celex}");
    };
    let org = match jahr {
        ..=1993 => "EWG",
        1994..=2009 => "EG",
        _ => "EU",
    };
    let jj = if jahr < 1999 {
        format!("{:02}", jahr % 100)
    } else {
        jahr.to_string()
    };
    match celex.as_bytes()[5] {
        b'R' if jahr >= 2015 => format!("Verordnung (EU) {jahr}/{nr}"),
        b'R' => format!("Verordnung ({org}) Nr. {nr}/{jj}"),
        b'L' if jahr >= 2015 => format!("Richtlinie (EU) {jahr}/{nr}"),
        b'L' => format!("Richtlinie {jj}/{nr}/{org}"),
        b'D' if jahr >= 2015 => format!("Beschluss (EU) {jahr}/{nr}"),
        b'D' => format!("Beschluss {jj}/{nr}/{org}"),
        b'F' => format!("Rahmenbeschluss {jj}/{nr}/JI"),
        _ => celex.to_string(),
    }
}

pub fn eurlex_url(celex: &str) -> String {
    format!("https://eur-lex.europa.eu/legal-content/DE/TXT/?uri=CELEX:{celex}")
}

/// An EU act cited inline in German statutory text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EuZitat {
    pub celex: String,
    pub fundtext: String,
}

static EU_KOPF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?x)\b(?:Delegierte[nr]?\s+)?(?P<art>Durchführungsverordnung|Durchführungsrichtlinie|Durchführungsbeschluss|Rahmenbeschluss|Verordnung|Richtlinie|Beschluss|Entscheidung)(?:en|es|n)?\s*{NUMMER}"
    ))
    .unwrap()
});

/// A further act in an enumeration: "Richtlinien 2009/72/EG und 2009/73/EG".
static EU_WEITER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?x)^\s*(?:,|und|oder|sowie|bzw\.)\s*(?:der\s+)?{NUMMER}"
    ))
    .unwrap()
});

const NUMMER: &str = r"(?P<num>
    \((?P<org>EU|EG|EWG|EGKS|Euratom)(?:\s*,\s*Euratom)?\)\s*(?P<nrkz>Nr\.\s*)?(?P<a>\d{1,4})\s*/\s*(?P<b>\d{1,4})\b
  | (?P<y>\d{4}|\d{2})/(?P<n>\d{1,4})/(?P<suf>EWG|EG|EU|JI|GASP|EGKS|Euratom)\b
  | Nr\.\s*(?P<n2>\d{1,4})/(?P<y2>\d{4}|\d{2})/(?P<suf2>EWG|EG|EU)\b
)";

fn celex_aus_nummer(typ: char, m: &regex::Captures) -> Option<String> {
    let (jahr, nr) = if let (Some(a), Some(b)) = (m.name("a"), m.name("b")) {
        let neu = m.name("org").is_some_and(|o| o.as_str() == "EU")
            && m.name("nrkz").is_none()
            && a.as_str().len() == 4
            && a.as_str()
                .parse::<u32>()
                .is_ok_and(|j| (2015..=2035).contains(&j));
        if neu {
            (jahr4(a.as_str())?, b.as_str())
        } else {
            (jahr4(b.as_str())?, a.as_str())
        }
    } else if let (Some(y), Some(n)) = (m.name("y"), m.name("n")) {
        (jahr4(y.as_str())?, n.as_str())
    } else {
        (jahr4(m.name("y2")?.as_str())?, m.name("n2")?.as_str())
    };
    let nr: u32 = nr.parse().ok()?;
    Some(format!("3{jahr}{typ}{nr:04}"))
}

/// Inline citations of EU acts, with enumerations ("… und 2009/73/EG") resolved.
pub fn eu_zitate(text: &str) -> Vec<EuZitat> {
    let mut out = Vec::new();
    for m in EU_KOPF.captures_iter(text) {
        let typ = match &m["art"] {
            "Verordnung" | "Durchführungsverordnung" => 'R',
            "Richtlinie" | "Durchführungsrichtlinie" => 'L',
            "Rahmenbeschluss" => 'F',
            _ => 'D',
        };
        let art = &m["art"];
        let fund = |c: &regex::Captures| format!("{art} {}", clean_ws(&c["num"]));
        if let Some(c) = celex_aus_nummer(typ, &m) {
            out.push(EuZitat {
                celex: c,
                fundtext: fund(&m),
            });
        }
        let mut pos = m.get(0).unwrap().end();
        while let Some(w) = EU_WEITER.captures(&text[pos..]) {
            if let Some(c) = celex_aus_nummer(typ, &w) {
                out.push(EuZitat {
                    celex: c,
                    fundtext: fund(&w),
                });
            }
            pos += w.get(0).unwrap().end();
        }
    }
    out
}

/// CELEX numbers in a GII note block with the relation the note states (Umsetzung,
/// Durchführung, Beachtung, Notifizierung; "Hinweis" when none). The second list holds raw
/// values that could not be normalised.
pub fn fussnoten_celex(text: &str) -> (Vec<(String, &'static str)>, Vec<String>) {
    static R: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?P<kw>Umsetzung|Durchführung|Beachtung|Notifizierung)|\(\+\+\+|CELEX(?:[- ]?(?:Nr|NR)\.?)?\s*:?\s*(?P<c>[0-9]{1,5}[A-Z]{1,5}[0-9]{1,4})",
        )
        .unwrap()
    });
    let mut out = Vec::new();
    let mut unklar = Vec::new();
    let mut beziehung = "Hinweis";
    for m in R.captures_iter(text) {
        if let Some(k) = m.name("kw") {
            beziehung = match k.as_str() {
                "Umsetzung" => "Umsetzung",
                "Durchführung" => "Durchführung",
                "Beachtung" => "Beachtung",
                _ => "Notifizierung",
            };
        } else if let Some(c) = m.name("c") {
            match celex_normalisieren(c.as_str()) {
                Some(n) => out.push((n, beziehung)),
                None => unklar.push(c.as_str().to_string()),
            }
        } else {
            beziehung = "Hinweis";
        }
    }
    (out, unklar)
}

/// "References to the repealed act shall be construed as references to this act."
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entsprechung {
    pub alt: String,
    pub neu: String,
    pub grundlage: String,
}

/// Entsprechungsklauseln of frequently cited successor acts.
pub const ENTSPRECHUNGEN: &[(&str, &str, &str)] = &[
    (
        "31995L0046",
        "32016R0679",
        "Art. 94 Abs. 2 Verordnung (EU) 2016/679 (DSGVO)",
    ),
    (
        "32008F0977",
        "32016L0680",
        "Art. 59 Abs. 2 Richtlinie (EU) 2016/680",
    ),
    (
        "32001R0045",
        "32018R1725",
        "Art. 99 Verordnung (EU) 2018/1725",
    ),
    ("32004L0039", "32014L0065", "Art. 94 Richtlinie 2014/65/EU"),
    (
        "32005L0060",
        "32015L0849",
        "Art. 66 Richtlinie (EU) 2015/849",
    ),
    (
        "31990L0385",
        "32017R0745",
        "Art. 122 Verordnung (EU) 2017/745",
    ),
    (
        "31993L0042",
        "32017R0745",
        "Art. 122 Verordnung (EU) 2017/745",
    ),
    (
        "32009L0028",
        "32018L2001",
        "Art. 37 Richtlinie (EU) 2018/2001",
    ),
    ("32006L0048", "32013L0036", "Art. 163 Richtlinie 2013/36/EU"),
    (
        "32007L0064",
        "32015L2366",
        "Art. 114 Richtlinie (EU) 2015/2366",
    ),
    (
        "32002L0092",
        "32016L0097",
        "Art. 44 Richtlinie (EU) 2016/97",
    ),
    (
        "32003L0071",
        "32017R1129",
        "Art. 46 Abs. 2 Verordnung (EU) 2017/1129",
    ),
    ("32004L0018", "32014L0024", "Art. 91 Richtlinie 2014/24/EU"),
];

// ---------------------------------------------------------------------------------------------
// Graph
// ---------------------------------------------------------------------------------------------

/// One citing location in the reverse index: `[quelle, einheit, pfad, ziel_pfad, funktion]`
/// with `quelle` the position in [`Graph::gesetze`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Zitierung(pub u32, pub String, pub String, pub String, pub String);

/// One EU link: `[gesetz, einheit ("" = law level), beziehung]`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EuVerknuepfung(pub u32, pub String, pub String);

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GesetzKnoten {
    pub slug: String,
    pub jurabk: String,
    pub titel: String,
    /// Outgoing citations into other laws / incoming citations from other laws.
    pub aus: usize,
    pub ein: usize,
    pub aus_gesetze: usize,
    pub ein_gesetze: usize,
    pub intern: usize,
    pub eu_akte: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormRang {
    pub slug: String,
    pub jurabk: String,
    pub einheit: String,
    /// Distinct citing units, citing laws (other than the cited one) and citation edges.
    pub normen: usize,
    pub gesetze: usize,
    pub fundstellen: usize,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GesetzAnzahl {
    pub slug: String,
    pub jurabk: String,
    pub anzahl: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UmsetzungsGesetz {
    pub slug: String,
    pub jurabk: String,
    pub beziehung: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EuRang {
    pub celex: String,
    pub typ: String,
    pub bezeichnung: String,
    pub url: String,
    pub gesetze: usize,
    pub fundstellen: usize,
    /// Laws whose GII note names this act as implemented or executed.
    pub umsetzungsgesetze: Vec<UmsetzungsGesetz>,
    pub zitierende_gesetze: Vec<GesetzAnzahl>,
    pub ersetzt_durch: Option<Entsprechung>,
    /// Laws that still cite a repealed predecessor (read as citing this act).
    pub ueber_entsprechung: Vec<GesetzAnzahl>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GraphStatistik {
    pub dokumente: usize,
    pub einheiten_aktiv: usize,
    pub verweise: usize,
    pub verweise_intern: usize,
    pub verweise_gesetzesuebergreifend: usize,
    pub zitierte_normen: usize,
    pub zitierende_normen: usize,
    pub gesetzespaare: usize,
    pub eu_akte: usize,
    pub eu_verknuepfungen: usize,
    pub eu_aus_fussnoten: usize,
    pub eu_aus_zitaten: usize,
    pub eu_gesetze: usize,
    pub eu_nach_beziehung: BTreeMap<String, usize>,
    pub eu_nach_typ: BTreeMap<String, usize>,
    pub eu_umsetzungsgesetze: usize,
    pub celex_unklar: Vec<String>,
    pub entsprechungen_angewandt: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Graph {
    pub schema: String,
    pub werkzeug: String,
    pub hinweis: String,
    /// Codes in the fifth field of a [`Zitierung`].
    pub legende_funktion: BTreeMap<String, String>,
    pub statistik: GraphStatistik,
    pub meistzitiert: Vec<NormRang>,
    pub eu_meistzitiert: Vec<EuRang>,
    pub entsprechungen: Vec<Entsprechung>,
    pub gesetze: Vec<GesetzKnoten>,
    /// Reverse index: cited law → cited unit → citing locations.
    pub index: BTreeMap<String, BTreeMap<String, Vec<Zitierung>>>,
    /// CELEX → linked laws and units.
    pub eu_index: BTreeMap<String, Vec<EuVerknuepfung>>,
    /// Most frequent inline spelling per CELEX number.
    pub eu_bezeichnungen: BTreeMap<String, String>,
    pub dauer_ms: BTreeMap<String, u128>,
    #[serde(skip)]
    pos: HashMap<String, u32>,
}

fn funktion_code(f: VerweisFunktion) -> &'static str {
    match f {
        VerweisFunktion::BlankettBussgeld => "B",
        VerweisFunktion::BlankettStraf => "S",
        VerweisFunktion::Rueckverweisung => "R",
        VerweisFunktion::Rechtsgrund => "G",
        VerweisFunktion::Rechtsfolge => "F",
        VerweisFunktion::EntsprechendeAnwendung => "E",
        VerweisFunktion::Sonstig => "-",
    }
}

pub fn funktion_name(code: &str) -> &'static str {
    match code {
        "B" => "Bußgeldblankett",
        "S" => "Strafblankett",
        "R" => "Rückverweisung",
        "G" => "Rechtsgrund",
        "F" => "Rechtsfolge",
        "E" => "entsprechende Anwendung",
        _ => "sonstiger Verweis",
    }
}

/// GII page of a unit.
pub fn gii_url(slug: &str, einheit: &str) -> String {
    let (praefix, rest) = if let Some(r) = einheit.strip_prefix("§ ") {
        ("__", r)
    } else if let Some(r) = einheit.strip_prefix("Art. ") {
        ("art_", r)
    } else if let Some(r) = einheit.strip_prefix("Anlage ") {
        ("anlage_", r)
    } else {
        return format!("https://www.gesetze-im-internet.de/{slug}/");
    };
    let rest: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect();
    format!("https://www.gesetze-im-internet.de/{slug}/{praefix}{rest}.html")
}

fn titel_von(d: &NormIndex) -> String {
    d.langue
        .clone()
        .or_else(|| d.kurzue.clone())
        .unwrap_or_default()
}

/// Sort key that orders "§ 9" before "§ 10" and "§ 10" before "§ 10a".
fn natuerlich(s: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    let mut text = String::new();
    let mut zahl = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() {
            zahl.push(c);
        } else {
            if !zahl.is_empty() {
                out.push((std::mem::take(&mut text), zahl.parse().unwrap_or(u32::MAX)));
                zahl.clear();
            }
            text.push(c);
        }
    }
    out.push((text, zahl.parse().unwrap_or(0)));
    out
}

/// Strips XML tags and decodes the five predefined entities.
fn ohne_tags(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len());
    let mut tag = false;
    for c in xml.chars() {
        match c {
            '<' => tag = true,
            '>' if tag => {
                tag = false;
                out.push(' ');
            }
            _ if !tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

struct EuFund {
    einheit: String,
    celex: String,
    beziehung: &'static str,
    fundtext: Option<String>,
}

/// EU links of one law: GII notes per `<norm>` (raw XML, so the law-level header norm counts)
/// and inline citations in the text of active units.
fn eu_des_gesetzes(d: &NormIndex) -> (Vec<EuFund>, Vec<String>) {
    let mut out = Vec::new();
    let mut unklar = Vec::new();
    let start: HashMap<usize, &crate::model::NormEinheit> =
        d.einheiten.iter().map(|e| (e.byte_span.0, e)).collect();
    if let Ok(xml) = std::fs::read_to_string(&d.source_path)
        && xml.contains("CELEX")
    {
        let starts: Vec<usize> = xml.match_indices("<norm ").map(|(i, _)| i).collect();
        for (i, &s) in starts.iter().enumerate() {
            let ende = starts.get(i + 1).copied().unwrap_or(xml.len());
            let seg = &xml[s..ende];
            if !seg.contains("CELEX") {
                continue;
            }
            let einheit = match start.get(&s) {
                Some(e) if e.status == EinheitStatus::Weggefallen => continue,
                Some(e) => e.enbez.clone(),
                None => String::new(),
            };
            let (fs, u) = fussnoten_celex(&ohne_tags(seg));
            unklar.extend(u);
            for (celex, beziehung) in fs {
                out.push(EuFund {
                    einheit: einheit.clone(),
                    celex,
                    beziehung,
                    fundtext: None,
                });
            }
        }
    }
    for e in d
        .einheiten
        .iter()
        .filter(|e| e.status == EinheitStatus::Aktiv)
    {
        for z in eu_zitate(&e.text) {
            out.push(EuFund {
                einheit: e.enbez.clone(),
                celex: z.celex,
                beziehung: "Zitat",
                fundtext: Some(z.fundtext),
            });
        }
    }
    (out, unklar)
}

type Kante = (u32, String, String, u32, String, String, &'static str);

impl Graph {
    /// Builds the graph from a loaded corpus.
    pub fn bauen(k: &Korpus) -> Graph {
        let t0 = Instant::now();
        let pos: HashMap<String, u32> = k
            .dokumente
            .iter()
            .enumerate()
            .map(|(i, d)| (d.gii_slug.clone(), i as u32))
            .collect();
        let teile: Vec<(usize, Vec<Kante>)> = k
            .dokumente
            .par_iter()
            .enumerate()
            .map(|(qi, d)| {
                let mut n = 0;
                let mut out = BTreeSet::new();
                for e in d
                    .einheiten
                    .iter()
                    .filter(|e| e.status == EinheitStatus::Aktiv)
                {
                    n += 1;
                    for v in verweise_aus(d, e, &k.registry, |_| true, true) {
                        let Some(zi) = v.ziel_slug.as_deref().and_then(|z| pos.get(z)) else {
                            continue;
                        };
                        if v.ziel_einheit.is_empty() {
                            continue;
                        }
                        out.insert((
                            qi as u32,
                            e.enbez.clone(),
                            v.quelle.pfad.anzeige().trim().to_string(),
                            *zi,
                            v.ziel_einheit.clone(),
                            v.ziel_pfad.anzeige().trim().to_string(),
                            funktion_code(v.funktion),
                        ));
                    }
                }
                (n, out.into_iter().collect())
            })
            .collect();
        let t_verweise = t0.elapsed().as_millis();

        let t1 = Instant::now();
        let eu_teile: Vec<(Vec<EuFund>, Vec<String>)> =
            k.dokumente.par_iter().map(eu_des_gesetzes).collect();
        let t_eu = t1.elapsed().as_millis();

        let t2 = Instant::now();
        let mut g = Graph {
            schema: SCHEMA.into(),
            werkzeug: format!("leanrecht {}", env!("CARGO_PKG_VERSION")),
            hinweis: "Aufgelöste Verweise zwischen aktiven Einheiten (gesetzesintern und \
                      gesetzesübergreifend) aus der leanrecht-Verweiserkennung sowie EU-Bezüge \
                      aus GII-Hinweisen (CELEX) und Inline-Zitaten. Nicht aufgelöste \
                      Bezeichnungen (Landesrecht, unbekannte Kurztitel) fehlen."
                .into(),
            legende_funktion: ["B", "S", "R", "G", "F", "E", "-"]
                .iter()
                .map(|c| (c.to_string(), funktion_name(c).to_string()))
                .collect(),
            entsprechungen: ENTSPRECHUNGEN
                .iter()
                .map(|(a, n, gr)| Entsprechung {
                    alt: a.to_string(),
                    neu: n.to_string(),
                    grundlage: gr.to_string(),
                })
                .collect(),
            ..Graph::default()
        };
        g.gesetze = k
            .dokumente
            .iter()
            .map(|d| GesetzKnoten {
                slug: d.gii_slug.clone(),
                jurabk: d.jurabk.clone(),
                titel: titel_von(d),
                ..GesetzKnoten::default()
            })
            .collect();

        let mut st = GraphStatistik {
            dokumente: k.dokumente.len(),
            ..GraphStatistik::default()
        };
        let mut paare: BTreeSet<(u32, u32)> = BTreeSet::new();
        let mut zitierende: BTreeSet<(u32, &str)> = BTreeSet::new();
        let mut aus_g: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); g.gesetze.len()];
        let mut ein_g: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); g.gesetze.len()];
        let kanten: Vec<Kante> = teile
            .into_iter()
            .flat_map(|(n, ks)| {
                st.einheiten_aktiv += n;
                ks
            })
            .collect();
        for (q, qe, qp, z, ze, zp, f) in &kanten {
            st.verweise += 1;
            zitierende.insert((*q, qe.as_str()));
            if q == z {
                st.verweise_intern += 1;
                g.gesetze[*q as usize].intern += 1;
            } else {
                st.verweise_gesetzesuebergreifend += 1;
                paare.insert((*q, *z));
                g.gesetze[*q as usize].aus += 1;
                g.gesetze[*z as usize].ein += 1;
                aus_g[*q as usize].insert(*z);
                ein_g[*z as usize].insert(*q);
            }
            g.index
                .entry(g.gesetze[*z as usize].slug.clone())
                .or_default()
                .entry(ze.clone())
                .or_default()
                .push(Zitierung(
                    *q,
                    qe.clone(),
                    qp.clone(),
                    zp.clone(),
                    f.to_string(),
                ));
        }
        st.zitierende_normen = zitierende.len();
        st.gesetzespaare = paare.len();
        for (i, gk) in g.gesetze.iter_mut().enumerate() {
            gk.aus_gesetze = aus_g[i].len();
            gk.ein_gesetze = ein_g[i].len();
        }

        // Most-cited units.
        let mut raenge: Vec<NormRang> = Vec::new();
        for (slug, einheiten) in &g.index {
            let zi = pos[slug];
            for (einheit, zs) in einheiten {
                st.zitierte_normen += 1;
                let normen: BTreeSet<(u32, &str)> =
                    zs.iter().map(|z| (z.0, z.1.as_str())).collect();
                let gesetze: BTreeSet<u32> = zs.iter().map(|z| z.0).filter(|q| *q != zi).collect();
                raenge.push(NormRang {
                    slug: slug.clone(),
                    jurabk: g.gesetze[zi as usize].jurabk.clone(),
                    einheit: einheit.clone(),
                    normen: normen.len(),
                    gesetze: gesetze.len(),
                    fundstellen: zs.len(),
                    url: gii_url(slug, einheit),
                });
            }
        }
        raenge.sort_by(|a, b| {
            (b.normen, b.gesetze, b.fundstellen)
                .cmp(&(a.normen, a.gesetze, a.fundstellen))
                .then_with(|| (&a.slug, &a.einheit).cmp(&(&b.slug, &b.einheit)))
        });
        raenge.truncate(200);
        g.meistzitiert = raenge;

        // EU links.
        let mut schreibweisen: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
        let mut eu: BTreeMap<String, BTreeSet<EuVerknuepfung>> = BTreeMap::new();
        for (qi, (funde, unklar)) in eu_teile.into_iter().enumerate() {
            st.celex_unklar.extend(
                unklar
                    .into_iter()
                    .map(|u| format!("{}: {u}", g.gesetze[qi].slug)),
            );
            for f in funde {
                if let Some(t) = f.fundtext {
                    *schreibweisen
                        .entry(f.celex.clone())
                        .or_default()
                        .entry(t)
                        .or_default() += 1;
                }
                eu.entry(f.celex).or_default().insert(EuVerknuepfung(
                    qi as u32,
                    f.einheit,
                    f.beziehung.to_string(),
                ));
            }
        }
        for (celex, vs) in eu {
            st.eu_akte += 1;
            *st.eu_nach_typ.entry(eu_typ(&celex).into()).or_default() += 1;
            for v in &vs {
                st.eu_verknuepfungen += 1;
                if v.2 == "Zitat" {
                    st.eu_aus_zitaten += 1;
                } else {
                    st.eu_aus_fussnoten += 1;
                }
                *st.eu_nach_beziehung.entry(v.2.clone()).or_default() += 1;
            }
            g.eu_index.insert(celex, vs.into_iter().collect());
        }
        let mut eu_gesetze: BTreeSet<u32> = BTreeSet::new();
        let mut umsetzer: BTreeSet<u32> = BTreeSet::new();
        for (celex, vs) in &g.eu_index {
            let akte: BTreeSet<u32> = vs.iter().map(|v| v.0).collect();
            for q in &akte {
                g.gesetze[*q as usize].eu_akte += 1;
            }
            eu_gesetze.extend(akte);
            umsetzer.extend(
                vs.iter()
                    .filter(|v| v.2 == "Umsetzung" || v.2 == "Durchführung")
                    .map(|v| v.0),
            );
            if ENTSPRECHUNGEN.iter().any(|(alt, _, _)| alt == celex) {
                st.entsprechungen_angewandt +=
                    vs.iter().map(|v| v.0).collect::<BTreeSet<_>>().len();
            }
        }
        st.eu_gesetze = eu_gesetze.len();
        st.eu_umsetzungsgesetze = umsetzer.len();
        g.eu_bezeichnungen = schreibweisen
            .into_iter()
            .filter_map(|(c, m)| {
                m.into_iter()
                    .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
                    .map(|(t, _)| (c, t))
            })
            .collect();
        g.statistik = st;
        g.pos = pos;

        let mut eu_raenge: Vec<EuRang> = g.eu_index.keys().map(|c| g.eu_rang(c)).collect();
        eu_raenge.sort_by(|a, b| {
            (b.gesetze, b.fundstellen)
                .cmp(&(a.gesetze, a.fundstellen))
                .then_with(|| a.celex.cmp(&b.celex))
        });
        eu_raenge.truncate(100);
        g.eu_meistzitiert = eu_raenge;
        g.dauer_ms.insert("verweise".into(), t_verweise);
        g.dauer_ms.insert("eu".into(), t_eu);
        g.dauer_ms
            .insert("aggregation".into(), t2.elapsed().as_millis());
        g
    }

    pub fn laden(pfad: &Path) -> Result<Graph> {
        let bytes = std::fs::read(pfad).with_context(|| format!("{}", pfad.display()))?;
        let mut g: Graph =
            serde_json::from_slice(&bytes).with_context(|| format!("{}", pfad.display()))?;
        anyhow::ensure!(
            g.schema == SCHEMA,
            "{}: Schema {} statt {SCHEMA}",
            pfad.display(),
            g.schema
        );
        g.pos = g
            .gesetze
            .iter()
            .enumerate()
            .map(|(i, k)| (k.slug.clone(), i as u32))
            .collect();
        Ok(g)
    }

    pub fn schreiben(&self, pfad: &Path) -> Result<usize> {
        if let Some(p) = pfad.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(p)?;
        }
        let s = serde_json::to_string(self)?;
        std::fs::write(pfad, &s).with_context(|| format!("{}", pfad.display()))?;
        Ok(s.len())
    }

    pub fn gesetz(&self, slug: &str) -> Option<&GesetzKnoten> {
        self.pos.get(slug).map(|&i| &self.gesetze[i as usize])
    }

    pub fn knoten(&self, i: u32) -> &GesetzKnoten {
        &self.gesetze[i as usize]
    }

    /// Citing locations of a unit (any sub-path).
    pub fn zitierungen(&self, slug: &str, einheit: &str) -> &[Zitierung] {
        self.index
            .get(slug)
            .and_then(|m| m.get(einheit))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn bezeichnung(&self, celex: &str) -> String {
        self.eu_bezeichnungen
            .get(celex)
            .cloned()
            .unwrap_or_else(|| eu_bezeichnung(celex))
    }

    pub fn entsprechung_neu(celex: &str) -> Option<Entsprechung> {
        ENTSPRECHUNGEN
            .iter()
            .find(|(alt, _, _)| *alt == celex)
            .map(|(a, n, g)| Entsprechung {
                alt: a.to_string(),
                neu: n.to_string(),
                grundlage: g.to_string(),
            })
    }

    fn zaehlen(&self, vs: &[EuVerknuepfung]) -> Vec<GesetzAnzahl> {
        let mut m: BTreeMap<u32, usize> = BTreeMap::new();
        for v in vs {
            *m.entry(v.0).or_default() += 1;
        }
        let mut out: Vec<GesetzAnzahl> = m
            .into_iter()
            .map(|(q, n)| GesetzAnzahl {
                slug: self.knoten(q).slug.clone(),
                jurabk: self.knoten(q).jurabk.clone(),
                anzahl: n,
            })
            .collect();
        out.sort_by(|a, b| b.anzahl.cmp(&a.anzahl).then_with(|| a.slug.cmp(&b.slug)));
        out
    }

    /// Transposition view of one EU act, including laws reached via an Entsprechungsklausel.
    pub fn eu_rang(&self, celex: &str) -> EuRang {
        let vs = self.eu_index.get(celex).map(Vec::as_slice).unwrap_or(&[]);
        let mut umsetzung: BTreeMap<u32, BTreeSet<&str>> = BTreeMap::new();
        for v in vs
            .iter()
            .filter(|v| v.2 != "Zitat" && v.2 != "Hinweis" && v.2 != "Beachtung")
        {
            umsetzung.entry(v.0).or_default().insert(v.2.as_str());
        }
        let ueber: Vec<EuVerknuepfung> = ENTSPRECHUNGEN
            .iter()
            .filter(|(_, neu, _)| *neu == celex)
            .flat_map(|(alt, _, _)| self.eu_index.get(*alt).into_iter().flatten().cloned())
            .collect();
        let mut zitierende = self.zaehlen(vs);
        let gesetze = zitierende.len();
        zitierende.truncate(25);
        EuRang {
            celex: celex.to_string(),
            typ: eu_typ(celex).into(),
            bezeichnung: self.bezeichnung(celex),
            url: eurlex_url(celex),
            gesetze,
            fundstellen: vs.len(),
            umsetzungsgesetze: umsetzung
                .into_iter()
                .map(|(q, b)| UmsetzungsGesetz {
                    slug: self.knoten(q).slug.clone(),
                    jurabk: self.knoten(q).jurabk.clone(),
                    beziehung: b.into_iter().collect::<Vec<_>>().join("/"),
                })
                .collect(),
            zitierende_gesetze: zitierende,
            ersetzt_durch: Self::entsprechung_neu(celex),
            ueber_entsprechung: self.zaehlen(&ueber),
        }
    }

    /// EU links of one law, optionally restricted to a unit (law-level links always count).
    pub fn eu_des_gesetzes(&self, slug: &str, einheit: Option<&str>) -> Vec<EuBezug> {
        let Some(&q) = self.pos.get(slug) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (celex, vs) in &self.eu_index {
            for v in vs.iter().filter(|v| v.0 == q) {
                if einheit.is_some_and(|e| !v.1.is_empty() && v.1 != e) {
                    continue;
                }
                out.push(EuBezug {
                    celex: celex.clone(),
                    bezeichnung: self.bezeichnung(celex),
                    einheit: v.1.clone(),
                    beziehung: v.2.clone(),
                    url: eurlex_url(celex),
                    ersetzt_durch: Self::entsprechung_neu(celex),
                });
            }
        }
        out
    }

    /// Blast radius of one unit: who cites it (first degree), who cites those (second degree),
    /// and which EU acts it is tied to.
    pub fn impact(&self, slug: &str, einheit: &str) -> Impact {
        let einheit = kanonisch_enbez(einheit);
        let ziel_q = self.pos.get(slug).copied();
        let zs = self.zitierungen(slug, &einheit);
        let mut nach: BTreeMap<u32, Vec<&Zitierung>> = BTreeMap::new();
        let mut funktionen: BTreeMap<String, usize> = BTreeMap::new();
        for z in zs {
            nach.entry(z.0).or_default().push(z);
            *funktionen
                .entry(funktion_name(&z.4).to_string())
                .or_default() += 1;
        }
        let erste: BTreeSet<(u32, &str)> = zs.iter().map(|z| (z.0, z.1.as_str())).collect();
        let mut gruppen: Vec<ImpactGesetz> = nach
            .iter()
            .map(|(q, v)| {
                let k = self.knoten(*q);
                let mut v = v.clone();
                v.sort_by_key(|z| (natuerlich(&z.1), natuerlich(&z.2)));
                let mut stellen: Vec<String> = v
                    .iter()
                    .map(|z| {
                        let quelle = format!("{} {}", z.1, z.2);
                        let ziel = if z.3.is_empty() {
                            String::new()
                        } else {
                            format!(" → {}", z.3)
                        };
                        let f = if z.4 == "-" {
                            String::new()
                        } else {
                            format!(" [{}]", funktion_name(&z.4))
                        };
                        format!("{}{ziel}{f}", quelle.trim())
                    })
                    .collect();
                stellen.dedup();
                ImpactGesetz {
                    slug: k.slug.clone(),
                    jurabk: k.jurabk.clone(),
                    intern: Some(*q) == ziel_q,
                    normen: v
                        .iter()
                        .map(|z| z.1.as_str())
                        .collect::<BTreeSet<_>>()
                        .len(),
                    stellen,
                }
            })
            .collect();
        gruppen.sort_by(|a, b| {
            (a.intern, b.normen)
                .cmp(&(b.intern, a.normen))
                .then_with(|| a.slug.cmp(&b.slug))
        });

        let mut zweite: BTreeSet<(u32, &str)> = BTreeSet::new();
        for (q, e) in &erste {
            for z in self.zitierungen(&self.knoten(*q).slug, e) {
                let k = (z.0, z.1.as_str());
                if !erste.contains(&k) && !(Some(z.0) == ziel_q && z.1 == einheit) {
                    zweite.insert(k);
                }
            }
        }
        let mut zweite_g: BTreeMap<u32, usize> = BTreeMap::new();
        for (q, _) in &zweite {
            *zweite_g.entry(*q).or_default() += 1;
        }
        let mut top: Vec<GesetzAnzahl> = zweite_g
            .iter()
            .map(|(q, n)| GesetzAnzahl {
                slug: self.knoten(*q).slug.clone(),
                jurabk: self.knoten(*q).jurabk.clone(),
                anzahl: *n,
            })
            .collect();
        top.sort_by(|a, b| b.anzahl.cmp(&a.anzahl).then_with(|| a.slug.cmp(&b.slug)));
        top.truncate(15);

        Impact {
            slug: slug.to_string(),
            jurabk: self
                .gesetz(slug)
                .map(|k| k.jurabk.clone())
                .unwrap_or_default(),
            einheit: einheit.clone(),
            url: gii_url(slug, &einheit),
            gesetz_bekannt: ziel_q.is_some(),
            erster_grad: ImpactGrad {
                fundstellen: zs.len(),
                normen: erste.len(),
                gesetze: nach.len(),
                gesetze_extern: nach.keys().filter(|q| Some(**q) != ziel_q).count(),
            },
            nach_funktion: funktionen,
            zitierende: gruppen,
            zweiter_grad: ImpactGrad {
                fundstellen: 0,
                normen: zweite.len(),
                gesetze: zweite_g.len(),
                gesetze_extern: zweite_g.keys().filter(|q| Some(**q) != ziel_q).count(),
            },
            zweiter_grad_gesetze: top,
            eu: self.eu_des_gesetzes(slug, Some(&einheit)),
            dauer_ms: BTreeMap::new(),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Summary
// ---------------------------------------------------------------------------------------------

/// Number of entries the summary keeps per list.
const ZF_NORMEN: usize = 100;
const ZF_GESETZE: usize = 50;
const ZF_EU: usize = 60;
const ZF_LISTE: usize = 8;

/// One of the most-cited norms with its first-degree breakdown.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormKurz {
    #[serde(flatten)]
    pub rang: NormRang,
    pub nach_funktion: BTreeMap<String, usize>,
    /// Citing laws with the most citing norms.
    pub zitierende: Vec<GesetzAnzahl>,
    pub zweiter_grad_normen: usize,
    pub zweiter_grad_gesetze: usize,
}

/// One of the most-cited EU acts, lists cut to [`ZF_LISTE`] with their full lengths kept.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EuKurz {
    pub celex: String,
    pub typ: String,
    pub bezeichnung: String,
    pub url: String,
    pub gesetze: usize,
    pub fundstellen: usize,
    pub umsetzungsgesetze_anzahl: usize,
    pub umsetzungsgesetze: Vec<UmsetzungsGesetz>,
    pub zitierende_gesetze: Vec<GesetzAnzahl>,
    pub ersetzt_durch: Option<Entsprechung>,
    /// Laws that cite a repealed predecessor and reach this act through an Entsprechungsklausel.
    pub ueber_entsprechung_gesetze: usize,
    pub ueber_entsprechung: Vec<GesetzAnzahl>,
}

/// A CELEX number in a GII note whose year cannot be read unambiguously.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CelexUnklar {
    pub slug: String,
    pub jurabk: String,
    pub celex: String,
    pub url: String,
}

/// Compact digest of the graph (a few hundred KB) for the website and CI, which never need the
/// full export. Deterministic: no timings, so a rebuild over the same corpus is byte-identical.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Zusammenfassung {
    pub schema: String,
    pub werkzeug: String,
    pub hinweis: String,
    pub statistik: GraphStatistik,
    pub meistzitiert: Vec<NormKurz>,
    /// Laws cited by the most other laws.
    pub gesetze_meistzitiert: Vec<GesetzKnoten>,
    pub eu_meistzitiert: Vec<EuKurz>,
    pub entsprechungen: Vec<Entsprechung>,
    pub celex_unklar: Vec<CelexUnklar>,
    /// Worked example: who hangs on OWiG § 36 (first degree cut to 25 laws, 4 locations each).
    pub beispiel_owig_36: Impact,
}

/// Example unit of the summary.
pub const BEISPIEL_SLUG: &str = "owig_1968";
pub const BEISPIEL_EINHEIT: &str = "§ 36";

impl Graph {
    pub fn zusammenfassung(&self) -> Zusammenfassung {
        let kurz = |v: &[GesetzAnzahl]| v.iter().take(ZF_LISTE).cloned().collect::<Vec<_>>();
        let meistzitiert = self
            .meistzitiert
            .iter()
            .take(ZF_NORMEN)
            .map(|r| {
                let i = self.impact(&r.slug, &r.einheit);
                NormKurz {
                    rang: r.clone(),
                    nach_funktion: i.nach_funktion,
                    zitierende: i
                        .zitierende
                        .iter()
                        .filter(|g| !g.intern)
                        .take(ZF_LISTE)
                        .map(|g| GesetzAnzahl {
                            slug: g.slug.clone(),
                            jurabk: g.jurabk.clone(),
                            anzahl: g.normen,
                        })
                        .collect(),
                    zweiter_grad_normen: i.zweiter_grad.normen,
                    zweiter_grad_gesetze: i.zweiter_grad.gesetze,
                }
            })
            .collect();
        let mut gesetze_meistzitiert: Vec<GesetzKnoten> = self.gesetze.clone();
        gesetze_meistzitiert.sort_by(|a, b| {
            b.ein_gesetze
                .cmp(&a.ein_gesetze)
                .then_with(|| b.ein.cmp(&a.ein))
                .then_with(|| a.slug.cmp(&b.slug))
        });
        gesetze_meistzitiert.truncate(ZF_GESETZE);
        let eu_meistzitiert = self
            .eu_meistzitiert
            .iter()
            .take(ZF_EU)
            .map(|e| EuKurz {
                celex: e.celex.clone(),
                typ: e.typ.clone(),
                bezeichnung: e.bezeichnung.clone(),
                url: e.url.clone(),
                gesetze: e.gesetze,
                fundstellen: e.fundstellen,
                umsetzungsgesetze_anzahl: e.umsetzungsgesetze.len(),
                umsetzungsgesetze: e.umsetzungsgesetze.iter().take(ZF_LISTE).cloned().collect(),
                zitierende_gesetze: kurz(&e.zitierende_gesetze),
                ersetzt_durch: e.ersetzt_durch.clone(),
                ueber_entsprechung_gesetze: e.ueber_entsprechung.len(),
                ueber_entsprechung: kurz(&e.ueber_entsprechung),
            })
            .collect();
        let celex_unklar = self
            .statistik
            .celex_unklar
            .iter()
            .filter_map(|z| z.split_once(": "))
            .map(|(slug, celex)| CelexUnklar {
                slug: slug.to_string(),
                jurabk: self
                    .gesetz(slug)
                    .map(|k| k.jurabk.clone())
                    .unwrap_or_default(),
                celex: celex.to_string(),
                url: format!("https://www.gesetze-im-internet.de/{slug}/"),
            })
            .collect();
        let mut beispiel = self.impact(BEISPIEL_SLUG, BEISPIEL_EINHEIT);
        beispiel.zitierende.truncate(25);
        for g in &mut beispiel.zitierende {
            g.stellen.truncate(4);
        }
        Zusammenfassung {
            schema: SCHEMA_ZUSAMMENFASSUNG.into(),
            werkzeug: self.werkzeug.clone(),
            hinweis: format!(
                "Auszug aus results/blast_graph.json ({SCHEMA}): Statistik, {ZF_NORMEN} meistzitierte Normen, {ZF_GESETZE} meistzitierte Gesetze, {ZF_EU} meistzitierte EU-Akte, Entsprechungsklauseln, unklare CELEX-Nummern in GII-Hinweisen und das Beispiel OWiG § 36. Listen je Eintrag auf {ZF_LISTE} gekürzt; die Gesamtzahl steht daneben."
            ),
            statistik: self.statistik.clone(),
            meistzitiert,
            gesetze_meistzitiert,
            eu_meistzitiert,
            entsprechungen: self.entsprechungen.clone(),
            celex_unklar,
            beispiel_owig_36: beispiel,
        }
    }
}

impl Zusammenfassung {
    pub fn laden(pfad: &Path) -> Result<Zusammenfassung> {
        let bytes = std::fs::read(pfad).with_context(|| format!("{}", pfad.display()))?;
        let z: Zusammenfassung =
            serde_json::from_slice(&bytes).with_context(|| format!("{}", pfad.display()))?;
        anyhow::ensure!(
            z.schema == SCHEMA_ZUSAMMENFASSUNG,
            "{}: Schema {} statt {SCHEMA_ZUSAMMENFASSUNG}",
            pfad.display(),
            z.schema
        );
        Ok(z)
    }

    pub fn schreiben(&self, pfad: &Path) -> Result<usize> {
        if let Some(p) = pfad.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(p)?;
        }
        let mut s = serde_json::to_string_pretty(self)?;
        s.push('\n');
        std::fs::write(pfad, &s).with_context(|| format!("{}", pfad.display()))?;
        Ok(s.len())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EuBezug {
    pub celex: String,
    pub bezeichnung: String,
    /// "" = the link is on the law as a whole (GII header note).
    pub einheit: String,
    pub beziehung: String,
    pub url: String,
    pub ersetzt_durch: Option<Entsprechung>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ImpactGrad {
    pub fundstellen: usize,
    pub normen: usize,
    pub gesetze: usize,
    pub gesetze_extern: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpactGesetz {
    pub slug: String,
    pub jurabk: String,
    pub intern: bool,
    pub normen: usize,
    pub stellen: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Impact {
    pub slug: String,
    pub jurabk: String,
    pub einheit: String,
    pub url: String,
    pub gesetz_bekannt: bool,
    pub erster_grad: ImpactGrad,
    pub nach_funktion: BTreeMap<String, usize>,
    pub zitierende: Vec<ImpactGesetz>,
    pub zweiter_grad: ImpactGrad,
    pub zweiter_grad_gesetze: Vec<GesetzAnzahl>,
    pub eu: Vec<EuBezug>,
    pub dauer_ms: BTreeMap<String, u128>,
}

impl Impact {
    /// Plain-text report.
    pub fn text(&self, max_gesetze: usize) -> String {
        let mut s = String::new();
        let name = if self.jurabk.is_empty() {
            self.slug.clone()
        } else {
            self.jurabk.clone()
        };
        s.push_str(&format!(
            "Wirkungsbereich {name} {} ({})\n{}\n\n",
            self.einheit, self.slug, self.url
        ));
        if !self.gesetz_bekannt {
            s.push_str("Gesetz nicht im Graphen.\n");
            return s;
        }
        let e = &self.erster_grad;
        s.push_str(&format!(
            "1. Grad: {} Fundstellen in {} Normen aus {} Gesetzen ({} andere Gesetze)\n",
            e.fundstellen, e.normen, e.gesetze, e.gesetze_extern
        ));
        if !self.nach_funktion.is_empty() {
            let f: Vec<String> = self
                .nach_funktion
                .iter()
                .map(|(k, v)| format!("{k} {v}"))
                .collect();
            s.push_str(&format!("   Funktion: {}\n", f.join(", ")));
        }
        for g in self.zitierende.iter().take(max_gesetze) {
            let mut stellen = g.stellen.clone();
            let mehr = stellen.len().saturating_sub(8);
            stellen.truncate(8);
            s.push_str(&format!(
                "   {}{} ({}): {}{}\n",
                g.jurabk,
                if g.intern { " [intern]" } else { "" },
                g.slug,
                stellen.join("; "),
                if mehr > 0 {
                    format!("; … +{mehr}")
                } else {
                    String::new()
                }
            ));
        }
        if self.zitierende.len() > max_gesetze {
            s.push_str(&format!(
                "   … {} weitere Gesetze\n",
                self.zitierende.len() - max_gesetze
            ));
        }
        let z = &self.zweiter_grad;
        s.push_str(&format!(
            "\n2. Grad: {} weitere Normen aus {} Gesetzen ({} andere Gesetze)\n",
            z.normen, z.gesetze, z.gesetze_extern
        ));
        if !self.zweiter_grad_gesetze.is_empty() {
            let t: Vec<String> = self
                .zweiter_grad_gesetze
                .iter()
                .take(10)
                .map(|g| format!("{} {}", g.jurabk, g.anzahl))
                .collect();
            s.push_str(&format!("   meist betroffen: {}\n", t.join(", ")));
        }
        s.push_str(&format!("\nEU-Bezüge: {}\n", self.eu.len()));
        for b in &self.eu {
            let ebene = if b.einheit.is_empty() {
                "Gesetz".to_string()
            } else {
                b.einheit.clone()
            };
            s.push_str(&format!(
                "   {} {} ({}, {ebene}){}\n",
                b.celex,
                b.bezeichnung,
                b.beziehung,
                b.ersetzt_durch
                    .as_ref()
                    .map(|e| format!(" → gilt als Verweis auf {} ({})", e.neu, e.grundlage))
                    .unwrap_or_default()
            ));
        }
        if !self.dauer_ms.is_empty() {
            let d: Vec<String> = self
                .dauer_ms
                .iter()
                .map(|(k, v)| format!("{k} {v} ms"))
                .collect();
            s.push_str(&format!("\nZeit: {}\n", d.join(", ")));
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gii::parse_bytes;

    #[test]
    fn celex_spellings_in_gii_notes_are_normalised() {
        assert_eq!(
            celex_normalisieren("32015L1535").as_deref(),
            Some("32015L1535")
        );
        assert_eq!(
            celex_normalisieren("398L0034").as_deref(),
            Some("31998L0034")
        );
        assert_eq!(
            celex_normalisieren("393R216").as_deref(),
            Some("31993R0216")
        );
        assert_eq!(
            celex_normalisieren("2002L0057").as_deref(),
            Some("32002L0057")
        );
        assert_eq!(
            celex_normalisieren("32014EURL0021").as_deref(),
            Some("32014L0021")
        );
        assert_eq!(celex_normalisieren("3209L1161"), None);
        assert_eq!(celex_normalisieren("3014L0036"), None);
        assert_eq!(celex_normalisieren("98L0034"), None);
        assert_eq!(
            celex_normalisieren("22005A1116").as_deref(),
            Some("22005A1116")
        );
        assert_eq!(celex_normalisieren("22001R2157"), None);
    }

    #[test]
    fn inline_eu_citations_resolve_to_celex() {
        let z = |t: &str| -> Vec<String> { eu_zitate(t).into_iter().map(|z| z.celex).collect() };
        assert_eq!(
            z("nach Artikel 6 der Verordnung (EU) 2016/679 des Europäischen Parlaments"),
            ["32016R0679"]
        );
        assert_eq!(
            z("die Verordnung (EU) Nr. 575/2013 und die Verordnung (EG) Nr. 1907/2006"),
            ["32013R0575", "32006R1907"]
        );
        assert_eq!(z("Verordnung (EWG) Nr. 2913/92"), ["31992R2913"]);
        assert_eq!(z("der Richtlinie 95/46/EG"), ["31995L0046"]);
        assert_eq!(
            z("der Richtlinien 2009/72/EG und 2009/73/EG"),
            ["32009L0072", "32009L0073"]
        );
        assert_eq!(z("der Richtlinie (EU) 2015/849"), ["32015L0849"]);
        assert_eq!(
            z("der Delegierten Verordnung (EU) 2017/565 der Kommission"),
            ["32017R0565"]
        );
        assert_eq!(z("des Rahmenbeschlusses 2008/977/JI"), ["32008F0977"]);
        assert_eq!(z("des Beschlusses Nr. 1082/2013/EU"), ["32013D1082"]);
        assert_eq!(
            z("Durchführungsverordnung (EU) 2019/947 der Kommission"),
            ["32019R0947"]
        );
        assert_eq!(z("Verordnung (EU, Euratom) 2018/1046"), ["32018R1046"]);
        assert!(z("die Verordnung über Ordnungswidrigkeiten").is_empty());
        let f: Vec<String> = eu_zitate("der Richtlinien 2009/72/EG und 2009/73/EG")
            .into_iter()
            .map(|z| z.fundtext)
            .collect();
        assert_eq!(f, ["Richtlinie 2009/72/EG", "Richtlinie 2009/73/EG"]);
        assert!(z("Richtlinie 3/2019 der Länder").is_empty());
    }

    #[test]
    fn gii_note_relations_follow_the_keyword_before_each_celex() {
        let t = "(+++ Amtlicher Hinweis des Normgebers auf EG-Recht: Beachtung der EGRL 34/98 \
                 (CELEX Nr: 31998L0034) Durchführung der EGV 2037/2000 (CELEX Nr: 32000R2037) \
                 EGV 1005/2009 (CELEX-Nr.: 32009R1005) +++) (+++ Hinweis: (CELEX: 3209L1161) +++)";
        let (fs, unklar) = fussnoten_celex(t);
        assert_eq!(
            fs,
            [
                ("31998L0034".to_string(), "Beachtung"),
                ("32000R2037".to_string(), "Durchführung"),
                ("32009R1005".to_string(), "Durchführung"),
            ]
        );
        assert_eq!(unklar, ["3209L1161"]);
    }

    #[test]
    fn derived_designations_and_urls() {
        assert_eq!(eu_bezeichnung("32016R0679"), "Verordnung (EU) 2016/679");
        assert_eq!(
            eu_bezeichnung("32006R1907"),
            "Verordnung (EG) Nr. 1907/2006"
        );
        assert_eq!(eu_bezeichnung("31995L0046"), "Richtlinie 95/46/EG");
        assert_eq!(eu_bezeichnung("32014L0065"), "Richtlinie 2014/65/EU");
        let mut v = vec!["§ 10a", "§ 9", "§ 10", "Art. 2", "§ 10 Abs. 2"];
        v.sort_by_key(|s| natuerlich(s));
        assert_eq!(v, ["Art. 2", "§ 9", "§ 10", "§ 10 Abs. 2", "§ 10a"]);
        assert_eq!(
            gii_url("owig_1968", "§ 36"),
            "https://www.gesetze-im-internet.de/owig_1968/__36.html"
        );
        assert_eq!(
            gii_url("gg", "Art. 20a"),
            "https://www.gesetze-im-internet.de/gg/art_20a.html"
        );
    }

    const ZIEL: &str = r#"<?xml version="1.0" encoding="UTF-8"?><dokumente builddate="20260101" doknr="BJNR000010026"><norm builddate="20260101" doknr="BJNR000010026"><metadaten><jurabk>ZielG</jurabk><langue>Zielgesetz</langue><ausfertigung-datum>2026-01-01</ausfertigung-datum></metadaten><textdaten><fussnoten><Content><P>(+++ Amtlicher Hinweis des Normgebers auf EG-Recht: Umsetzung der EURL 2019/1158 (CELEX Nr: 32019L1158) +++)</P></Content></fussnoten></textdaten></norm><norm doknr="BJNR000010026BJNE000100000"><metadaten><jurabk>ZielG</jurabk><enbez>§ 1</enbez></metadaten><textdaten><text format="XML"><Content><P>(1) Personenbezogene Daten im Sinne der Verordnung (EU) 2016/679 und der Richtlinie 95/46/EG.</P><P>(2) Zweiter Absatz.</P></Content></text></textdaten></norm><norm doknr="BJNR000010026BJNE000200000"><metadaten><jurabk>ZielG</jurabk><enbez>§ 2</enbez></metadaten><textdaten><text format="XML"><Content><P>Die Behörde nach § 1 Absatz 2 entscheidet.</P></Content></text></textdaten></norm></dokumente>"#;

    const QUELLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?><dokumente builddate="20260101" doknr="BJNR000020026"><norm builddate="20260101" doknr="BJNR000020026"><metadaten><jurabk>QuelleV</jurabk><langue>Quellverordnung</langue><ausfertigung-datum>2026-01-01</ausfertigung-datum></metadaten></norm><norm doknr="BJNR000020026BJNE000100000"><metadaten><jurabk>QuelleV</jurabk><enbez>§ 1</enbez></metadaten><textdaten><text format="XML"><Content><P>Ordnungswidrig im Sinne des § 2 des Zielgesetzes handelt, wer entgegen § 1 Absatz 1 des Zielgesetzes Daten verarbeitet.</P></Content></text></textdaten></norm><norm doknr="BJNR000020026BJNE000200000"><metadaten><jurabk>QuelleV</jurabk><enbez>§ 2</enbez></metadaten><textdaten><text format="XML"><Content><P>§ 1 gilt entsprechend.</P></Content></text></textdaten></norm></dokumente>"#;

    fn korpus(dir: &Path) -> Korpus {
        let mut docs = Vec::new();
        for (slug, xml) in [("zielg", ZIEL), ("quellev", QUELLE)] {
            let p = dir.join(format!("{slug}.xml"));
            std::fs::write(&p, xml).unwrap();
            docs.push(parse_bytes(xml.as_bytes(), slug, &p.to_string_lossy()));
        }
        Korpus::neu(docs, None)
    }

    #[test]
    fn graph_indexes_citations_and_eu_links_and_round_trips() {
        let dir = std::env::temp_dir().join(format!("leanrecht-graph-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let k = korpus(&dir);
        let g = Graph::bauen(&k);

        let z1 = g.zitierungen("zielg", "§ 1");
        assert!(
            z1.iter()
                .any(|z| g.knoten(z.0).slug == "quellev" && z.1 == "§ 1" && z.3 == "Abs. 1"),
            "{z1:?}"
        );
        assert!(
            z1.iter()
                .any(|z| g.knoten(z.0).slug == "zielg" && z.1 == "§ 2" && z.3 == "Abs. 2"),
            "{z1:?}"
        );
        assert!(
            g.zitierungen("quellev", "§ 1")
                .iter()
                .any(|z| z.1 == "§ 2" && z.4 == "E"),
            "{:?}",
            g.index
        );
        assert!(g.statistik.verweise_gesetzesuebergreifend >= 2);
        assert!(g.statistik.verweise_intern >= 2);

        let eu = &g.eu_index;
        assert_eq!(
            eu["32019L1158"],
            [EuVerknuepfung(0, String::new(), "Umsetzung".into())]
        );
        assert_eq!(
            eu["32016R0679"],
            [EuVerknuepfung(0, "§ 1".into(), "Zitat".into())]
        );
        let dsgvo = g.eu_rang("32016R0679");
        assert_eq!(dsgvo.ueber_entsprechung.len(), 1, "{dsgvo:?}");
        assert_eq!(dsgvo.bezeichnung, "Verordnung (EU) 2016/679");
        let alt = g.eu_rang("31995L0046");
        assert_eq!(
            alt.ersetzt_durch.as_ref().map(|e| e.neu.as_str()),
            Some("32016R0679")
        );
        let rl = g.eu_rang("32019L1158");
        assert_eq!(rl.umsetzungsgesetze.len(), 1);

        let pfad = dir.join("graph.json");
        g.schreiben(&pfad).unwrap();
        let h = Graph::laden(&pfad).unwrap();
        let imp = h.impact("zielg", "§ 1");
        assert_eq!(imp.erster_grad.gesetze, 2, "{imp:?}");
        assert_eq!(imp.erster_grad.gesetze_extern, 1);
        // QuelleV § 2 cites QuelleV § 1, which cites ZielG § 1.
        assert!(imp.zweiter_grad.normen >= 1, "{imp:?}");
        assert!(
            imp.eu
                .iter()
                .any(|b| b.celex == "32019L1158" && b.einheit.is_empty())
        );
        assert!(
            imp.eu
                .iter()
                .any(|b| b.celex == "31995L0046" && b.ersetzt_durch.is_some())
        );
        assert!(imp.text(10).contains("1. Grad"));

        let z = h.zusammenfassung();
        assert_eq!(z.schema, SCHEMA_ZUSAMMENFASSUNG);
        assert_eq!(z.statistik.verweise, h.statistik.verweise);
        let top = z
            .meistzitiert
            .iter()
            .find(|n| n.rang.slug == "zielg" && n.rang.einheit == "§ 1")
            .expect("ZielG § 1 unter den meistzitierten");
        assert!(top.zitierende.iter().all(|g| g.slug != "zielg"), "{top:?}");
        let dsgvo = z
            .eu_meistzitiert
            .iter()
            .find(|e| e.celex == "32016R0679")
            .expect("DSGVO");
        assert_eq!(dsgvo.ueber_entsprechung_gesetze, 1);
        let zpfad = dir.join("zusammenfassung.json");
        z.schreiben(&zpfad).unwrap();
        let z2 = Zusammenfassung::laden(&zpfad).unwrap();
        assert_eq!(
            serde_json::to_string(&z2).unwrap(),
            serde_json::to_string(&z).unwrap()
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn committed_summary_matches_its_schema() {
        let pfad =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../results/blast_graph_summary.json");
        let z = Zusammenfassung::laden(&pfad).unwrap();
        assert_eq!(z.statistik.dokumente, 6153);
        assert_eq!(z.meistzitiert.len(), ZF_NORMEN);
        assert_eq!(z.eu_meistzitiert.len(), ZF_EU);
        assert_eq!(z.celex_unklar.len(), 8);
        let dsgvo = z
            .eu_meistzitiert
            .iter()
            .find(|e| e.celex == "32016R0679")
            .unwrap();
        assert_eq!(
            (dsgvo.gesetze, dsgvo.ueber_entsprechung_gesetze),
            (195, 161)
        );
        assert_eq!(z.beispiel_owig_36.einheit, BEISPIEL_EINHEIT);
        let bytes = std::fs::metadata(&pfad).unwrap().len();
        assert!((100_000..=250_000).contains(&bytes), "{bytes} Bytes");
    }
}
