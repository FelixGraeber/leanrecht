//! Gesetzesregister für Münchner Texte: Bundesrecht (GII-Korpus) plus bayerisches Landesrecht.
//!
//! Im Münchner Ortsrecht meint „GO“ die Bayerische Gemeindeordnung und „KG“ das Bayerische
//! Kostengesetz. Bayerische Bezeichnungen **überschreiben** daher gleichlautende Einträge des
//! Bundesregisters; ein Name, der danach mehrdeutig bleibt, löst wie im Kern nichts auf.

use crate::bayern::{Landesgesetz, by_slug};
use crate::stadtrecht::Satzung;
use leanrecht_core::citations::{GesetzRegistry, genitiv_varianten, norm_key};
use leanrecht_core::gii::clean_ws;
use regex::Regex;
use std::sync::LazyLock;

/// Gängige Kürzel und Namen bayerischer Gesetze, wie sie das Münchner Stadtrecht zitiert
/// (zusätzlich zu Titel, Kurzbezeichnung und Dokumentkennung aus den Dateien).
pub const BAYERN_ALIASE: &[(&str, &[&str], &[&str])] = &[
    (
        "baygo",
        &["GO", "BayGO"],
        &[
            "Gemeindeordnung für den Freistaat Bayern",
            "Gemeindeordnung",
            "Bayerische Gemeindeordnung",
            "Gemeindeordnung für Bayern",
        ],
    ),
    ("baybo", &["BayBO"], &["Bayerische Bauordnung"]),
    (
        "baykag",
        &["KAG", "BayKAG"],
        &["Kommunalabgabengesetz", "Bayerisches Kommunalabgabengesetz"],
    ),
    (
        "baylstvg",
        &["LStVG"],
        &[
            "Landesstraf- und Verordnungsgesetz",
            "Gesetz über das Landesstrafrecht und das Verordnungsrecht auf dem Gebiet der öffentlichen Sicherheit und Ordnung",
        ],
    ),
    (
        "baynatschg",
        &["BayNatSchG"],
        &[
            "Bayerisches Naturschutzgesetz",
            "Gesetz über den Schutz der Natur, die Pflege der Landschaft und die Erholung in der freien Natur",
        ],
    ),
    (
        "baykwbg",
        &["KWBG"],
        &["Gesetz über kommunale Wahlbeamte und Wahlbeamtinnen"],
    ),
    (
        "baystrwg",
        &["BayStrWG"],
        &["Bayerisches Straßen- und Wegegesetz"],
    ),
    (
        "bayvwvfg",
        &["BayVwVfG"],
        &["Bayerisches Verwaltungsverfahrensgesetz"],
    ),
    (
        "bayvwzvg",
        &["VwZVG", "BayVwZVG"],
        &["Bayerisches Verwaltungszustellungs- und Vollstreckungsgesetz"],
    ),
    (
        "baykg",
        &["KG", "BayKG"],
        &["Kostengesetz", "Bayerisches Kostengesetz"],
    ),
    (
        "baydschg",
        &["DSchG", "BayDSchG"],
        &[
            "Denkmalschutzgesetz",
            "Bayerisches Denkmalschutzgesetz",
            "Gesetz zum Schutz und zur Pflege der Denkmäler",
        ],
    ),
    ("baydsg", &["BayDSG"], &["Bayerisches Datenschutzgesetz"]),
    (
        "bayimschg",
        &["BayImSchG"],
        &["Bayerisches Immissionsschutzgesetz"],
    ),
    ("baywg", &["BayWG"], &["Bayerisches Wassergesetz"]),
    (
        "baywaldg",
        &["BayWaldG"],
        &["Bayerisches Waldgesetz", "Waldgesetz für Bayern"],
    ),
    (
        "bayftg",
        &["FTG", "FeiertagsG"],
        &[
            "Feiertagsgesetz",
            "Gesetz über den Schutz der Sonn- und Feiertage",
        ],
    ),
    ("bayfwg", &["BayFwG"], &["Bayerisches Feuerwehrgesetz"]),
    ("bayrdg", &["BayRDG"], &["Bayerisches Rettungsdienstgesetz"]),
    (
        "baypag",
        &["PAG"],
        &[
            "Polizeiaufgabengesetz",
            "Gesetz über die Aufgaben und Befugnisse der Bayerischen Polizei",
        ],
    ),
    ("baybestg", &["BestG"], &["Bestattungsgesetz"]),
    (
        "baykibig",
        &["BayKiBiG"],
        &["Bayerisches Kinderbildungs- und -betreuungsgesetz"],
    ),
    (
        "bayeug",
        &["BayEUG"],
        &["Bayerisches Gesetz über das Erziehungs- und Unterrichtswesen"],
    ),
    (
        "bayagbgb",
        &["AGBGB"],
        &["Gesetz zur Ausführung des Bürgerlichen Gesetzbuchs"],
    ),
    (
        "bayagvwgo",
        &["AGVwGO"],
        &["Gesetz zur Ausführung der Verwaltungsgerichtsordnung"],
    ),
    (
        "baybezo",
        &["BezO"],
        &["Bezirksordnung für den Freistaat Bayern", "Bezirksordnung"],
    ),
    ("baybg", &["BayBG"], &["Bayerisches Beamtengesetz"]),
    (
        "baybodschg",
        &["BayBodSchG"],
        &["Bayerisches Bodenschutzgesetz"],
    ),
    ("bayfischg", &["BayFiG"], &["Fischereigesetz für Bayern"]),
    ("baygastv", &["BayGastV"], &[]),
    (
        "bayzwewg2008",
        &["ZwEWG"],
        &["Gesetz über das Verbot der Zweckentfremdung von Wohnraum"],
    ),
    (
        "bayglkrwo",
        &["GLKrWO"],
        &["Gemeinde- und Landkreiswahlordnung"],
    ),
    (
        "bayglkrwg",
        &["GLKrWG"],
        &["Gemeinde- und Landkreiswahlgesetz"],
    ),
    ("baybfso2023", &["BFSO"], &["Berufsfachschulordnung"]),
    ("bayfso", &["FSO"], &["Fachschulordnung"]),
    ("baystatg", &["BayStatG"], &["Bayerisches Statistikgesetz"]),
    ("bayebv", &["EBV"], &["Eigenbetriebsverordnung"]),
    (
        "bayfoboso",
        &["FOBOSO"],
        &["Fachober- und Berufsoberschulordnung"],
    ),
    ("baybestv", &["BestV"], &["Bestattungsverordnung"]),
    (
        "bayladschlg",
        &["BayLadSchlG"],
        &["Bayerisches Ladenschlussgesetz"],
    ),
    (
        "baykommhvdoppik",
        &["KommHV-Doppik"],
        &["Kommunalhaushaltsverordnung-Doppik"],
    ),
    ("baykommhv", &["KommHV"], &["Kommunalhaushaltsverordnung"]),
    (
        "bayversg08",
        &["BayVersG"],
        &["Bayerisches Versammlungsgesetz"],
    ),
    (
        "bayagsg",
        &["AGSG"],
        &["Gesetz zur Ausführung der Sozialgesetze"],
    ),
    (
        "bayavkibig",
        &["AVBayKiBiG"],
        &["Ausführungsverordnung zum Bayerischen Kinderbildungs- und -betreuungsgesetz"],
    ),
    ("bayscho2016", &["BaySchO"], &["Bayerische Schulordnung"]),
    (
        "bayvstaettv",
        &["VStättV"],
        &["Versammlungsstättenverordnung"],
    ),
    ("baybso", &["BSO"], &["Berufsschulordnung"]),
    ("baygso", &["GSO"], &["Gymnasialschulordnung"]),
    ("bayrso", &["RSO"], &["Realschulordnung"]),
    ("baykag", &["KAG", "BayKAG"], &["Kommunales Abgabengesetz"]),
    (
        "bayeug",
        &["BayEUG"],
        &["Gesetz über das Erziehungs- und Unterrichtswesen"],
    ),
];

/// Zu allgemeine Gattungsbegriffe, die nie allein als Gesetzesname aufgelöst werden dürfen
/// (z. B. beginnt der Titel von BayFideiAufhV mit „# Verordnung,“).
const GENERISCHE_NAMEN: &[&str] = &[
    "verordnung",
    "gesetz",
    "gesetzes",
    "satzung",
    "anordnung",
    "bekanntmachung",
    "richtlinie",
    "richtlinien",
    "verwaltungsvorschrift",
];

fn ueberschreiben_name(reg: &mut GesetzRegistry, name: &str, slug: &str) {
    let name = clean_ws(name);
    for v in genitiv_varianten(&name) {
        let k = norm_key(&v);
        if k.len() < 5 || GENERISCHE_NAMEN.contains(&k.as_str()) {
            continue;
        }
        reg.namen.insert(k, vec![slug.to_string()]);
    }
}

fn ueberschreiben_kuerzel(reg: &mut GesetzRegistry, k: &str, slug: &str) {
    let k = clean_ws(k);
    if k.len() >= 2 {
        reg.kuerzel.insert(k, vec![slug.to_string()]);
    }
}

/// Bundesregister plus bayerische Gesetze (mit Vorrang der bayerischen Bezeichnungen).
pub fn muenchen_register(bund: &GesetzRegistry, bayern: &[Landesgesetz]) -> GesetzRegistry {
    let mut reg = bund.clone();
    for g in bayern {
        let slug = by_slug(&g.verzeichnis);
        let info = reg.slugs.entry(slug.clone()).or_default();
        info.bjnr_doknr = Some(g.index.bjnr_doknr.clone());
        info.jurabk = g.kuerzel.clone();
        info.titel = Some(g.titel.clone());
        ueberschreiben_name(&mut reg, &g.titel, &slug);
        if let Some(t) = &g.kurztitel {
            ueberschreiben_name(&mut reg, t, &slug);
        }
        if let Some(k) = &g.kuerzel {
            ueberschreiben_kuerzel(&mut reg, k, &slug);
        }
        if let Some(d) = &g.dokument_id {
            ueberschreiben_kuerzel(&mut reg, d, &slug);
        }
    }
    for (k, slug) in BUND_ALIASE {
        if reg.slugs.contains_key(*slug) {
            ueberschreiben_kuerzel(&mut reg, k, slug);
        }
    }
    for (verz, kuerzel, namen) in BAYERN_ALIASE {
        if !bayern.iter().any(|g| g.verzeichnis == *verz) {
            continue;
        }
        let slug = by_slug(verz);
        for k in *kuerzel {
            ueberschreiben_kuerzel(&mut reg, k, &slug);
        }
        for n in *namen {
            ueberschreiben_name(&mut reg, n, &slug);
        }
    }
    reg
}

/// Bundesrechtliche Kurzbezeichnungen, die der GII-Titel nicht trägt, die das Münchner
/// Stadtrecht aber verwendet (KJHG = Achtes Buch Sozialgesetzbuch).
pub const BUND_ALIASE: &[(&str, &str)] =
    &[("KJHG", "sgb_8"), ("EGBGB", "bgbeg"), ("Grundgesetz", "gg")];

/// Münchner interne Kurztitel, die häufig in Querverweisen zwischen Satzungen stehen.
pub const MUENCHEN_ALIASE: &[(&str, &[&str], &[&str])] = &[
    (
        "muc_A19",
        &["GeschO"],
        &[
            "Geschäftsordnung des Stadtrats",
            "Geschäftsordnung des Stadtrates",
        ],
    ),
    (
        "muc_0020",
        &["BA-Satzung"],
        &[
            "Bezirksausschuss-Satzung",
            "Satzung für die Bezirksausschüsse der Landeshauptstadt München",
        ],
    ),
    (
        "muc_A3",
        &["BA-GeschO"],
        &["Geschäftsordnung für die Bezirksausschüsse"],
    ),
    ("muc_0901", &["BaumschutzV"], &["Baumschutzverordnung"]),
    ("muc_0810", &["GrünanlagenS"], &["Grünanlagensatzung"]),
    ("muc_0997", &["ZwStS"], &["Zweitwohnungsteuersatzung"]),
    (
        "muc_0022",
        &[],
        &["Satzung über den Migrationsbeirat der Landeshauptstadt München"],
    ),
];

static LANGNAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(([^()]{6,140}?)(?:\s+[-–]\s+([^()]{2,30}))?\)\s*$").unwrap());

/// Zu allgemeine Namen, die nie als Bezeichnung einer bestimmten Satzung gelten.
const MUENCHEN_GENERISCH: &[&str] = &[
    "satzung",
    "gebührensatzung",
    "verordnung",
    "geschäftsordnung",
    "benutzungssatzung",
    "betriebssatzung",
    "richtlinien",
];

fn name_hinzufuegen(reg: &mut GesetzRegistry, name: &str, slug: &str) {
    let name = clean_ws(name);
    for v in genitiv_varianten(&name) {
        let k = norm_key(&v);
        if k.chars().count() < 10 || MUENCHEN_GENERISCH.contains(&k.as_str()) {
            continue;
        }
        match reg.namen.get_mut(&k) {
            // Bundes- oder Landesnamen behalten Vorrang.
            Some(e) if e.iter().any(|x| !ist_muenchen(x)) => {}
            Some(e) => {
                if !e.iter().any(|x| x == slug) {
                    e.push(slug.to_string());
                }
            }
            None => {
                reg.namen.insert(k, vec![slug.to_string()]);
            }
        }
    }
}

/// Fügt die Namen der Münchner Satzungen hinzu (Langname aus dem Titel, Kurztitel), damit
/// Querverweise zwischen Satzungen („§ 14 Friedhofssatzung“) aufgelöst werden. Mehrdeutige
/// Namen lösen nicht auf.
pub fn muenchen_namen(reg: &mut GesetzRegistry, satzungen: &[Satzung]) {
    for st in satzungen {
        let slug = st.gii_slug();
        let info = reg.slugs.entry(slug.clone()).or_default();
        info.jurabk = Some(st.kurztitel.clone());
        info.titel = Some(st.titel.clone());
        if let Some(c) = LANGNAME.captures(&st.titel) {
            name_hinzufuegen(reg, c[1].trim(), &slug);
            if let Some(k) = c.get(2) {
                let k = k.as_str().trim();
                if k.chars().count() >= 3 && !reg.kuerzel.contains_key(k) {
                    reg.kuerzel.insert(k.to_string(), vec![slug.clone()]);
                }
            }
        }
        name_hinzufuegen(reg, &st.kopf_titel, &slug);
    }
    for (slug, kuerzel, namen) in MUENCHEN_ALIASE {
        if !reg.slugs.contains_key(*slug) {
            continue;
        }
        for k in *kuerzel {
            if !reg.kuerzel.contains_key(*k) {
                reg.kuerzel
                    .insert((*k).to_string(), vec![(*slug).to_string()]);
            }
        }
        for n in *namen {
            name_hinzufuegen(reg, n, slug);
        }
    }
}

/// Ist der Slug bayerisches Landesrecht?
pub fn ist_bayern(slug: &str) -> bool {
    slug.starts_with("by_")
}

/// Ist der Slug Münchner Ortsrecht?
pub fn ist_muenchen(slug: &str) -> bool {
    slug.starts_with("muc_")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bayerische_bezeichnungen_ueberschreiben_den_bund() {
        let mut bund = GesetzRegistry::default();
        bund.kuerzel.insert("GO".into(), vec!["go_bund".into()]);
        let reg = {
            let mut r = bund.clone();
            ueberschreiben_kuerzel(&mut r, "GO", "by_baygo");
            ueberschreiben_name(&mut r, "Bayerisches Kommunalabgabengesetz", "by_baykag");
            r
        };
        assert_eq!(reg.resolve_kuerzel("GO").as_deref(), Some("by_baygo"));
        assert_eq!(
            reg.resolve_name_prefix("Bayerischen Kommunalabgabengesetzes in der Fassung", "x")
                .map(|(s, _)| s),
            Some("by_baykag".to_string())
        );
    }
}
