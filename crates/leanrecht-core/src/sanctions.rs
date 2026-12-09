//! Sanction catalogues, cross-statute Rückverweisungs-Ketten, reverse reference graph.
//!
//! A Verordnung catalogue ("Ordnungswidrig im Sinne des § 53 Abs. 1 Nr. 23 des Waffengesetzes
//! handelt, wer … entgegen § 12 Abs. 2 Satz 2 …") is a chain:
//! Verordnung-Nummer → Bezugsnorm (`entgegen § X`) and Verordnung-Absatz → Gesetz-Nummer, which
//! must carry a Rückverweisungsklausel ("soweit die Rechtsverordnung … auf diese
//! Bußgeldvorschrift verweist").

use crate::citations::{Bezeichnung, GesetzRegistry, RohVerweis, extrahiere};
use crate::gii::{self, load_corpus};
use crate::model::{
    Absatz, Buchstabe, EinheitStatus, Gegenbeleg, GoldLabel, KettenStatus, NormEinheit, NormIndex,
    Nummer, Pfad, PruefStatus, SanktionsArt, Verweis, VerweisFunktion, Zeitbindung, ZielEbene,
    ketten_urteil, klausel_an_ziel, pruefe_verweis_in,
};
use anyhow::Result;
use rayon::prelude::*;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::LazyLock;
use std::time::Instant;

pub struct Korpus {
    pub dokumente: Vec<NormIndex>,
    pos: HashMap<String, usize>,
    pub registry: GesetzRegistry,
    pub toc_eintraege: usize,
}

impl Korpus {
    pub fn neu(dokumente: Vec<NormIndex>, toc: Option<&str>) -> Self {
        let mut registry = GesetzRegistry::default();
        let mut toc_eintraege = 0;
        if let Some(t) = toc {
            registry.add_toc(t);
            toc_eintraege = registry.slugs.len();
        }
        for d in &dokumente {
            registry.add_index(d);
        }
        let mut pos = HashMap::new();
        for (i, d) in dokumente.iter().enumerate() {
            pos.entry(d.gii_slug.clone()).or_insert(i);
        }
        Self {
            dokumente,
            pos,
            registry,
            toc_eintraege,
        }
    }

    pub fn laden(data_dir: &Path) -> Result<Self> {
        let dokumente = load_corpus(data_dir)?;
        let toc = std::fs::read_to_string(data_dir.join("gii-toc.xml")).ok();
        Ok(Self::neu(dokumente, toc.as_deref()))
    }

    pub fn get(&self, slug: &str) -> Option<&NormIndex> {
        self.pos.get(slug).map(|&i| &self.dokumente[i])
    }
}

/// A citing location: unit, paragraph, optional number and letter.
#[derive(Clone, Copy)]
pub struct Stelle<'a> {
    pub einheit: &'a NormEinheit,
    pub absatz: &'a Absatz,
    pub nummer: Option<&'a Nummer>,
    pub buchstabe: Option<&'a Buchstabe>,
}

impl<'a> Stelle<'a> {
    pub fn text(&self) -> &'a str {
        match (self.buchstabe, self.nummer) {
            (Some(b), _) => &b.text,
            (None, Some(n)) => &n.eigentext,
            (None, None) => &self.absatz.eigentext,
        }
    }

    pub fn span(&self) -> (usize, usize) {
        match (self.buchstabe, self.nummer) {
            (Some(b), _) => b.byte_span,
            (None, Some(n)) => n.byte_span,
            (None, None) => self.absatz.byte_span,
        }
    }

    pub fn pfad(&self) -> Pfad {
        Pfad {
            absatz: (!self.absatz.label.is_empty()).then(|| self.absatz.label.clone()),
            satz_heuristik: None,
            nummer: self.nummer.map(|n| n.label.clone()),
            buchstabe: self.buchstabe.map(|b| b.label.clone()),
        }
    }
}

/// All citing locations of active units, paragraphs, numbers and letters.
pub fn stellen(idx: &NormIndex) -> Vec<Stelle<'_>> {
    idx.einheiten
        .iter()
        .filter(|e| e.status == EinheitStatus::Aktiv)
        .flat_map(stellen_der_einheit)
        .collect()
}

/// Citing locations of one unit (active paragraphs, numbers and letters).
pub fn stellen_der_einheit(e: &NormEinheit) -> Vec<Stelle<'_>> {
    let mut out = Vec::new();
    for a in e
        .gliederung
        .iter()
        .filter(|a| a.status == EinheitStatus::Aktiv)
    {
        out.push(Stelle {
            einheit: e,
            absatz: a,
            nummer: None,
            buchstabe: None,
        });
        for n in a
            .nummern
            .iter()
            .filter(|n| n.status == EinheitStatus::Aktiv)
        {
            out.push(Stelle {
                einheit: e,
                absatz: a,
                nummer: Some(n),
                buchstabe: None,
            });
            for b in n
                .buchstaben
                .iter()
                .filter(|b| b.status == EinheitStatus::Aktiv)
            {
                out.push(Stelle {
                    einheit: e,
                    absatz: a,
                    nummer: Some(n),
                    buchstabe: Some(b),
                });
            }
        }
    }
    out
}

/// Removes editor notes "(+++ … +++)" so they are never read as citations.
pub fn ohne_hinweise(t: &str) -> Cow<'_, str> {
    if !t.contains("(+++") {
        return Cow::Borrowed(t);
    }
    let mut out = String::with_capacity(t.len());
    let mut rest = t;
    while let Some(s) = rest.find("(+++") {
        out.push_str(&rest[..s]);
        rest = match rest[s..].find("+++)") {
            Some(e) => &rest[s + e + 4..],
            None => "",
        };
    }
    out.push_str(rest);
    Cow::Owned(out)
}

fn zitat_fenster(text: &str, start: usize, end: usize) -> String {
    if text.len() <= 480 {
        return text.to_string();
    }
    let mut a = start.saturating_sub(180);
    while !text.is_char_boundary(a) {
        a += 1;
    }
    let mut b = (end + 180).min(text.len());
    while !text.is_char_boundary(b) {
        b -= 1;
    }
    format!(
        "{}{}{}",
        if a > 0 { "…" } else { "" },
        &text[a..b],
        if b < text.len() { "…" } else { "" }
    )
}

pub fn verweis_aus(
    idx: &NormIndex,
    stelle: &Stelle,
    text: &str,
    roh: &RohVerweis,
    funktion: VerweisFunktion,
) -> Verweis {
    let bez = match &roh.bezeichnung {
        Bezeichnung::Implizit => None,
        Bezeichnung::Dieses(s)
        | Bezeichnung::Name(s)
        | Bezeichnung::Kuerzel(s)
        | Bezeichnung::Eu(s)
        | Bezeichnung::Land(s) => Some(s.clone()),
    };
    Verweis {
        quelle: idx.ort(&stelle.einheit.enbez, stelle.pfad(), stelle.span()),
        zitat: zitat_fenster(text, roh.start, roh.end),
        fundtext: roh.fundtext.clone(),
        ziel_slug: roh.ziel_slug.clone(),
        ziel_bezeichnung: bez,
        ziel_einheit: roh.einheit.clone(),
        ziel_pfad: roh.pfad.clone(),
        ziel_ebene: roh.ziel_ebene,
        zeitbindung: fassung_der_quelle(idx, &stelle.einheit.enbez, roh)
            .unwrap_or_else(|| roh.zeitbindung.clone()),
        funktion,
        entgegen: roh.kontext.entgegen,
        bezeichnung_uebertragen: roh.bezeichnung_uebertragen,
    }
}

/// Treaty annexes that reproduce statute text as agreed (never consolidated afterwards):
/// every citation there is bound to that edition. EinigVtr Anlage I–III reproduce 1990 text
/// (DMBilG, DDR law), so HGB § 249 Abs. 3 there is the HGB of 1990, not of today.
pub const HISTORISCHE_ANLAGEN: &[(&str, &str, &str)] = &[("einigvtr", "Anlage I", "1990")];

static ABWEICHUNG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\babweichung(?:en)?\s+(?:von|zu)\b|AbweichV\b").unwrap());

/// "Verordnung zur vorübergehenden Abweichung von der …": its Anhang modifies another law.
pub fn ist_abweichungsverordnung(idx: &NormIndex) -> bool {
    idx.ist_verordnung()
        && [&idx.langue, &idx.kurzue, &idx.amtabk]
            .into_iter()
            .flatten()
            .any(|n| ABWEICHUNG.is_match(n))
}

/// The edition a dynamic citation is bound to by where it stands, independent of its wording:
/// a historical treaty annex (`HISTORISCHE_ANLAGEN`), or an Abweichungsverordnung citing a unit
/// of another law that its own Anhang/Anlage modifies (the citation means the modified text,
/// not the unmodified base law of the corpus). Both yield a static binding, hence
/// `datenlageOffen` instead of a claimed break.
pub fn fassung_der_quelle(idx: &NormIndex, einheit: &str, roh: &RohVerweis) -> Option<Zeitbindung> {
    if roh.zeitbindung != Zeitbindung::Dynamisch {
        return None;
    }
    if let Some((_, _, fassung)) = HISTORISCHE_ANLAGEN
        .iter()
        .find(|(slug, praefix, _)| idx.gii_slug == *slug && einheit.starts_with(praefix))
    {
        return Some(Zeitbindung::Statisch((*fassung).to_string()));
    }
    if roh.ziel_ebene != ZielEbene::ExternBund || !ist_abweichungsverordnung(idx) {
        return None;
    }
    let anhang = idx
        .einheiten
        .iter()
        .filter(|e| e.enbez.starts_with("Anhang") || e.enbez.starts_with("Anlage"))
        .find(|e| erwaehnt(&e.text, &roh.einheit))?;
    Some(Zeitbindung::Statisch(format!(
        "Fassung nach {} der {}",
        anhang.enbez,
        idx.amtabk.as_deref().unwrap_or(&idx.jurabk)
    )))
}

pub fn allgemeine_funktion(roh: &RohVerweis) -> VerweisFunktion {
    let k = &roh.kontext;
    if k.auf_grund || k.ermaechtigung {
        VerweisFunktion::Rechtsgrund
    } else if k.entsprechend {
        VerweisFunktion::EntsprechendeAnwendung
    } else if k.geahndet {
        VerweisFunktion::Rechtsfolge
    } else if k.im_sinne {
        VerweisFunktion::Rueckverweisung
    } else {
        VerweisFunktion::Sonstig
    }
}

static OWI_INTRO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[Oo]rdnungswidrig\b[^;]{0,500}?\bhandelt(?: auch)?,? (?:wer|soweit|wenn)\b")
        .unwrap()
});
/// List introduction naming another law: "… folgende Bußgeldvorschriften des LFGB entsprechend:".
static FREMDE_LISTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:des|der) [^:;]{0,160}?(?:[Gg]esetz|[Oo]rdnung|[Vv]erordnung|[Bb]uch)[a-zäöüß]*\b[^:;]{0,80}:\s*$").unwrap()
});

/// Citations at a location. Inside a list whose introduction names another law (or inside a
/// second list of the paragraph), undesignated citations are not attributed to the citing law.
pub fn extrahiere_an(st: &Stelle, text: &str, reg: &GesetzRegistry, slug: &str) -> Vec<RohVerweis> {
    let mut v = extrahiere(text, Some(reg), slug);
    if let Some(n) = st.nummer {
        let einleitung = st
            .absatz
            .listen_einleitungen
            .get(n.liste)
            .map(String::as_str)
            .unwrap_or("");
        if n.liste > 0 || FREMDE_LISTE.is_match(einleitung) {
            for r in v
                .iter_mut()
                .filter(|r| r.bezeichnung == Bezeichnung::Implizit)
            {
                r.ziel_ebene = ZielEbene::Unbekannt;
                r.ziel_slug = None;
            }
        }
    }
    v
}
static OWI_NACHGESTELLT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bhandelt ordnungswidrig\b").unwrap());
static STRAF_INTRO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bbestraft,? (?:wer|soweit|wenn)\b").unwrap());
static STRAF_NACHGESTELLT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Wer\b[^;]{0,1500}?\bwird[^.;]{0,300}?\bbestraft\b").unwrap());
/// "… wird nicht nach § 370 … bestraft" is an exemption, not a penal catalogue.
static STRAF_NEGIERT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bwird\s+nicht\b|\bnicht\s+(?:nach|wegen)\b").unwrap());
/// Articles in front of a possible law name (candidates for foreign laws named in a paragraph).
static ARTIKEL_VOR_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:des|der|die|das|den|dem)\s+").unwrap());
static FASSUNG_IM_TEXT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"geltenden Fassung|a\. ?F\.|alter Fassung|in der Fassung (?:der Bekanntmachung )?vom",
    )
    .unwrap()
});

/// Detects a sanction catalogue paragraph; returns its kind and where the introduction ends.
pub fn katalog_art(eigentext: &str) -> Option<(SanktionsArt, usize)> {
    let owi = OWI_INTRO
        .find(eigentext)
        .map(|m| m.end())
        .or_else(|| OWI_NACHGESTELLT.is_match(eigentext).then_some(0));
    let straf = STRAF_INTRO
        .find(eigentext)
        .filter(|m| {
            let satz_anfang = eigentext[..m.start()]
                .rfind(['.', ';'])
                .map_or(0, |i| i + 1);
            !STRAF_NEGIERT.is_match(&eigentext[satz_anfang..m.end()])
        })
        .map(|m| m.end())
        .or_else(|| {
            STRAF_NACHGESTELLT
                .find(eigentext)
                .filter(|m| !STRAF_NEGIERT.is_match(m.as_str()))
                .map(|_| 0)
        });
    match (owi, straf) {
        (Some(o), Some(s)) if s < o && s > 0 => Some((SanktionsArt::Straf, s)),
        (Some(o), _) => Some((SanktionsArt::Bussgeld, o)),
        (None, Some(s)) => Some((SanktionsArt::Straf, s)),
        (None, None) => None,
    }
}

/// Sentence boundary: "." or ";" before a capitalised word, a paragraph mark ("(2) § 331 …")
/// or "§" ("Abs. 1", "Nr. 2" continue the sentence).
static SATZGRENZE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[.;]\s+(?:\(\d{1,3}[a-z]?\)|[A-ZÄÖÜ„§])").unwrap());
/// "Ordnungswidrig im Sinne des", "Straftat im Sinne des" – not "Geschäftsleiter im Sinne des".
static SANKTION_IM_SINNE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:ordnungswidrig(?:keit(?:en)?)?|straftat(?:en)?|strafbar)\s+im\s+Sinne\s+(?:des|der|von)\s*$").unwrap()
});
/// "Ordnungswidrig im Sinne des § 15 … oder im Sinne des § 7 …": a second anchor of the row.
static REIHUNG_IM_SINNE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:oder|und|sowie)\s+im\s+Sinne\s+(?:des|der|von)\s*$").unwrap()
});
static SANKTION_VOR_IM_SINNE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:ordnungswidrig|straftat|strafbar)\S*\s+im\s+Sinne\b").unwrap()
});
static SANKTIONSFOLGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:bestraft|geahndet)\b|[Oo]rdnungswidrig").unwrap());

fn satzanfang(text: &str, pos: usize) -> usize {
    SATZGRENZE
        .find_iter(&text[..pos])
        .last()
        .map_or(0, |m| m.start() + 1)
}

fn satzende(text: &str, pos: usize) -> usize {
    SATZGRENZE
        .find(&text[pos..])
        .map_or(text.len(), |m| pos + m.start())
}

/// A Rückverweisung ties the sanction of the catalogue to the cited norm: "Ordnungswidrig im
/// Sinne des § 53 … handelt", "Nach § 48 … wird bestraft", or an external citation inside the
/// sentence that introduces the catalogue ("Ordnungswidrig nach § 32 … des X-Gesetzes handelt,
/// wer"). Definitional citations ("als Geschäftsleiter im Sinne des § 1 Absatz 2 des KWG") and
/// citations in other sentences of the paragraph ("Die §§ 55, 56 Abs. 1 des VAG sind nicht
/// anzuwenden.") are no anchors.
fn sanktionsanker(text: &str, r: &RohVerweis, intro_end: usize) -> bool {
    let k = &r.kontext;
    if k.entgegen || k.ermaechtigung {
        return false;
    }
    let satz = satzanfang(text, r.start);
    let vor = &text[satz..r.start];
    if k.im_sinne {
        return SANKTION_IM_SINNE.is_match(vor)
            || (REIHUNG_IM_SINNE.is_match(vor) && SANKTION_VOR_IM_SINNE.is_match(vor));
    }
    if k.nach_satzanfang {
        return SANKTIONSFOLGE.is_match(&text[r.end..satzende(text, r.end)]);
    }
    r.ziel_ebene == ZielEbene::ExternBund
        && r.start < intro_end
        && satz == satzanfang(text, intro_end)
}

pub struct SanktionsAbsatz<'a> {
    pub einheit: &'a NormEinheit,
    pub absatz: &'a Absatz,
    pub art: SanktionsArt,
    /// Rückverweisungen to the authorising law's sanction provision.
    pub anker: Vec<Verweis>,
    /// Bezugsnormen and Ermächtigungen inside the catalogue.
    pub glieder: Vec<Verweis>,
}

fn blankett(art: SanktionsArt) -> VerweisFunktion {
    match art {
        SanktionsArt::Bussgeld => VerweisFunktion::BlankettBussgeld,
        SanktionsArt::Straf => VerweisFunktion::BlankettStraf,
    }
}

pub fn sanktionsabsaetze<'a>(idx: &'a NormIndex, reg: &GesetzRegistry) -> Vec<SanktionsAbsatz<'a>> {
    let mut out = Vec::new();
    for e in idx
        .einheiten
        .iter()
        .filter(|e| e.status == EinheitStatus::Aktiv)
    {
        for a in e
            .gliederung
            .iter()
            .filter(|a| a.status == EinheitStatus::Aktiv)
        {
            let eigen = ohne_hinweise(&a.eigentext);
            let Some((art, intro_end)) = katalog_art(&eigen) else {
                continue;
            };
            let mut sa = SanktionsAbsatz {
                einheit: e,
                absatz: a,
                art,
                anker: Vec::new(),
                glieder: Vec::new(),
            };
            let stelle = Stelle {
                einheit: e,
                absatz: a,
                nummer: None,
                buchstabe: None,
            };
            for r in extrahiere(&eigen, Some(reg), &idx.gii_slug) {
                if sanktionsanker(&eigen, &r, intro_end) {
                    sa.anker.push(verweis_aus(
                        idx,
                        &stelle,
                        &eigen,
                        &r,
                        VerweisFunktion::Rueckverweisung,
                    ));
                } else if r.start >= intro_end || intro_end == 0 {
                    sa.glieder.push(verweis_aus(
                        idx,
                        &stelle,
                        &eigen,
                        &r,
                        glied_funktion(&r, art),
                    ));
                }
            }
            for n in a
                .nummern
                .iter()
                .filter(|n| n.status == EinheitStatus::Aktiv)
            {
                let mut stellen = vec![Stelle {
                    einheit: e,
                    absatz: a,
                    nummer: Some(n),
                    buchstabe: None,
                }];
                for b in n
                    .buchstaben
                    .iter()
                    .filter(|b| b.status == EinheitStatus::Aktiv)
                {
                    stellen.push(Stelle {
                        einheit: e,
                        absatz: a,
                        nummer: Some(n),
                        buchstabe: Some(b),
                    });
                }
                for st in stellen {
                    let text = ohne_hinweise(st.text());
                    for r in extrahiere_an(&st, &text, reg, &idx.gii_slug) {
                        sa.glieder
                            .push(verweis_aus(idx, &st, &text, &r, glied_funktion(&r, art)));
                    }
                }
            }
            out.push(sa);
        }
    }
    out
}

fn glied_funktion(r: &RohVerweis, art: SanktionsArt) -> VerweisFunktion {
    if r.kontext.ermaechtigung || r.kontext.auf_grund {
        VerweisFunktion::Rechtsgrund
    } else if r.kontext.entsprechend {
        VerweisFunktion::EntsprechendeAnwendung
    } else {
        blankett(art)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub enum Kategorie {
    /// VO-Rückverweisung points to a repealed/missing Gesetz provision.
    KetteRueckverweisGebrochen,
    /// Bezugsnorm (`entgegen § X`) in the same law is repealed/missing.
    IntraBezugsnormGebrochen,
    /// Bezugsnorm in another law is repealed/missing.
    ExternBezugsnormGebrochen,
    /// Ermächtigungsnorm cited in a Rückverweisungsklausel is repealed/missing.
    ErmaechtigungGebrochen,
    /// Other citation inside a catalogue is repealed/missing.
    SonstigerKatalogverweisGebrochen,
    /// Rückverweisung target exists but carries no Rückverweisungsklausel.
    KetteKlauselFehlt,
    /// OWi catalogue points to a Straf clause or vice versa.
    KetteArtWiderspruch,
    /// Hint: no authorisation of the Verordnung's Eingangsformel is listed in the clause.
    KetteErmaechtigungNichtGedeckt,
}

#[derive(Debug, Clone, Serialize)]
pub struct KettenInfo {
    pub verordnung_slug: String,
    pub gesetz_slug: String,
    pub art_quelle: SanktionsArt,
    pub anker: Verweis,
    pub anker_status: PruefStatus,
    pub klausel: Option<SanktionsArt>,
    pub status: KettenStatus,
    pub ermaechtigungen_klausel: Vec<String>,
    pub ermaechtigungen_eingangsformel: Vec<String>,
    pub glieder: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Befund {
    pub id: String,
    pub kategorie: Kategorie,
    pub konfidenz: &'static str,
    pub titel: String,
    pub verweis: Verweis,
    pub status: PruefStatus,
    pub ziel_detail: String,
    pub gegenbeleg: Gegenbeleg,
    pub kette: Option<KettenInfo>,
    pub goldlabel_bezug: Vec<String>,
    pub rueckwaerts: Vec<String>,
    pub zertifikat: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RueckRef {
    pub quelle_slug: String,
    pub quelle: String,
    pub ziel_pfad: String,
    pub funktion: VerweisFunktion,
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct Statistik {
    pub verweise_gesamt: usize,
    pub verweise_aufgeloest: usize,
    pub verweise_extern_bund: usize,
    pub verweise_eu: usize,
    pub verweise_unbekannt: usize,
    pub katalog_absaetze_bussgeld: usize,
    pub katalog_absaetze_straf: usize,
    pub katalog_glieder: usize,
    pub rueckverweisungsklauseln: usize,
    pub ketten: usize,
    pub ketten_status: BTreeMap<String, usize>,
    pub glieder_status: BTreeMap<String, usize>,
    pub unterdrueckt_statisch: usize,
    pub unterdrueckt_praefix: usize,
    pub unterdrueckt_nummernstil: usize,
    pub unterdrueckt_mehrdeutig: usize,
    /// Anchors without own clause whose paragraph or sibling anchor carries one.
    pub klausel_anderswo: usize,
}

impl Statistik {
    fn add(&mut self, o: &Statistik) {
        self.verweise_gesamt += o.verweise_gesamt;
        self.verweise_aufgeloest += o.verweise_aufgeloest;
        self.verweise_extern_bund += o.verweise_extern_bund;
        self.verweise_eu += o.verweise_eu;
        self.verweise_unbekannt += o.verweise_unbekannt;
        self.katalog_absaetze_bussgeld += o.katalog_absaetze_bussgeld;
        self.katalog_absaetze_straf += o.katalog_absaetze_straf;
        self.katalog_glieder += o.katalog_glieder;
        self.rueckverweisungsklauseln += o.rueckverweisungsklauseln;
        self.ketten += o.ketten;
        for (k, v) in &o.ketten_status {
            *self.ketten_status.entry(k.clone()).or_default() += v;
        }
        for (k, v) in &o.glieder_status {
            *self.glieder_status.entry(k.clone()).or_default() += v;
        }
        self.unterdrueckt_statisch += o.unterdrueckt_statisch;
        self.unterdrueckt_praefix += o.unterdrueckt_praefix;
        self.unterdrueckt_nummernstil += o.unterdrueckt_nummernstil;
        self.unterdrueckt_mehrdeutig += o.unterdrueckt_mehrdeutig;
        self.klausel_anderswo += o.klausel_anderswo;
    }
}

struct DokErgebnis {
    befunde: Vec<Befund>,
    rueck: Vec<(String, String, RueckRef)>,
    stat: Statistik,
}

fn kurzstatus(s: &PruefStatus) -> &'static str {
    match s {
        PruefStatus::ZielVorhanden => "zielVorhanden",
        PruefStatus::ZielAufgehoben => "zielAufgehoben",
        PruefStatus::ZielFehltInVollstaendigemDokument => "zielFehltInVollstaendigemDokument",
        PruefStatus::DatenlageOffen => "datenlageOffen",
    }
}

fn kettenstatus_name(s: &KettenStatus) -> String {
    match s {
        KettenStatus::Intakt => "intakt".into(),
        KettenStatus::BezugsnormGebrochen(_) => "bezugsnormGebrochen".into(),
        KettenStatus::RueckverweisGebrochen(_) => "rueckverweisGebrochen".into(),
        KettenStatus::KlauselFehlt => "klauselFehlt".into(),
        KettenStatus::Offen => "offen".into(),
    }
}

fn erwaehnt(text: &str, einheit: &str) -> bool {
    let mut start = 0;
    while let Some(i) = text[start..].find(einheit) {
        let e = start + i + einheit.len();
        let next = text[e..].chars().next();
        if !next.is_some_and(|c| c.is_alphanumeric()) {
            return true;
        }
        start = e;
    }
    false
}

/// Whether `text` cites `einheit` of `ziel_slug`: literally ("§ 4") or inside a plural chain
/// ("die §§ 2 und 4 Absatz 1", FuttMV § 50 Abs. 3).
fn nennt(text: &str, citing_slug: &str, ziel_slug: Option<&str>, einheit: &str) -> bool {
    if erwaehnt(text, einheit) {
        return true;
    }
    (text.contains("§§") || text.contains("Artikel ") || text.contains("Art. "))
        && extrahiere(text, None, citing_slug)
            .iter()
            .any(|r| r.einheit == einheit && r.ziel_slug.as_deref() == ziel_slug)
}

static UEBERGANG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)übergang|anwendungs(?:vorschrift|bestimmung)|weitere anwendung").unwrap()
});
static FORTGELTUNG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"gilt fort|gelten fort|weiter anzuwenden|Fortgeltung").unwrap());
/// Footnote declaring the italic words of a unit obsolete ("§ 7 Nr. 3 Kursivdruck: Gegenstandslos").
static KURSIV_GEGENSTANDSLOS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)kursiv\w*\s*:?\s*(?:gegenstandslos|nicht mehr anzuwenden|überholt)").unwrap()
});

/// A proven defect of the GII XML (not of the law), curated in `fixtures/gii_datenfehler.json`
/// with official evidence. The scanner attaches it as counter-evidence instead of reporting a
/// statutory defect; the index itself stays as published.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GiiDatenfehler {
    pub gii_slug: String,
    pub einheit: String,
    pub absatz: Option<String>,
    /// SHA-256 of the GII XML the defect was verified against.
    pub source_sha256: String,
    pub befund: String,
    pub beleg: String,
    pub beleg_url: String,
    pub geprueft: String,
}

#[derive(Deserialize)]
struct DatenfehlerDatei {
    eintraege: Vec<GiiDatenfehler>,
}

pub static GII_DATENFEHLER: LazyLock<Vec<GiiDatenfehler>> = LazyLock::new(|| {
    serde_json::from_str::<DatenfehlerDatei>(include_str!("../../../fixtures/gii_datenfehler.json"))
        .expect("fixtures/gii_datenfehler.json ist gültiges JSON")
        .eintraege
});

/// The curated GII data error a citation runs into, if any.
pub fn gii_datenfehler(v: &Verweis) -> Option<&'static GiiDatenfehler> {
    GII_DATENFEHLER.iter().find(|d| {
        v.ziel_slug.as_deref() == Some(d.gii_slug.as_str())
            && v.ziel_einheit == d.einheit
            && (d.absatz.is_none() || d.absatz == v.ziel_pfad.absatz)
    })
}

/// Italic words of the citing unit that its footnote declares obsolete, limited to the italic
/// run that both stands in the citing location and names the cited unit (`<I>oder § 8</I>`).
fn kursiv_gegenstandslos(e: &NormEinheit, slug: &str, v: &Verweis) -> Option<String> {
    if !KURSIV_GEGENSTANDSLOS.is_match(&e.fussnoten) {
        return None;
    }
    let lauf = e.kursiv.iter().find(|k| {
        v.zitat.contains(k.as_str()) && nennt(k, slug, v.ziel_slug.as_deref(), &v.ziel_einheit)
    })?;
    let fussnote: String = e.fussnoten.trim().chars().take(300).collect();
    Some(format!("Kursivdruck „{lauf}“ – Fußnote: {fussnote}"))
}

/// Looks for counter-evidence: curated GII data errors, editor notes (including italic words
/// declared obsolete), transitional or continuation provisions.
pub fn gegenbeleg(
    quelle: &NormIndex,
    stelle_einheit: &str,
    ziel: Option<&NormIndex>,
    v: &Verweis,
) -> Gegenbeleg {
    let ziel_name = &v.ziel_einheit;
    if let Some(d) = gii_datenfehler(v) {
        let geaendert = ziel.is_some_and(|z| z.source_sha256 != d.source_sha256);
        return Gegenbeleg::HerausgeberHinweis(format!(
            "GII-Datenfehler (fixtures/gii_datenfehler.json, geprüft {}): {} Beleg: {} <{}>{}",
            d.geprueft,
            d.befund,
            d.beleg,
            d.beleg_url,
            if geaendert {
                " – Achtung: GII-XML seit der Prüfung geändert"
            } else {
                ""
            }
        ));
    }
    if let Some(e) = quelle.einheit(stelle_einheit)
        && let Some(h) = kursiv_gegenstandslos(e, &quelle.gii_slug, v)
    {
        return Gegenbeleg::HerausgeberHinweis(h);
    }
    if let Some(e) = quelle.einheit(stelle_einheit)
        && e.fussnoten.contains("(+++")
        && (erwaehnt(&e.fussnoten, ziel_name) || e.fussnoten.contains("Verweis"))
    {
        return Gegenbeleg::HerausgeberHinweis(e.fussnoten.chars().take(400).collect());
    }
    if let Some(z) = ziel
        && let Some(e) = z.einheit(ziel_name)
        && e.fussnoten.contains("(+++")
        && !e.fussnoten.trim().is_empty()
    {
        return Gegenbeleg::HerausgeberHinweis(e.fussnoten.chars().take(400).collect());
    }
    let gleiches_gesetz = v.ziel_slug.as_deref() == Some(quelle.gii_slug.as_str());
    let kandidaten: Vec<&NormIndex> = if gleiches_gesetz {
        vec![quelle]
    } else {
        std::iter::once(quelle).chain(ziel).collect()
    };
    for idx in kandidaten {
        for e in idx
            .einheiten
            .iter()
            .filter(|e| e.status == EinheitStatus::Aktiv)
        {
            if e.enbez == stelle_einheit && idx.gii_slug == quelle.gii_slug {
                continue;
            }
            // A table of contents lists every unit; it proves no transition (HeimG, Astra R1).
            if e.enbez.starts_with("Inhalts") {
                continue;
            }
            let ziel_slug = v.ziel_slug.as_deref();
            if !nennt(&e.text, &idx.gii_slug, ziel_slug, ziel_name) {
                continue;
            }
            let titel = e.titel.as_deref().unwrap_or("");
            let absatz_text = e
                .gliederung
                .iter()
                .find(|a| nennt(&a.text, &idx.gii_slug, ziel_slug, ziel_name))
                .map(|a| a.text.as_str())
                .unwrap_or(&e.text);
            let satz = absatz_text.chars().take(400).collect::<String>();
            if UEBERGANG.is_match(titel) {
                return Gegenbeleg::Uebergangsvorschrift(format!(
                    "{} {}: {}",
                    idx.jurabk, e.enbez, satz
                ));
            }
            if FORTGELTUNG.is_match(&e.text) && idx.gii_slug == quelle.gii_slug {
                return Gegenbeleg::Fortgeltungsanordnung(format!(
                    "{} {}: {}",
                    idx.jurabk, e.enbez, satz
                ));
            }
        }
    }
    Gegenbeleg::Keiner
}

fn ziel_detail(ziel: &NormIndex, v: &Verweis, status: PruefStatus) -> String {
    let e = ziel.einheit(&v.ziel_einheit);
    match (status, e) {
        (PruefStatus::ZielAufgehoben, Some(e)) if e.status == EinheitStatus::Weggefallen => {
            format!(
                "{} {} ist weggefallen{}",
                ziel.jurabk,
                e.enbez,
                e.aus_bereich
                    .as_ref()
                    .map(|b| format!(" (Bereich „{b}“)"))
                    .unwrap_or_default()
            )
        }
        (PruefStatus::ZielAufgehoben, None) => format!(
            "{} {} liegt in einem weggefallenen Bereich ({})",
            ziel.jurabk,
            v.ziel_einheit,
            ziel.bereich_fuer(&v.ziel_einheit)
                .map(|b| b.roh.as_str())
                .unwrap_or("?")
        ),
        (_, Some(e)) => {
            let abs: Vec<String> = e
                .gliederung
                .iter()
                .map(|a| {
                    let l = if a.label.is_empty() {
                        "ungezählt".to_string()
                    } else {
                        format!("({})", a.label)
                    };
                    let w = if a.status == EinheitStatus::Weggefallen {
                        " weggefallen"
                    } else {
                        ""
                    };
                    let n = if a.nummern.is_empty() {
                        String::new()
                    } else {
                        format!(
                            " Nr. {}",
                            a.nummern
                                .iter()
                                .map(|n| {
                                    if n.status == EinheitStatus::Weggefallen {
                                        format!("{}(w)", n.label)
                                    } else {
                                        n.label.clone()
                                    }
                                })
                                .collect::<Vec<_>>()
                                .join(",")
                        )
                    };
                    format!("{l}{w}{n}")
                })
                .collect();
            format!("{} {} hat: {}", ziel.jurabk, e.enbez, abs.join("; "))
        }
        (_, None) => format!(
            "{} (vollständiger Index, {} Einheiten) enthält keine Einheit {}",
            ziel.jurabk,
            ziel.einheiten.len(),
            v.ziel_einheit
        ),
    }
}

fn befund_id(v: &Verweis) -> String {
    format!(
        "{}:{}{}->{}:{}{}",
        v.quelle.gii_slug,
        v.quelle.einheit,
        v.quelle.pfad.anzeige(),
        v.ziel_slug.clone().unwrap_or_default(),
        v.ziel_einheit,
        v.ziel_pfad.anzeige()
    )
}

/// A broken citation whose law attribution is ambiguous: an undesignated citation whose unit
/// exists in a law named in the same paragraph, or a designation taken over from a later unit
/// of the chain while the citing law has the unit itself.
/// The authorising law named in the Rückverweisung ("im Sinne des § 53 … des Waffengesetzes")
/// never counts: undesignated catalogue members of a Verordnung refer to the Verordnung.
fn mehrdeutig(
    k: &Korpus,
    idx: &NormIndex,
    sa: &SanktionsAbsatz,
    g: &Verweis,
    reg: &GesetzRegistry,
) -> bool {
    if g.bezeichnung_uebertragen && idx.finde_einheit(&g.ziel_einheit).is_some() {
        return true;
    }
    if g.ziel_bezeichnung.is_some() {
        return false;
    }
    let text = ohne_hinweise(&sa.absatz.text);
    let mut fremde: BTreeSet<String> = extrahiere(&text, Some(reg), &idx.gii_slug)
        .into_iter()
        .filter_map(|r| r.ziel_slug)
        .collect();
    for m in ARTIKEL_VOR_NAME.find_iter(&text) {
        if let Some((s, _)) = reg.resolve_name_prefix(&text[m.end()..], &idx.gii_slug) {
            fremde.insert(s);
        }
    }
    fremde.remove(&idx.gii_slug);
    for a in &sa.anker {
        if let Some(s) = &a.ziel_slug {
            fremde.remove(s);
        }
    }
    fremde
        .iter()
        .filter_map(|s| k.get(s))
        .any(|d| d.finde_einheit(&g.ziel_einheit).is_some())
}

/// A closing clause attached to the last letter of the last number ("i) …, soweit eine
/// Rechtsverordnung … auf diese Bußgeldvorschrift verweist.", ChemG § 26 Abs. 2) may govern the
/// whole paragraph; a clause on a specific number does not.
fn klausel_im_zielabsatz(g: &NormIndex, anker: &Verweis) -> bool {
    let Some(e) = g.einheit(&anker.ziel_einheit) else {
        return false;
    };
    e.gliederung
        .iter()
        .filter(|a| {
            anker
                .ziel_pfad
                .absatz
                .as_ref()
                .is_none_or(|l| &a.label == l)
        })
        .filter_map(|a| a.nummern.last())
        .any(|n| {
            let Some(b) = n.buchstaben.last() else {
                return false;
            };
            if gii::klausel_art(&b.text).is_some() {
                return true;
            }
            // Clause after the letter list of the last number: it closes the whole sentence.
            let kopf: String = b.text.chars().take(40).collect();
            match (gii::klausel_pos(&n.text), n.text.find(&kopf)) {
                (Some(k), Some(pb)) => k > pb,
                _ => false,
            }
        })
}

fn punktnummer(enbez: &str) -> bool {
    enbez.split_once(' ').is_some_and(|(_, n)| n.contains('.'))
}

fn praefix(enbez: &str) -> &str {
    enbez.split(' ').next().unwrap_or("")
}

fn eingangsformel_ermaechtigungen(
    idx: &NormIndex,
    reg: &GesetzRegistry,
    gesetz: &str,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for e in idx.einheiten.iter().filter(|e| e.enbez == "Eingangsformel") {
        for r in extrahiere(&ohne_hinweise(&e.text), Some(reg), &idx.gii_slug) {
            if r.ziel_slug.as_deref() == Some(gesetz) && !out.contains(&r.einheit) {
                out.push(r.einheit);
            }
        }
    }
    out
}

fn klausel_ermaechtigungen(
    gesetz: &NormIndex,
    anker: &Verweis,
    reg: &GesetzRegistry,
) -> Vec<String> {
    let Some(e) = gesetz.einheit(&anker.ziel_einheit) else {
        return Vec::new();
    };
    let mut texte: Vec<&str> = Vec::new();
    for a in &e.gliederung {
        if anker
            .ziel_pfad
            .absatz
            .as_ref()
            .is_some_and(|l| l != &a.label)
        {
            continue;
        }
        match &anker.ziel_pfad.nummer {
            Some(n) => {
                if let Some(x) = a.nummern.iter().find(|x| &x.label == n) {
                    texte.push(&x.text);
                }
                if a.rueckverweisungsklausel.is_some() {
                    texte.push(&a.eigentext);
                }
            }
            None => texte.push(&a.text),
        }
    }
    let mut out: Vec<String> = Vec::new();
    for t in texte {
        for r in extrahiere(&ohne_hinweise(t), Some(reg), &gesetz.gii_slug) {
            if r.kontext.ermaechtigung
                && r.ziel_ebene == ZielEbene::Intern
                && !out.contains(&r.einheit)
            {
                out.push(r.einheit);
            }
        }
    }
    out
}

fn pruefe_dokument(k: &Korpus, idx: &NormIndex) -> DokErgebnis {
    let mut erg = DokErgebnis {
        befunde: Vec::new(),
        rueck: Vec::new(),
        stat: Statistik::default(),
    };
    let reg = &k.registry;

    // Reverse graph over every citation of every active location.
    for st in stellen(idx) {
        let text = ohne_hinweise(st.text());
        for r in extrahiere_an(&st, &text, reg, &idx.gii_slug) {
            erg.stat.verweise_gesamt += 1;
            match r.ziel_ebene {
                ZielEbene::Eu => erg.stat.verweise_eu += 1,
                ZielEbene::Unbekannt => erg.stat.verweise_unbekannt += 1,
                ZielEbene::ExternBund => erg.stat.verweise_extern_bund += 1,
                _ => {}
            }
            if let Some(z) = &r.ziel_slug {
                erg.stat.verweise_aufgeloest += 1;
                erg.rueck.push((
                    z.clone(),
                    r.einheit.clone(),
                    RueckRef {
                        quelle_slug: idx.gii_slug.clone(),
                        quelle: format!(
                            "{} {}{}",
                            idx.jurabk,
                            st.einheit.enbez,
                            st.pfad().anzeige()
                        ),
                        ziel_pfad: r.pfad.anzeige(),
                        funktion: allgemeine_funktion(&r),
                    },
                ));
            }
        }
    }
    for e in &idx.einheiten {
        for a in &e.gliederung {
            if a.rueckverweisungsklausel.is_some()
                || a.nummern
                    .iter()
                    .any(|n| n.rueckverweisungsklausel.is_some())
            {
                erg.stat.rueckverweisungsklauseln += 1;
            }
        }
    }

    for sa in sanktionsabsaetze(idx, reg) {
        match sa.art {
            SanktionsArt::Bussgeld => erg.stat.katalog_absaetze_bussgeld += 1,
            SanktionsArt::Straf => erg.stat.katalog_absaetze_straf += 1,
        }
        // Cross-statute chain: VO-Absatz → Gesetz-Nummer with Rückverweisungsklausel.
        let mut kette_fuer_absatz: Option<KettenInfo> = None;
        // "Nach § 58 Absatz 1 Nummer 18, Absatz 4 bis 6 des LFGB": the clause sits on the
        // offence, not on the attempt/negligence paragraphs cited alongside.
        let mit_klausel: BTreeSet<&str> = sa
            .anker
            .iter()
            .filter(|a| a.ziel_ebene == ZielEbene::ExternBund)
            .filter_map(|a| {
                let s = a.ziel_slug.as_deref()?;
                k.get(s).and_then(|g| klausel_an_ziel(g, a)).map(|_| s)
            })
            .collect();
        for anker in sa
            .anker
            .iter()
            .filter(|a| a.ziel_ebene == ZielEbene::ExternBund)
        {
            let gslug = anker.ziel_slug.clone().unwrap_or_default();
            let gesetz = k.get(&gslug);
            let r = gesetz
                .map(|g| pruefe_verweis_in(g, anker))
                .unwrap_or(PruefStatus::DatenlageOffen);
            let klausel = gesetz.and_then(|g| klausel_an_ziel(g, anker));
            // Bezugsnormen are judged per catalogue member below; here only the anchor counts.
            let status = ketten_urteil(PruefStatus::ZielVorhanden, r, klausel.is_some());
            let info = KettenInfo {
                verordnung_slug: idx.gii_slug.clone(),
                gesetz_slug: gslug.clone(),
                art_quelle: sa.art,
                anker: anker.clone(),
                anker_status: r,
                klausel,
                status: status.clone(),
                ermaechtigungen_klausel: gesetz
                    .map(|g| klausel_ermaechtigungen(g, anker, reg))
                    .unwrap_or_default(),
                ermaechtigungen_eingangsformel: eingangsformel_ermaechtigungen(idx, reg, &gslug),
                glieder: sa.glieder.len(),
            };
            erg.stat.ketten += 1;
            *erg.stat
                .ketten_status
                .entry(kettenstatus_name(&status))
                .or_default() += 1;
            let mut neu = |kat: Kategorie,
                           konf: &'static str,
                           titel: String,
                           status: PruefStatus,
                           detail: String| {
                let gb = gegenbeleg(idx, &sa.einheit.enbez, gesetz, anker);
                erg.befunde.push(Befund {
                    id: format!("{}#{:?}", befund_id(anker), kat),
                    kategorie: kat,
                    konfidenz: konf,
                    titel,
                    verweis: anker.clone(),
                    status,
                    ziel_detail: detail,
                    gegenbeleg: gb,
                    kette: Some(info.clone()),
                    goldlabel_bezug: Vec::new(),
                    rueckwaerts: Vec::new(),
                    zertifikat: None,
                });
            };
            let quelle = anker.quelle.anzeige();
            if let Some(g) = gesetz {
                if r.ist_bruch() {
                    neu(
                        Kategorie::KetteRueckverweisGebrochen,
                        "hoch",
                        format!(
                            "{quelle} verweist auf {} – Ziel {}",
                            anker.ziel_anzeige(),
                            kurzstatus(&r)
                        ),
                        r,
                        ziel_detail(g, anker, r),
                    );
                } else if r == PruefStatus::ZielVorhanden {
                    let anderswo =
                        mit_klausel.contains(gslug.as_str()) || klausel_im_zielabsatz(g, anker);
                    if klausel.is_none() && anderswo {
                        erg.stat.klausel_anderswo += 1;
                    }
                    match klausel {
                        None if anderswo => {}
                        None => neu(
                            Kategorie::KetteKlauselFehlt,
                            "niedrig",
                            format!(
                                "{quelle}: {} trägt keine Rückverweisungsklausel",
                                anker.ziel_anzeige()
                            ),
                            r,
                            ziel_detail(g, anker, r),
                        ),
                        Some(art)
                            if art != sa.art
                                && g.einheit(&anker.ziel_einheit)
                                    .is_some_and(|e| gii::klausel_explizit(&e.text)) =>
                        {
                            neu(
                                Kategorie::KetteArtWiderspruch,
                                "mittel",
                                format!(
                                    "{quelle} ({:?}) verweist auf {} mit {:?}-Klausel",
                                    sa.art,
                                    anker.ziel_anzeige(),
                                    art
                                ),
                                r,
                                ziel_detail(g, anker, r),
                            )
                        }
                        Some(_) => {}
                    }
                    if !info.ermaechtigungen_klausel.is_empty()
                        && !info.ermaechtigungen_eingangsformel.is_empty()
                        && !info
                            .ermaechtigungen_eingangsformel
                            .iter()
                            .any(|e| info.ermaechtigungen_klausel.contains(e))
                    {
                        neu(
                            Kategorie::KetteErmaechtigungNichtGedeckt,
                            "niedrig",
                            format!(
                                "{quelle}: Eingangsformel ({}) ∩ Klausel-Ermächtigungen ({}) = ∅",
                                info.ermaechtigungen_eingangsformel.join(", "),
                                info.ermaechtigungen_klausel.join(", ")
                            ),
                            r,
                            ziel_detail(g, anker, r),
                        );
                    }
                }
            }
            if kette_fuer_absatz
                .as_ref()
                .is_none_or(|c| c.klausel.is_none() && info.klausel.is_some())
            {
                kette_fuer_absatz = Some(info);
            }
        }

        // Catalogue members: Bezugsnormen and Ermächtigungen.
        for g in &sa.glieder {
            erg.stat.katalog_glieder += 1;
            let ziel = g.ziel_slug.as_deref().and_then(|s| k.get(s));
            let status = ziel
                .map(|z| pruefe_verweis_in(z, g))
                .unwrap_or(PruefStatus::DatenlageOffen);
            *erg.stat
                .glieder_status
                .entry(kurzstatus(&status).into())
                .or_default() += 1;
            if !status.ist_bruch() {
                continue;
            }
            let z = ziel.expect("bruch setzt Zielindex voraus");
            if !z.hat_praefix(&format!("{} ", praefix(&g.ziel_einheit))) {
                erg.stat.unterdrueckt_praefix += 1;
                continue;
            }
            // "§ 12.19" style numbers live in an annexed ordinance (Anlage), not in the units.
            if punktnummer(&g.ziel_einheit) && !z.einheiten.iter().any(|e| punktnummer(&e.enbez)) {
                erg.stat.unterdrueckt_nummernstil += 1;
                continue;
            }
            if mehrdeutig(k, idx, &sa, g, reg) {
                erg.stat.unterdrueckt_mehrdeutig += 1;
                continue;
            }
            let stelle_text = &g.zitat;
            if FASSUNG_IM_TEXT.is_match(stelle_text) {
                erg.stat.unterdrueckt_statisch += 1;
                continue;
            }
            let intern = g.ziel_slug.as_deref() == Some(idx.gii_slug.as_str());
            let kat = match (g.funktion, intern) {
                (VerweisFunktion::Rechtsgrund, _) => Kategorie::ErmaechtigungGebrochen,
                (VerweisFunktion::BlankettBussgeld | VerweisFunktion::BlankettStraf, true) => {
                    Kategorie::IntraBezugsnormGebrochen
                }
                (VerweisFunktion::BlankettBussgeld | VerweisFunktion::BlankettStraf, false) => {
                    Kategorie::ExternBezugsnormGebrochen
                }
                _ => Kategorie::SonstigerKatalogverweisGebrochen,
            };
            let kette = kette_fuer_absatz.clone().map(|mut c| {
                c.status = ketten_urteil(status, c.anker_status, c.klausel.is_some());
                c
            });
            let gb = gegenbeleg(idx, &sa.einheit.enbez, ziel, g);
            erg.befunde.push(Befund {
                id: format!("{}#{:?}", befund_id(g), kat),
                kategorie: kat,
                // A curated GII data error is no statutory defect.
                konfidenz: if gii_datenfehler(g).is_some() {
                    "niedrig"
                } else if g.entgegen || g.funktion == VerweisFunktion::Rechtsgrund {
                    "hoch"
                } else {
                    "mittel"
                },
                titel: format!(
                    "{} verweist auf {} – Ziel {}",
                    g.quelle.anzeige(),
                    g.ziel_anzeige(),
                    kurzstatus(&status)
                ),
                verweis: g.clone(),
                status,
                ziel_detail: ziel_detail(z, g, status),
                gegenbeleg: gb,
                kette,
                goldlabel_bezug: Vec::new(),
                rueckwaerts: Vec::new(),
                zertifikat: None,
            });
        }
    }
    let _ = Zeitbindung::Dynamisch;
    erg
}

#[derive(Debug, Clone, Serialize)]
pub struct Referenzfall {
    pub fall: String,
    pub erwartet: String,
    pub gefunden: bool,
    pub befund_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KorpusInfo {
    pub dokumente: usize,
    pub vollstaendig: usize,
    pub unvollstaendig: Vec<(String, String)>,
    pub einheiten: usize,
    pub bytes: usize,
    pub toc_eintraege: usize,
    pub registry_namen: usize,
    pub registry_kuerzel: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct GoldlabelInfo {
    pub anzahl: usize,
    pub dokumente: usize,
    pub nach_grund: BTreeMap<String, usize>,
    pub nach_ort: BTreeMap<String, usize>,
    pub eintraege: Vec<GoldLabel>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RueckwaertsInfo {
    pub verweise_aufgeloest: usize,
    pub ziele: usize,
    pub meistzitiert: Vec<(String, usize)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScanBericht {
    pub werkzeug: String,
    pub korpus: KorpusInfo,
    pub statistik: Statistik,
    pub befunde_nach_kategorie: BTreeMap<String, usize>,
    pub referenzfaelle: Vec<Referenzfall>,
    pub befunde: Vec<Befund>,
    pub goldlabels: GoldlabelInfo,
    pub rueckwaertsindex: RueckwaertsInfo,
    pub zertifikate: Vec<String>,
    pub dauer_ms: BTreeMap<String, u128>,
}

pub const REFERENZFAELLE: &[(&str, &str, &str, Option<&str>, &str)] = &[
    ("AWaffV § 34 Nr. 11", "awaffv", "§ 34", None, "11"),
    (
        "TierSchNutztV § 44 Abs. 1 Nr. 44b",
        "tierschnutztv",
        "§ 44",
        Some("1"),
        "44b",
    ),
    (
        "WeinV § 52 Abs. 2 Nr. 2",
        "weinv_1995",
        "§ 52",
        Some("2"),
        "2",
    ),
    (
        "EnergieStV § 111 Abs. 1 Nr. 17",
        "energiestv",
        "§ 111",
        Some("1"),
        "17",
    ),
    (
        "BörsG § 50 Abs. 2 Nr. 22",
        "b_rsg_2007",
        "§ 50",
        Some("2"),
        "22",
    ),
];

pub fn ist_referenzfall(b: &Befund) -> Option<&'static str> {
    let q = &b.verweis.quelle;
    REFERENZFAELLE.iter().find_map(|(name, slug, e, a, n)| {
        (q.gii_slug == *slug
            && q.einheit == *e
            && q.pfad.absatz.as_deref() == *a
            && q.pfad.nummer.as_deref() == Some(*n))
        .then_some(*name)
    })
}

/// Full Phase-1B scan over a loaded corpus (no certificates; see `lean_gen`).
pub fn scan(k: &Korpus, dauer: &mut BTreeMap<String, u128>) -> ScanBericht {
    let t = Instant::now();
    let teile: Vec<DokErgebnis> = k
        .dokumente
        .par_iter()
        .map(|d| pruefe_dokument(k, d))
        .collect();
    dauer.insert("pruefung_parallel".into(), t.elapsed().as_millis());

    let t = Instant::now();
    let mut stat = Statistik::default();
    let mut befunde = Vec::new();
    let mut rueck: HashMap<(String, String), Vec<RueckRef>> = HashMap::new();
    for teil in teile {
        stat.add(&teil.stat);
        befunde.extend(teil.befunde);
        for (z, e, r) in teil.rueck {
            rueck.entry((z, e)).or_default().push(r);
        }
    }
    befunde.sort_by(|a, b| (a.kategorie, &a.id).cmp(&(b.kategorie, &b.id)));
    befunde.dedup_by(|a, b| a.id == b.id);

    let goldlabels: Vec<GoldLabel> = k
        .dokumente
        .iter()
        .flat_map(|d| d.goldlabels.iter().cloned())
        .collect();
    for b in befunde.iter_mut() {
        let Some(zslug) = b.verweis.ziel_slug.clone() else {
            continue;
        };
        let eigene = b.verweis.quelle.anzeige();
        if let Some(refs) = rueck.get(&(zslug.clone(), b.verweis.ziel_einheit.clone())) {
            b.rueckwaerts = refs
                .iter()
                .filter(|r| r.quelle != eigene)
                .take(25)
                .map(|r| {
                    format!(
                        "{}{} → {}{} ({:?})",
                        r.quelle, "", b.verweis.ziel_einheit, r.ziel_pfad, r.funktion
                    )
                })
                .collect();
        }
        b.goldlabel_bezug = goldlabels
            .iter()
            .filter(|g| g.gii_slug == zslug)
            .filter(|g| {
                g.betroffene_stelle
                    .as_deref()
                    .is_some_and(|s| erwaehnt(s, &b.verweis.ziel_einheit))
                    || erwaehnt(&g.zitat, &b.verweis.ziel_einheit)
            })
            .take(5)
            .map(|g| g.zitat.chars().take(300).collect())
            .collect();
    }

    let referenzfaelle = REFERENZFAELLE
        .iter()
        .map(|(name, slug, ..)| {
            let ids: Vec<String> = befunde
                .iter()
                .filter(|b| ist_referenzfall(b) == Some(*name))
                .map(|b| b.id.clone())
                .collect();
            Referenzfall {
                fall: name.to_string(),
                erwartet: if k.get(slug).is_some() {
                    "gebrochene Bezugsnorm".into()
                } else {
                    format!("{slug} nicht im Korpus")
                },
                gefunden: !ids.is_empty(),
                befund_ids: ids,
            }
        })
        .collect();

    let mut nach_kat: BTreeMap<String, usize> = BTreeMap::new();
    for b in &befunde {
        *nach_kat.entry(format!("{:?}", b.kategorie)).or_default() += 1;
    }
    let mut nach_grund: BTreeMap<String, usize> = BTreeMap::new();
    let mut nach_ort: BTreeMap<String, usize> = BTreeMap::new();
    for g in &goldlabels {
        *nach_grund.entry(g.grund.clone()).or_default() += 1;
        *nach_ort.entry(format!("{:?}", g.ort)).or_default() += 1;
    }
    let mut meist: Vec<(String, usize)> = rueck
        .iter()
        .map(|((z, e), v)| {
            let name = k
                .get(z)
                .map(|d| d.jurabk.clone())
                .unwrap_or_else(|| z.clone());
            (format!("{e} {name}"), v.len())
        })
        .collect();
    meist.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    meist.truncate(25);

    let korpus = KorpusInfo {
        dokumente: k.dokumente.len(),
        vollstaendig: k.dokumente.iter().filter(|d| d.vollstaendig).count(),
        unvollstaendig: k
            .dokumente
            .iter()
            .filter(|d| !d.vollstaendig)
            .map(|d| {
                (
                    d.gii_slug.clone(),
                    d.unvollstaendig_grund.clone().unwrap_or_default(),
                )
            })
            .collect(),
        einheiten: k.dokumente.iter().map(|d| d.einheiten.len()).sum(),
        bytes: k.dokumente.iter().map(|d| d.source_bytes).sum(),
        toc_eintraege: k.toc_eintraege,
        registry_namen: k.registry.namen.len(),
        registry_kuerzel: k.registry.kuerzel.len(),
    };
    dauer.insert("aggregation".into(), t.elapsed().as_millis());
    ScanBericht {
        werkzeug: format!("leanrecht {}", env!("CARGO_PKG_VERSION")),
        korpus,
        befunde_nach_kategorie: nach_kat,
        referenzfaelle,
        goldlabels: GoldlabelInfo {
            anzahl: goldlabels.len(),
            dokumente: {
                let mut s: Vec<&str> = goldlabels.iter().map(|g| g.gii_slug.as_str()).collect();
                s.dedup();
                s.len()
            },
            nach_grund,
            nach_ort,
            eintraege: goldlabels,
        },
        rueckwaertsindex: RueckwaertsInfo {
            verweise_aufgeloest: stat.verweise_aufgeloest,
            ziele: rueck.len(),
            meistzitiert: meist,
        },
        statistik: stat,
        befunde,
        zertifikate: Vec::new(),
        dauer_ms: dauer.clone(),
    }
}

/// Reloads one document by slug (used by tests and the anchor check).
pub fn korpus_aus_slugs(data_dir: &Path, slugs: &[&str]) -> Result<Korpus> {
    let mut docs = Vec::new();
    for s in slugs {
        docs.push(gii::load_slug(data_dir, s)?);
    }
    let toc = std::fs::read_to_string(data_dir.join("gii-toc.xml")).ok();
    Ok(Korpus::neu(docs, toc.as_deref()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gii::parse_bytes;

    fn doc(doknr: &str, jurabk: &str, langue: &str, norms: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8" ?><dokumente builddate="1" doknr="{doknr}"><norm doknr="{doknr}"><metadaten><jurabk>{jurabk}</jurabk><amtabk>{jurabk}</amtabk><langue>{langue}</langue></metadaten></norm>{norms}</dokumente>"#
        )
    }

    fn norm(enbez: &str, titel: &str, content: &str) -> String {
        format!(
            r#"<norm doknr="x"><metadaten><jurabk>J</jurabk><enbez>{enbez}</enbez><titel format="XML">{titel}</titel></metadaten><textdaten><text format="XML"><Content>{content}</Content></text><fussnoten/></textdaten></norm>"#
        )
    }

    fn dl(items: &[(&str, &str)]) -> String {
        let mut s = String::from(r#"<DL Type="arabic">"#);
        for (l, t) in items {
            s.push_str(&format!("<DT>{l}</DT><DD><LA>{t}</LA></DD>"));
        }
        s.push_str("</DL>");
        s
    }

    fn korpus() -> Korpus {
        let gesetz = doc(
            "BJNRG",
            "TestG",
            "Testgesetz",
            &[
                norm("§ 5", "Ermächtigung", "<P>Das Ministerium wird ermächtigt.</P>"),
                norm("§ 6", "(weggefallen)", "<P>-</P>"),
                norm(
                    "§ 20",
                    "Bußgeldvorschriften",
                    &format!(
                        "<P>(1) Ordnungswidrig handelt, wer vorsätzlich {}</P><P>(2) Die Ordnungswidrigkeit kann geahndet werden.</P>",
                        dl(&[
                            ("1.", "entgegen § 6 Absatz 1 etwas tut,"),
                            ("2.", "einer Rechtsverordnung nach § 5 zuwiderhandelt, soweit die Rechtsverordnung für einen bestimmten Tatbestand auf diese Bußgeldvorschrift verweist,"),
                            ("3.", "(weggefallen)"),
                            ("4.", "eine Anzeige nicht erstattet."),
                        ])
                    ),
                ),
            ]
            .concat(),
        );
        let vo = doc(
            "BJNRV",
            "TestV",
            "Testverordnung",
            &[
                norm("Eingangsformel", "", "<P>Auf Grund des § 5 des Testgesetzes verordnet das Ministerium:</P>"),
                norm("§ 1", "Pflicht", "<P>(1) a</P><P>(2) b</P>"),
                norm("§ 2", "(weggefallen)", "<P>-</P>"),
                norm(
                    "§ 9",
                    "Ordnungswidrigkeiten",
                    &format!(
                        "<P>(1) Ordnungswidrig im Sinne des § 20 Absatz 1 Nummer 2 des Testgesetzes handelt, wer vorsätzlich {}</P><P>(2) Ordnungswidrig im Sinne des § 20 Absatz 1 Nummer 3 des Testgesetzes handelt, wer entgegen § 1 Absatz 1 etwas tut.</P><P>(3) Ordnungswidrig im Sinne des § 20 Absatz 1 Nummer 4 des Testgesetzes handelt, wer entgegen § 1 Absatz 2 etwas tut.</P>",
                        dl(&[
                            ("1.", "entgegen § 1 Absatz 1 etwas tut,"),
                            ("2.", "entgegen § 2 Satz 1 etwas unterlässt,"),
                            ("3.", "entgegen § 1 Absatz 3 etwas unterlässt."),
                        ])
                    ),
                ),
            ]
            .concat(),
        );
        let docs = vec![
            parse_bytes(gesetz.as_bytes(), "testg", "g.xml"),
            parse_bytes(vo.as_bytes(), "testv", "v.xml"),
        ];
        Korpus::neu(docs, None)
    }

    #[test]
    fn detects_intra_and_cross_statute_chain_defects() {
        let k = korpus();
        let mut d = BTreeMap::new();
        let r = scan(&k, &mut d);
        let ids: Vec<String> = r
            .befunde
            .iter()
            .map(|b| format!("{:?} {}", b.kategorie, b.titel))
            .collect();
        let has = |kat: Kategorie, q: &str, z: &str| {
            r.befunde.iter().any(|b| {
                b.kategorie == kat && b.verweis.quelle.anzeige() == q && b.verweis.ziel_einheit == z
            })
        };
        // Gesetz: § 20 Abs. 1 Nr. 1 → § 6 weggefallen (intra).
        assert!(
            has(
                Kategorie::IntraBezugsnormGebrochen,
                "TestG § 20 Abs. 1 Nr. 1",
                "§ 6"
            ),
            "{ids:#?}"
        );
        // VO: Nr. 2 → § 2 weggefallen; Nr. 3 → § 1 Abs. 3 fehlt.
        assert!(
            has(
                Kategorie::IntraBezugsnormGebrochen,
                "TestV § 9 Abs. 1 Nr. 2",
                "§ 2"
            ),
            "{ids:#?}"
        );
        assert!(
            has(
                Kategorie::IntraBezugsnormGebrochen,
                "TestV § 9 Abs. 1 Nr. 3",
                "§ 1"
            ),
            "{ids:#?}"
        );
        // Cross-statute: Abs. 2 → Gesetz § 20 Abs. 1 Nr. 3 weggefallen.
        assert!(
            has(
                Kategorie::KetteRueckverweisGebrochen,
                "TestV § 9 Abs. 2",
                "§ 20"
            ),
            "{ids:#?}"
        );
        // Cross-statute: Abs. 3 → Nr. 4 exists but has no Rückverweisungsklausel.
        assert!(
            has(Kategorie::KetteKlauselFehlt, "TestV § 9 Abs. 3", "§ 20"),
            "{ids:#?}"
        );
        // Intact chain (Abs. 1 → Nr. 2 with clause) is not reported as chain defect.
        assert!(!r.befunde.iter().any(|b| matches!(
            b.kategorie,
            Kategorie::KetteRueckverweisGebrochen | Kategorie::KetteKlauselFehlt
        ) && b.verweis.quelle.anzeige() == "TestV § 9 Abs. 1"));
        assert_eq!(r.statistik.ketten, 3);
        assert_eq!(r.statistik.ketten_status.get("intakt"), Some(&1));
        // The Bezugsnorm finding carries the chain context.
        let b = r
            .befunde
            .iter()
            .find(|b| b.verweis.quelle.anzeige() == "TestV § 9 Abs. 1 Nr. 2")
            .unwrap();
        let kette = b.kette.as_ref().unwrap();
        assert_eq!(kette.gesetz_slug, "testg");
        assert_eq!(
            kette.status,
            KettenStatus::BezugsnormGebrochen(PruefStatus::ZielAufgehoben)
        );
        assert_eq!(kette.ermaechtigungen_eingangsformel, vec!["§ 5"]);
        assert_eq!(kette.ermaechtigungen_klausel, vec!["§ 5"]);
        // Reverse index: § 1 of the VO is cited by the catalogue.
        assert!(r.rueckwaertsindex.ziele > 0);
    }

    #[test]
    fn catalogue_detection() {
        assert_eq!(
            katalog_art("Ordnungswidrig handelt, wer vorsätzlich").map(|x| x.0),
            Some(SanktionsArt::Bussgeld)
        );
        assert_eq!(
            katalog_art("Nach § 48 Absatz 1 Nummer 2 des Weingesetzes wird bestraft, wer")
                .map(|x| x.0),
            Some(SanktionsArt::Straf)
        );
        assert_eq!(
            katalog_art("Die Ordnungswidrigkeit kann mit einer Geldbuße geahndet werden."),
            None
        );
        assert_eq!(
            katalog_art("Wer vorsätzlich entgegen § 3 etwas tut, wird mit Freiheitsstrafe bis zu einem Jahr bestraft.").map(|x| x.0),
            Some(SanktionsArt::Straf)
        );
        assert_eq!(ohne_hinweise("a (+++ § 3: x +++) b"), "a  b");
        // Exemptions are not penal catalogues.
        assert_eq!(
            katalog_art(
                "Wer eine Erklärung abgibt, wird nicht nach den §§ 370, 370a der Abgabenordnung bestraft, soweit er zahlt."
            ),
            None
        );
    }

    #[test]
    fn ambiguous_attribution_and_clause_on_sibling_anchor() {
        let bgb = doc(
            "BJNRB",
            "BGB",
            "Bürgerliches Gesetzbuch",
            &[
                norm("§ 651t", "Rückbeförderung", "<P>Text.</P>"),
                norm("§ 651u", "x", "<P>Text.</P>"),
            ]
            .concat(),
        );
        let gewo = doc(
            "BJNRW",
            "GewO",
            "Gewerbeordnung",
            &[
                norm("§ 1", "x", "<P>Text.</P>"),
                norm(
                    "§ 147b",
                    "Pauschalreisen",
                    &format!(
                        "<P>(1) Ordnungswidrig handelt, wer {}</P>",
                        dl(&[
                            ("1.", "entgegen § 651t Nummer 1, auch in Verbindung mit § 651u Absatz 1 Satz 1, oder"),
                            ("2.", "entgegen § 651t Nummer 2, auch in Verbindung mit § 651u Absatz 1 Satz 1, des Bürgerlichen Gesetzbuchs eine Zahlung annimmt."),
                        ])
                    ),
                ),
            ]
            .concat(),
        );
        let mut docs = vec![
            parse_bytes(bgb.as_bytes(), "bgb", "b.xml"),
            parse_bytes(gewo.as_bytes(), "gewo", "w.xml"),
        ];
        let k0 = korpus();
        docs.extend(k0.dokumente.iter().cloned());
        let vo = doc(
            "BJNRV2",
            "TestV2",
            "Zweite Testverordnung",
            &[
                norm("§ 1", "Pflicht", "<P>Text.</P>"),
                norm(
                    "§ 3",
                    "Ordnungswidrigkeiten",
                    "<P>Ordnungswidrig im Sinne des § 20 Absatz 1 Nummer 2, Absatz 2 des Testgesetzes handelt, wer entgegen § 1 etwas tut.</P>",
                ),
            ]
            .concat(),
        );
        docs.push(parse_bytes(vo.as_bytes(), "testv2", "v2.xml"));
        let k = Korpus::neu(docs, None);
        let r = scan(&k, &mut BTreeMap::new());
        let ids: Vec<String> = r
            .befunde
            .iter()
            .map(|b| format!("{:?} {}", b.kategorie, b.titel))
            .collect();
        assert!(
            !r.befunde
                .iter()
                .any(|b| b.verweis.quelle.gii_slug == "gewo"),
            "{ids:#?}"
        );
        assert!(r.statistik.unterdrueckt_mehrdeutig >= 1);
        // Abs. 2 of the Gesetz carries no clause, but its sibling anchor Nr. 2 does.
        assert!(
            !r.befunde
                .iter()
                .any(|b| b.kategorie == Kategorie::KetteKlauselFehlt
                    && b.verweis.quelle.gii_slug == "testv2"),
            "{ids:#?}"
        );
        assert!(r.statistik.klausel_anderswo >= 1);
    }

    #[test]
    fn only_sanction_linked_citations_are_anchors() {
        let k = korpus();
        let reg = &k.registry;
        let anker = |text: &str| -> Vec<String> {
            let idx = parse_bytes(
                doc(
                    "BJNRX",
                    "TestX",
                    "Drittes Testgesetz",
                    &norm("§ 3", "Bußgeld", &format!("<P>{text}</P>")),
                )
                .as_bytes(),
                "testx",
                "x.xml",
            );
            sanktionsabsaetze(&idx, reg)
                .into_iter()
                .flat_map(|sa| sa.anker)
                .map(|a| format!("{}{}", a.ziel_einheit, a.ziel_pfad.anzeige()))
                .collect()
        };
        // Genuine Rückverweisungen.
        assert_eq!(
            anker(
                "Ordnungswidrig im Sinne des § 20 Absatz 1 Nummer 2 des Testgesetzes handelt, wer entgegen § 1 etwas tut."
            ),
            vec!["§ 20 Abs. 1 Nr. 2"]
        );
        assert_eq!(
            anker(
                "Ordnungswidrig im Sinne des § 20 Absatz 1 Nummer 2 des Testgesetzes oder im Sinne des § 20 Absatz 1 Nummer 4 des Testgesetzes handelt, wer entgegen § 1 etwas tut."
            ),
            vec!["§ 20 Abs. 1 Nr. 2", "§ 20 Abs. 1 Nr. 4"]
        );
        assert_eq!(
            anker(
                "Nach § 20 Absatz 1 Nummer 2 des Testgesetzes wird bestraft, wer entgegen § 1 etwas tut."
            ),
            vec!["§ 20 Abs. 1 Nr. 2"]
        );
        // Definitional "im Sinne" (HGB § 340n → KWG § 53) is no anchor.
        assert!(anker("Ordnungswidrig handelt, wer als Geschäftsleiter im Sinne des § 5 des Testgesetzes einer Vorschrift zuwiderhandelt.").is_empty());
        // A citation in another sentence of the paragraph (EinigVtr Anlage II → VAG § 56).
        assert!(anker("Die §§ 5, 20 Abs. 1 des Testgesetzes sind nicht anzuwenden. Ordnungswidrig handelt, wer eine Bilanz nicht aufstellt.").is_empty());
        assert!(anker("(1) Ordnungswidrig handelt, wer eine Bilanz nicht aufstellt. (2) § 20 des Testgesetzes ist auch anzuwenden auf Prüfer.").is_empty());
        // "Nach § X" at a sentence start without a sanction in that sentence.
        assert!(anker("Nach § 5 des Testgesetzes ist zu verfahren. Ordnungswidrig handelt, wer eine Bilanz nicht aufstellt.").is_empty());
    }

    fn index(slug: &str, jurabk: &str, langue: &str, norms: &str) -> NormIndex {
        parse_bytes(
            doc("BJNRX", jurabk, langue, norms).as_bytes(),
            slug,
            "x.xml",
        )
    }

    fn roh_extern(einheit: &str) -> RohVerweis {
        let mut r = extrahiere("entgegen § 1 handelt", None, "q").remove(0);
        r.einheit = einheit.into();
        r.ziel_ebene = ZielEbene::ExternBund;
        r.ziel_slug = Some("binschstro_2012".into());
        r.zeitbindung = Zeitbindung::Dynamisch;
        r
    }

    #[test]
    fn deviation_ordinance_binds_annexed_versions_statically() {
        let normen = [
            norm(
                "§ 6",
                "Ordnungswidrigkeiten",
                "<P>(1) Ordnungswidrig handelt, wer entgegen § 1.28 fährt.</P>",
            ),
            norm(
                "Anhang",
                "Abweichende Vorschriften",
                "<P>II.2 § 1.28 erhält folgende Fassung: …</P>",
            ),
        ]
        .concat();
        let abwv = index(
            "abwv",
            "TestAbwV",
            "Verordnung über Abweichungen von der Binnenschifffahrtsstraßen-Ordnung",
            &normen,
        );
        assert!(ist_abweichungsverordnung(&abwv));
        assert_eq!(
            fassung_der_quelle(&abwv, "§ 6", &roh_extern("§ 1.28")),
            Some(Zeitbindung::Statisch(
                "Fassung nach Anhang der TestAbwV".into()
            ))
        );
        // The annex does not touch § 3.14: the citation stays dynamic.
        assert_eq!(
            fassung_der_quelle(&abwv, "§ 6", &roh_extern("§ 3.14")),
            None
        );
        let mut intern = roh_extern("§ 1.28");
        intern.ziel_ebene = ZielEbene::Intern;
        assert_eq!(fassung_der_quelle(&abwv, "§ 6", &intern), None);
        // Same text in an ordinary ordinance: no static binding.
        let vo = index("tv", "TestV", "Testverordnung", &normen);
        assert!(!ist_abweichungsverordnung(&vo));
        assert_eq!(fassung_der_quelle(&vo, "§ 6", &roh_extern("§ 1.28")), None);
    }

    #[test]
    fn unification_treaty_annexes_are_bound_to_1990() {
        let ev = index(
            "einigvtr",
            "EinigVtr",
            "Einigungsvertrag",
            &norm("Art 8", "", "<P>x</P>"),
        );
        let roh = roh_extern("§ 249");
        for anlage in [
            "Anlage I Kapitel III Sachgebiet D Abschnitt III",
            "Anlage II Kapitel IV",
        ] {
            assert_eq!(
                fassung_der_quelle(&ev, anlage, &roh),
                Some(Zeitbindung::Statisch("1990".into())),
                "{anlage}"
            );
        }
        assert_eq!(fassung_der_quelle(&ev, "Art 8", &roh), None);
        let mut statisch = roh.clone();
        statisch.zeitbindung = Zeitbindung::Statisch("in der Fassung vom 1.1.1980".into());
        assert_eq!(fassung_der_quelle(&ev, "Anlage I", &statisch), None);
    }

    fn norm_mit_fussnote(enbez: &str, titel: &str, content: &str, fussnote: &str) -> String {
        norm(enbez, titel, content).replace(
            "<fussnoten/>",
            &format!("<fussnoten><Content><P>{fussnote}</P></Content></fussnoten>"),
        )
    }

    #[test]
    fn italic_obsolete_footnote_is_a_publisher_note_only_for_the_italic_run() {
        let gesetz = doc(
            "BJNRG",
            "TestG",
            "Testgesetz",
            &[
                norm("§ 5", "Ermächtigung", "<P>Das Ministerium wird ermächtigt.</P>"),
                norm(
                    "§ 20",
                    "Bußgeldvorschriften",
                    &format!(
                        "<P>(1) Ordnungswidrig handelt, wer {}</P>",
                        dl(&[(
                            "1.",
                            "einer Rechtsverordnung nach § 5 zuwiderhandelt, soweit die Rechtsverordnung für einen bestimmten Tatbestand auf diese Bußgeldvorschrift verweist."
                        )])
                    ),
                ),
            ]
            .concat(),
        );
        let vo = doc(
            "BJNRV",
            "TestKV",
            "Testkursivverordnung",
            &[
                norm("Eingangsformel", "", "<P>Auf Grund des § 5 des Testgesetzes verordnet das Ministerium:</P>"),
                norm("§ 2", "Pflicht", "<P>a</P>"),
                norm_mit_fussnote(
                    "§ 7",
                    "Ordnungswidrigkeiten",
                    &format!(
                        "<P>Ordnungswidrig im Sinne des § 20 Absatz 1 Nummer 1 des Testgesetzes handelt, wer vorsätzlich {}</P>",
                        dl(&[
                            ("1.", "entgegen § 2 <I>oder § 8</I> etwas unterlässt,"),
                            ("2.", "entgegen § 8 Absatz 2 etwas tut."),
                        ])
                    ),
                    "§ 7 Nr. 1 Kursivdruck: Gegenstandslos",
                ),
                norm("§ 8", "(weggefallen)", "<P>-</P>"),
            ]
            .concat(),
        );
        let k = Korpus::neu(
            vec![
                parse_bytes(gesetz.as_bytes(), "testg", "g.xml"),
                parse_bytes(vo.as_bytes(), "testkv", "v.xml"),
            ],
            None,
        );
        assert_eq!(
            k.dokumente[1]
                .einheiten
                .iter()
                .find(|e| e.enbez == "§ 7")
                .unwrap()
                .kursiv,
            ["oder § 8"]
        );
        let r = scan(&k, &mut BTreeMap::new());
        let gb = |nr: &str| {
            r.befunde
                .iter()
                .find(|b| {
                    b.verweis.quelle.gii_slug == "testkv"
                        && b.verweis.quelle.pfad.nummer.as_deref() == Some(nr)
                        && b.verweis.ziel_einheit == "§ 8"
                })
                .map(|b| b.gegenbeleg.clone())
        };
        let titel: Vec<&str> = r.befunde.iter().map(|b| b.titel.as_str()).collect();
        match gb("1") {
            Some(Gegenbeleg::HerausgeberHinweis(t)) => {
                assert!(t.starts_with("Kursivdruck „oder § 8“"), "{t}");
                assert!(t.contains("Gegenstandslos"), "{t}");
            }
            g => panic!("Nr. 1: {g:?} {titel:#?}"),
        }
        // Nr. 2 cites § 8 outside the italic run: still a plain finding.
        assert_eq!(gb("2"), Some(Gegenbeleg::Keiner), "{titel:#?}");
    }

    #[test]
    fn curated_gii_data_errors_are_well_formed() {
        assert!(!GII_DATENFEHLER.is_empty());
        for f in GII_DATENFEHLER.iter() {
            assert!(f.beleg_url.starts_with("https://"), "{}", f.beleg_url);
            assert_eq!(f.source_sha256.len(), 64);
            assert!(!f.befund.is_empty() && !f.geprueft.is_empty());
        }
        assert!(GII_DATENFEHLER.iter().any(|f| f.gii_slug == "tspv_2013"
            && f.einheit == "§ 14"
            && f.absatz.as_deref() == Some("5")));
    }
}
