//! Domain model. Every decision function here mirrors `lean/LeanRecht/Kernel.lean` one to one,
//! so a Rust verdict can be re-proved in Lean by `decide`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ZielEbene {
    Intern,
    ExternBund,
    Eu,
    Land,
    Unbekannt,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Zeitbindung {
    Statisch(String),
    Dynamisch,
    Unbekannt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VerweisFunktion {
    BlankettBussgeld,
    BlankettStraf,
    Rueckverweisung,
    Rechtsgrund,
    Rechtsfolge,
    EntsprechendeAnwendung,
    Sonstig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EinheitStatus {
    Aktiv,
    Weggefallen,
    Unbekannt,
}

/// Four-valued verdict. There is deliberately no binary "active".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PruefStatus {
    ZielVorhanden,
    ZielAufgehoben,
    ZielFehltInVollstaendigemDokument,
    DatenlageOffen,
}

impl PruefStatus {
    pub fn ist_bruch(self) -> bool {
        matches!(
            self,
            Self::ZielAufgehoben | Self::ZielFehltInVollstaendigemDokument
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Gegenbeleg {
    Keiner,
    HerausgeberHinweis(String),
    Entsprechungsklausel(String),
    Fortgeltungsanordnung(String),
    Uebergangsvorschrift(String),
}

/// Path below the unit. `satz_heuristik` is recorded but never checked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Pfad {
    pub absatz: Option<String>,
    pub satz_heuristik: Option<String>,
    pub nummer: Option<String>,
    pub buchstabe: Option<String>,
}

impl Pfad {
    pub fn anzeige(&self) -> String {
        let mut s = String::new();
        if let Some(a) = &self.absatz {
            s.push_str(&format!(" Abs. {a}"));
        }
        if let Some(x) = &self.satz_heuristik {
            s.push_str(&format!(" Satz {x}"));
        }
        if let Some(n) = &self.nummer {
            s.push_str(&format!(" Nr. {n}"));
        }
        if let Some(b) = &self.buchstabe {
            s.push_str(&format!(" Buchst. {b}"));
        }
        s
    }
}

/// Versioned location: work id, concrete version, structural path, byte span in the raw file.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NormOrt {
    pub bjnr_doknr: String,
    pub gii_slug: String,
    pub eli: Option<String>,
    pub jurabk: String,
    pub fassung_stand: String,
    pub source_sha256: String,
    pub einheit: String,
    pub pfad: Pfad,
    pub byte_span: (usize, usize),
}

impl NormOrt {
    pub fn anzeige(&self) -> String {
        format!("{} {}{}", self.jurabk, self.einheit, self.pfad.anzeige())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verweis {
    pub quelle: NormOrt,
    /// Exact quote of the citing text (the smallest structural unit containing the citation).
    pub zitat: String,
    /// The citation itself as written.
    pub fundtext: String,
    /// Resolved target law; `None` when the designation could not be resolved.
    pub ziel_slug: Option<String>,
    /// Designation as written ("des Waffengesetzes", "AO", ...); `None` = implicit (same law).
    pub ziel_bezeichnung: Option<String>,
    pub ziel_einheit: String,
    pub ziel_pfad: Pfad,
    pub ziel_ebene: ZielEbene,
    pub zeitbindung: Zeitbindung,
    pub funktion: VerweisFunktion,
    /// Introduced by "entgegen" (the referenced norm is the conduct rule of a blanket offence).
    pub entgegen: bool,
    /// Designation taken over from a later unit of the same chain.
    #[serde(default)]
    pub bezeichnung_uebertragen: bool,
}

impl Verweis {
    pub fn ziel_anzeige(&self) -> String {
        let gesetz = self
            .ziel_bezeichnung
            .clone()
            .unwrap_or_else(|| self.ziel_slug.clone().unwrap_or_default());
        format!(
            "{}{} {}",
            self.ziel_einheit,
            self.ziel_pfad.anzeige(),
            gesetz
        )
        .trim()
        .to_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SanktionsArt {
    Bussgeld,
    Straf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Buchstabe {
    pub label: String,
    pub status: EinheitStatus,
    pub text: String,
    pub byte_span: (usize, usize),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nummer {
    pub label: String,
    pub status: EinheitStatus,
    /// Full text including nested letters.
    pub text: String,
    /// Text without nested letter lists (where this level's own citations live).
    pub eigentext: String,
    pub byte_span: (usize, usize),
    pub buchstaben: Vec<Buchstabe>,
    pub rueckverweisungsklausel: Option<SanktionsArt>,
    /// Index of the top-level list inside the paragraph (0 = first list).
    pub liste: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Absatz {
    /// `""` = the uncounted paragraph of a unit without paragraph numbers.
    pub label: String,
    pub status: EinheitStatus,
    pub text: String,
    /// Text without nested number lists (intro and trailing sentences).
    pub eigentext: String,
    pub byte_span: (usize, usize),
    pub nummern: Vec<Nummer>,
    pub rueckverweisungsklausel: Option<SanktionsArt>,
    /// Text right before each top-level list ("… folgende Vorschriften des LFGB:").
    pub listen_einleitungen: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormEinheit {
    /// Canonical designation ("§ 34", "§ 12a", "Art. 80", "Anlage 1").
    pub enbez: String,
    /// As written in the XML.
    pub enbez_roh: String,
    pub doknr: String,
    pub titel: Option<String>,
    pub status: EinheitStatus,
    /// Paragraph labels in order ("" for an uncounted paragraph).
    pub absaetze: Vec<String>,
    /// Flat number labels qualified by paragraph, e.g. "1/23" or "/11".
    pub nummern: Vec<String>,
    pub gliederung: Vec<Absatz>,
    pub gliederung_bekannt: bool,
    pub text: String,
    pub fussnoten: String,
    /// Text of every italic (`<I>`) run in the content, in document order. GII prints words
    /// that a footnote declares obsolete ("Kursivdruck: Gegenstandslos") in italics.
    #[serde(default)]
    pub kursiv: Vec<String>,
    pub byte_span: (usize, usize),
    /// Created by expanding a range entry such as "§§ 16a bis 16c (weggefallen)".
    pub aus_bereich: Option<String>,
}

/// A repealed range whose members cannot all be enumerated ("§§ 59a bis 61").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bereich {
    pub praefix: String,
    pub von: (u32, String),
    pub bis: (u32, String),
    pub roh: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GoldLabelOrt {
    Standkommentar,
    Fussnote,
    TextHinweis,
}

/// GII editor note "nicht ausführbar" — the gold label for amendment-command failures.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoldLabel {
    pub gii_slug: String,
    pub bjnr_doknr: String,
    pub jurabk: String,
    pub ort: GoldLabelOrt,
    pub einheit: Option<String>,
    pub betroffene_stelle: Option<String>,
    pub aenderungsbefehl: Option<String>,
    pub grund: String,
    pub zitat: String,
    pub byte_span: (usize, usize),
    pub source_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormIndex {
    pub bjnr_doknr: String,
    pub gii_slug: String,
    pub source_path: String,
    pub source_sha256: String,
    pub source_bytes: usize,
    pub builddate: String,
    pub jurabk: String,
    pub amtabk: Option<String>,
    pub kurzue: Option<String>,
    pub langue: Option<String>,
    pub ausfertigung_datum: Option<String>,
    /// "Zuletzt geändert durch ..." (standtyp Stand/Neuf), else builddate.
    pub fassung_stand: String,
    pub standangaben: Vec<(String, String)>,
    pub vollstaendig: bool,
    pub unvollstaendig_grund: Option<String>,
    pub einheiten: Vec<NormEinheit>,
    pub bereiche: Vec<Bereich>,
    pub goldlabels: Vec<GoldLabel>,
}

impl NormIndex {
    pub fn ist_verordnung(&self) -> bool {
        let name = format!(
            "{} {} {}",
            self.jurabk,
            self.kurzue.as_deref().unwrap_or(""),
            self.langue.as_deref().unwrap_or("")
        );
        self.jurabk.ends_with('V')
            || self.jurabk.contains("V ")
            || name.contains("Verordnung")
            || name.contains("verordnung")
    }

    /// Lookup mirroring `findeEinheit`: first entry with this designation; members of
    /// non-enumerable repealed ranges are materialised as repealed entries.
    pub fn finde_einheit(&self, enbez: &str) -> Option<EinheitRef<'_>> {
        if let Some(e) = self.einheiten.iter().find(|e| e.enbez == enbez) {
            return Some(EinheitRef::Eintrag(e));
        }
        self.bereich_fuer(enbez).map(EinheitRef::Bereich)
    }

    pub fn bereich_fuer(&self, enbez: &str) -> Option<&Bereich> {
        let (praefix, key) = split_enbez(enbez)?;
        self.bereiche
            .iter()
            .find(|b| b.praefix == praefix && b.von <= key && key <= b.bis)
    }

    pub fn einheit(&self, enbez: &str) -> Option<&NormEinheit> {
        self.einheiten.iter().find(|e| e.enbez == enbez)
    }

    pub fn hat_praefix(&self, praefix: &str) -> bool {
        self.einheiten.iter().any(|e| e.enbez.starts_with(praefix))
    }

    pub fn ort(&self, einheit: &str, pfad: Pfad, byte_span: (usize, usize)) -> NormOrt {
        NormOrt {
            bjnr_doknr: self.bjnr_doknr.clone(),
            gii_slug: self.gii_slug.clone(),
            eli: None,
            jurabk: self.jurabk.clone(),
            fassung_stand: self.fassung_stand.clone(),
            source_sha256: self.source_sha256.clone(),
            einheit: einheit.to_string(),
            pfad,
            byte_span,
        }
    }
}

pub enum EinheitRef<'a> {
    Eintrag(&'a NormEinheit),
    Bereich(&'a Bereich),
}

/// Splits "§ 59a" into ("§", (59, "a")). Used for range membership.
pub fn split_enbez(enbez: &str) -> Option<(String, (u32, String))> {
    let (praefix, rest) = enbez.split_once(' ')?;
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    let suffix: String = rest[digits.len()..].to_string();
    if !suffix.chars().all(|c| c.is_ascii_lowercase()) {
        return None;
    }
    Some((praefix.to_string(), (digits.parse().ok()?, suffix)))
}

// ---------------------------------------------------------------------------------------------
// Decision functions (mirror of Kernel.lean)
// ---------------------------------------------------------------------------------------------

fn status_zu_pruef(s: EinheitStatus) -> Option<PruefStatus> {
    match s {
        EinheitStatus::Aktiv => None,
        EinheitStatus::Weggefallen => Some(PruefStatus::ZielAufgehoben),
        EinheitStatus::Unbekannt => Some(PruefStatus::DatenlageOffen),
    }
}

fn pruefe_buchstabe(n: &Nummer, b: &Option<String>) -> PruefStatus {
    let Some(l) = b else {
        return PruefStatus::ZielVorhanden;
    };
    if n.buchstaben.is_empty() {
        return PruefStatus::DatenlageOffen;
    }
    match n.buchstaben.iter().find(|x| &x.label == l) {
        None => PruefStatus::ZielFehltInVollstaendigemDokument,
        Some(x) => status_zu_pruef(x.status).unwrap_or(PruefStatus::ZielVorhanden),
    }
}

fn pruefe_nummer(a: &Absatz, p: &Pfad) -> PruefStatus {
    let Some(n) = &p.nummer else {
        return PruefStatus::ZielVorhanden;
    };
    if a.nummern.is_empty() {
        return PruefStatus::DatenlageOffen;
    }
    match a.nummern.iter().find(|x| &x.label == n) {
        None => PruefStatus::ZielFehltInVollstaendigemDokument,
        Some(x) => status_zu_pruef(x.status).unwrap_or_else(|| pruefe_buchstabe(x, &p.buchstabe)),
    }
}

fn pruefe_im_absatz(a: &Absatz, p: &Pfad) -> PruefStatus {
    status_zu_pruef(a.status).unwrap_or_else(|| pruefe_nummer(a, p))
}

fn pruefe_absatz(e: &NormEinheit, p: &Pfad) -> PruefStatus {
    match &p.absatz {
        Some(l) => match e.gliederung.iter().find(|x| &x.label == l) {
            Some(a) => pruefe_im_absatz(a, p),
            // "Absatz 1" of a unit with a single unnumbered paragraph is a redaction signal,
            // not a provable break.
            None => match e.gliederung.as_slice() {
                [a] if a.label.is_empty() && l == "1" => PruefStatus::DatenlageOffen,
                _ => PruefStatus::ZielFehltInVollstaendigemDokument,
            },
        },
        None => {
            if p.nummer.is_none() {
                return PruefStatus::ZielVorhanden;
            }
            match e.gliederung.as_slice() {
                [a] if a.label.is_empty() => pruefe_im_absatz(a, p),
                _ => PruefStatus::DatenlageOffen,
            }
        }
    }
}

/// `pruefePfad`: full path decision. Sentences are never checked.
pub fn pruefe_pfad(idx: &NormIndex, enbez: &str, p: &Pfad) -> PruefStatus {
    if !idx.vollstaendig {
        return PruefStatus::DatenlageOffen;
    }
    match idx.finde_einheit(enbez) {
        None => PruefStatus::ZielFehltInVollstaendigemDokument,
        Some(EinheitRef::Bereich(_)) => PruefStatus::ZielAufgehoben,
        Some(EinheitRef::Eintrag(e)) => match e.status {
            EinheitStatus::Weggefallen => PruefStatus::ZielAufgehoben,
            EinheitStatus::Unbekannt => PruefStatus::DatenlageOffen,
            EinheitStatus::Aktiv => {
                if p.absatz.is_none() && p.nummer.is_none() {
                    PruefStatus::ZielVorhanden
                } else if e.gliederung_bekannt {
                    pruefe_absatz(e, p)
                } else {
                    PruefStatus::DatenlageOffen
                }
            }
        },
    }
}

/// `pruefeVerweisIn`: a concrete reference against the index of the current version.
pub fn pruefe_verweis_in(idx: &NormIndex, v: &Verweis) -> PruefStatus {
    if v.zeitbindung != Zeitbindung::Dynamisch {
        return PruefStatus::DatenlageOffen;
    }
    match v.ziel_ebene {
        ZielEbene::Intern | ZielEbene::ExternBund => {
            if v.ziel_slug.as_deref() == Some(idx.gii_slug.as_str()) {
                pruefe_pfad(idx, &v.ziel_einheit, &v.ziel_pfad)
            } else {
                PruefStatus::DatenlageOffen
            }
        }
        _ => PruefStatus::DatenlageOffen,
    }
}

fn absatz_klausel(a: &Absatz, nummer: &Option<String>) -> Option<SanktionsArt> {
    match nummer {
        None => a
            .rueckverweisungsklausel
            .or_else(|| a.nummern.iter().find_map(|n| n.rueckverweisungsklausel)),
        Some(l) => a.rueckverweisungsklausel.or_else(|| {
            a.nummern
                .iter()
                .find(|x| &x.label == l)
                .and_then(|x| x.rueckverweisungsklausel)
        }),
    }
}

/// `klauselAnZiel`: Rückverweisungsklausel at the target (number, else its paragraph; without
/// a paragraph in the citation any paragraph of the unit).
pub fn klausel_an_ziel(idx: &NormIndex, v: &Verweis) -> Option<SanktionsArt> {
    let e = idx.einheit(&v.ziel_einheit)?;
    match &v.ziel_pfad.absatz {
        Some(l) => {
            let a = e.gliederung.iter().find(|x| &x.label == l)?;
            absatz_klausel(a, &v.ziel_pfad.nummer)
        }
        None => e
            .gliederung
            .iter()
            .find_map(|a| absatz_klausel(a, &v.ziel_pfad.nummer)),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum KettenStatus {
    Intakt,
    BezugsnormGebrochen(PruefStatus),
    RueckverweisGebrochen(PruefStatus),
    KlauselFehlt,
    Offen,
}

/// `pruefeSanktionsKette` once both links are evaluated: `b` = Bezugsnorm, `r` = Rückverweis,
/// `klausel` = `klauselAnZiel` on the Rückverweis target.
pub fn ketten_urteil(b: PruefStatus, r: PruefStatus, klausel: bool) -> KettenStatus {
    if b.ist_bruch() {
        KettenStatus::BezugsnormGebrochen(b)
    } else if r.ist_bruch() {
        KettenStatus::RueckverweisGebrochen(r)
    } else if r == PruefStatus::DatenlageOffen || b == PruefStatus::DatenlageOffen {
        KettenStatus::Offen
    } else if klausel {
        KettenStatus::Intakt
    } else {
        KettenStatus::KlauselFehlt
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gii::parse_bytes;

    const DOC: &str = r#"<?xml version="1.0" encoding="UTF-8" ?><dokumente builddate="1" doknr="BJNRT"><norm doknr="BJNRT"><metadaten><jurabk>T</jurabk></metadaten></norm><norm doknr="a"><metadaten><jurabk>T</jurabk><enbez>§ 1</enbez></metadaten><textdaten><text format="XML"><Content><P>(1) Eins.</P><P>(2) (weggefallen)</P></Content></text></textdaten></norm><norm doknr="b"><metadaten><jurabk>T</jurabk><enbez>§ 2</enbez><titel>(weggefallen)</titel></metadaten></norm><norm doknr="c"><metadaten><jurabk>T</jurabk><enbez>§ 3</enbez></metadaten><textdaten><text format="XML"><Content><P>Nur ein Absatz. Zweiter Satz.</P></Content></text></textdaten></norm></dokumente>"#;

    fn pfad(a: Option<&str>) -> Pfad {
        Pfad {
            absatz: a.map(Into::into),
            ..Pfad::default()
        }
    }

    fn verweis(einheit: &str, p: Pfad, ebene: ZielEbene, zeit: Zeitbindung) -> Verweis {
        Verweis {
            quelle: NormOrt {
                bjnr_doknr: "X".into(),
                gii_slug: "x".into(),
                eli: None,
                jurabk: "X".into(),
                fassung_stand: String::new(),
                source_sha256: String::new(),
                einheit: "§ 9".into(),
                pfad: Pfad::default(),
                byte_span: (0, 0),
            },
            zitat: String::new(),
            fundtext: String::new(),
            ziel_slug: Some("t".into()),
            ziel_bezeichnung: None,
            ziel_einheit: einheit.into(),
            ziel_pfad: p,
            ziel_ebene: ebene,
            zeitbindung: zeit,
            funktion: VerweisFunktion::BlankettBussgeld,
            entgegen: true,
            bezeichnung_uebertragen: false,
        }
    }

    #[test]
    fn four_valued_path_decisions() {
        let idx = parse_bytes(DOC.as_bytes(), "t", "t.xml");
        assert!(idx.vollstaendig);
        use PruefStatus::*;
        assert_eq!(pruefe_pfad(&idx, "§ 1", &pfad(Some("1"))), ZielVorhanden);
        assert_eq!(pruefe_pfad(&idx, "§ 1", &pfad(Some("2"))), ZielAufgehoben);
        assert_eq!(
            pruefe_pfad(&idx, "§ 1", &pfad(Some("3"))),
            ZielFehltInVollstaendigemDokument
        );
        assert_eq!(pruefe_pfad(&idx, "§ 2", &pfad(None)), ZielAufgehoben);
        assert_eq!(
            pruefe_pfad(&idx, "§ 4", &pfad(None)),
            ZielFehltInVollstaendigemDokument
        );
        // A single unnumbered paragraph: "Absatz 2" is a break, "Absatz 1" only a signal.
        assert_eq!(
            pruefe_pfad(&idx, "§ 3", &pfad(Some("2"))),
            ZielFehltInVollstaendigemDokument
        );
        assert_eq!(pruefe_pfad(&idx, "§ 3", &pfad(Some("1"))), DatenlageOffen);
        // Sentences are never checked.
        let satz = Pfad {
            satz_heuristik: Some("7".into()),
            ..Pfad::default()
        };
        assert_eq!(pruefe_pfad(&idx, "§ 3", &satz), ZielVorhanden);
    }

    #[test]
    fn partial_import_and_citation_axes_stay_open() {
        let mut idx = parse_bytes(DOC.as_bytes(), "t", "t.xml");
        let fehlt = verweis(
            "§ 4",
            Pfad::default(),
            ZielEbene::ExternBund,
            Zeitbindung::Dynamisch,
        );
        assert_eq!(
            pruefe_verweis_in(&idx, &fehlt),
            PruefStatus::ZielFehltInVollstaendigemDokument
        );
        // Axis 1: target level.
        for e in [ZielEbene::Eu, ZielEbene::Land, ZielEbene::Unbekannt] {
            let v = verweis("§ 4", Pfad::default(), e, Zeitbindung::Dynamisch);
            assert_eq!(pruefe_verweis_in(&idx, &v), PruefStatus::DatenlageOffen);
        }
        // Axis 2: temporal binding.
        for z in [Zeitbindung::Statisch("1990".into()), Zeitbindung::Unbekannt] {
            let v = verweis("§ 4", Pfad::default(), ZielEbene::ExternBund, z);
            assert_eq!(pruefe_verweis_in(&idx, &v), PruefStatus::DatenlageOffen);
        }
        // Axis 3 (function) never changes the existence verdict.
        let mut v = fehlt.clone();
        v.funktion = VerweisFunktion::Rueckverweisung;
        assert_eq!(
            pruefe_verweis_in(&idx, &v),
            PruefStatus::ZielFehltInVollstaendigemDokument
        );
        // Partial import: nothing is ever claimed missing.
        idx.vollstaendig = false;
        assert_eq!(pruefe_verweis_in(&idx, &fehlt), PruefStatus::DatenlageOffen);
        assert_eq!(
            pruefe_pfad(&idx, "§ 1", &pfad(Some("3"))),
            PruefStatus::DatenlageOffen
        );
    }

    #[test]
    fn chain_verdict_precedence() {
        use PruefStatus::*;
        // A broken Bezugsnorm wins over a broken anchor; open data never hides a break.
        assert_eq!(
            ketten_urteil(ZielAufgehoben, ZielFehltInVollstaendigemDokument, true),
            KettenStatus::BezugsnormGebrochen(ZielAufgehoben)
        );
        assert_eq!(
            ketten_urteil(DatenlageOffen, ZielAufgehoben, true),
            KettenStatus::RueckverweisGebrochen(ZielAufgehoben)
        );
        assert_eq!(
            ketten_urteil(ZielVorhanden, DatenlageOffen, true),
            KettenStatus::Offen
        );
        assert_eq!(
            ketten_urteil(ZielVorhanden, ZielVorhanden, true),
            KettenStatus::Intakt
        );
        assert_eq!(
            ketten_urteil(ZielVorhanden, ZielVorhanden, false),
            KettenStatus::KlauselFehlt
        );
    }
}
