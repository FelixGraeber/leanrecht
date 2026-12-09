//! Generates small, self-contained Lean 4 certificate modules (one per finding).
//!
//! Each module imports only `LeanRecht.Kernel` and contains the citing quote, the source
//! SHA-256 and byte span, the complete key index of the target law (with the structural detail
//! of the cited units only) and a `decide` proof of the exact verdict.

use crate::gii::sha256_hex;
use crate::model::{
    EinheitStatus, Gegenbeleg, KettenStatus, NormIndex, NormOrt, Pfad, PruefStatus, Verweis,
    VerweisFunktion, Zeitbindung, ZielEbene,
};
use crate::sanctions::{Befund, Kategorie};
use anyhow::{Context, Result};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

pub const MARKER_SCAN: &str = "-- leanrecht:generated (scan-sanctions)";
pub const MARKER_ANCHOR: &str = "-- leanrecht:generated (anchor-check)";

pub fn lean_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn opt_str(o: &Option<String>) -> String {
    match o {
        None => "none".into(),
        Some(s) => format!("(some {})", lean_str(s)),
    }
}

fn kommentar(s: &str) -> String {
    s.replace("-/", "- /").replace("/-", "/ -")
}

pub fn einheit_status(s: EinheitStatus) -> &'static str {
    match s {
        EinheitStatus::Aktiv => ".aktiv",
        EinheitStatus::Weggefallen => ".weggefallen",
        EinheitStatus::Unbekannt => ".unbekannt",
    }
}

pub fn pruef_status(s: PruefStatus) -> &'static str {
    match s {
        PruefStatus::ZielVorhanden => ".zielVorhanden",
        PruefStatus::ZielAufgehoben => ".zielAufgehoben",
        PruefStatus::ZielFehltInVollstaendigemDokument => ".zielFehltInVollstaendigemDokument",
        PruefStatus::DatenlageOffen => ".datenlageOffen",
    }
}

pub fn ketten_status(s: &KettenStatus) -> String {
    match s {
        KettenStatus::Intakt => ".intakt".into(),
        KettenStatus::BezugsnormGebrochen(p) => {
            format!("(.bezugsnormGebrochen {})", pruef_status(*p))
        }
        KettenStatus::RueckverweisGebrochen(p) => {
            format!("(.rueckverweisGebrochen {})", pruef_status(*p))
        }
        KettenStatus::KlauselFehlt => ".klauselFehlt".into(),
        KettenStatus::Offen => ".offen".into(),
    }
}

fn ebene(e: ZielEbene) -> &'static str {
    match e {
        ZielEbene::Intern => ".intern",
        ZielEbene::ExternBund => ".externBund",
        ZielEbene::Eu => ".eu",
        ZielEbene::Land => ".land",
        ZielEbene::Unbekannt => ".unbekannt",
    }
}

fn zeitbindung(z: &Zeitbindung) -> String {
    match z {
        Zeitbindung::Statisch(f) => format!("(.statisch {})", lean_str(f)),
        Zeitbindung::Dynamisch => ".dynamisch".into(),
        Zeitbindung::Unbekannt => ".unbekannt".into(),
    }
}

fn funktion(f: VerweisFunktion) -> &'static str {
    match f {
        VerweisFunktion::BlankettBussgeld => ".blankettBussgeld",
        VerweisFunktion::BlankettStraf => ".blankettStraf",
        VerweisFunktion::Rueckverweisung => ".rueckverweisung",
        VerweisFunktion::Rechtsgrund => ".rechtsgrund",
        VerweisFunktion::Rechtsfolge => ".rechtsfolge",
        VerweisFunktion::EntsprechendeAnwendung => ".entsprechendeAnwendung",
        VerweisFunktion::Sonstig => ".sonstig",
    }
}

pub fn gegenbeleg(g: &Gegenbeleg) -> String {
    match g {
        Gegenbeleg::Keiner => ".keiner".into(),
        Gegenbeleg::HerausgeberHinweis(t) => format!("(.herausgeberHinweis {})", lean_str(t)),
        Gegenbeleg::Entsprechungsklausel(t) => format!("(.entsprechungsklausel {})", lean_str(t)),
        Gegenbeleg::Fortgeltungsanordnung(t) => format!("(.fortgeltungsanordnung {})", lean_str(t)),
        Gegenbeleg::Uebergangsvorschrift(t) => format!("(.uebergangsvorschrift {})", lean_str(t)),
    }
}

pub fn pfad(p: &Pfad) -> String {
    let mut f = Vec::new();
    if p.absatz.is_some() {
        f.push(format!("absatz := {}", opt_str(&p.absatz)));
    }
    if p.satz_heuristik.is_some() {
        f.push(format!("satzHeuristik := {}", opt_str(&p.satz_heuristik)));
    }
    if p.nummer.is_some() {
        f.push(format!("nummer := {}", opt_str(&p.nummer)));
    }
    if p.buchstabe.is_some() {
        f.push(format!("buchstabe := {}", opt_str(&p.buchstabe)));
    }
    if f.is_empty() {
        "{}".into()
    } else {
        format!("{{ {} }}", f.join(", "))
    }
}

pub fn normort(o: &NormOrt) -> String {
    format!(
        "{{ bjnrDoknr := {}, giiSlug := {}, eli := {}, jurabk := {}, fassungStand := {}, sourceSha256 := {}, einheit := {}, pfad := {}, byteSpan := ({}, {}) }}",
        lean_str(&o.bjnr_doknr),
        lean_str(&o.gii_slug),
        opt_str(&o.eli),
        lean_str(&o.jurabk),
        lean_str(&o.fassung_stand),
        lean_str(&o.source_sha256),
        lean_str(&o.einheit),
        pfad(&o.pfad),
        o.byte_span.0,
        o.byte_span.1
    )
}

pub fn verweis(v: &Verweis) -> String {
    format!(
        "{{ quelle := {},\n    zitat := {},\n    zielSlug := {}, zielEinheit := {}, zielPfad := {},\n    zielEbene := {}, zeitbindung := {}, funktion := {} }}",
        normort(&v.quelle),
        lean_str(&v.zitat),
        lean_str(v.ziel_slug.as_deref().unwrap_or("")),
        lean_str(&v.ziel_einheit),
        pfad(&v.ziel_pfad),
        ebene(v.ziel_ebene),
        zeitbindung(&v.zeitbindung),
        funktion(v.funktion)
    )
}

/// Which units get their structural detail, plus repealed range members to materialise.
#[derive(Default, Clone)]
pub struct Auswahl {
    pub detail: BTreeSet<String>,
    pub zusatz: BTreeSet<String>,
}

impl Auswahl {
    pub fn fuer(idx: &NormIndex, verweise: &[&Verweis]) -> Self {
        let mut a = Auswahl::default();
        for v in verweise {
            if v.ziel_slug.as_deref() != Some(idx.gii_slug.as_str()) {
                continue;
            }
            a.detail.insert(v.ziel_einheit.clone());
            if idx.einheit(&v.ziel_einheit).is_none() && idx.bereich_fuer(&v.ziel_einheit).is_some()
            {
                a.zusatz.insert(v.ziel_einheit.clone());
            }
        }
        a
    }
}

pub fn einheit_eintrag(e: &crate::model::NormEinheit, detail: bool) -> String {
    let mut f = vec![format!("enbez := {}", lean_str(&e.enbez))];
    if e.status != EinheitStatus::Aktiv {
        f.push(format!("status := {}", einheit_status(e.status)));
    }
    if detail {
        // Mirror the Rust index exactly: the structure is emitted even when it is not trusted
        // for path checks (`gliederungBekannt = false`), because clause lookups still use it.
        if e.gliederung_bekannt {
            f.push("gliederungBekannt := true".into());
        }
        let abs: Vec<String> = e
            .gliederung
            .iter()
            .map(|a| {
                let mut af = vec![format!("label := {}", lean_str(&a.label))];
                if a.status != EinheitStatus::Aktiv {
                    af.push(format!("status := {}", einheit_status(a.status)));
                }
                if a.rueckverweisungsklausel.is_some() {
                    af.push("rueckverweisungsklausel := true".into());
                }
                if !a.nummern.is_empty() {
                    let ns: Vec<String> = a
                        .nummern
                        .iter()
                        .map(|n| {
                            let mut nf = vec![format!("label := {}", lean_str(&n.label))];
                            if n.status != EinheitStatus::Aktiv {
                                nf.push(format!("status := {}", einheit_status(n.status)));
                            }
                            if n.rueckverweisungsklausel.is_some() {
                                nf.push("rueckverweisungsklausel := true".into());
                            }
                            if !n.buchstaben.is_empty() {
                                let bs: Vec<String> = n
                                    .buchstaben
                                    .iter()
                                    .map(|b| {
                                        if b.status == EinheitStatus::Aktiv {
                                            format!("{{ label := {} }}", lean_str(&b.label))
                                        } else {
                                            format!(
                                                "{{ label := {}, status := {} }}",
                                                lean_str(&b.label),
                                                einheit_status(b.status)
                                            )
                                        }
                                    })
                                    .collect();
                                nf.push(format!("buchstaben := [{}]", bs.join(", ")));
                            }
                            format!("{{ {} }}", nf.join(", "))
                        })
                        .collect();
                    af.push(format!(
                        "nummern := [\n          {}]",
                        ns.join(",\n          ")
                    ));
                }
                format!("{{ {} }}", af.join(", "))
            })
            .collect();
        if !abs.is_empty() {
            f.push(format!(
                "absaetze := [\n        {}]",
                abs.join(",\n        ")
            ));
        }
    }
    format!("{{ {} }}", f.join(", "))
}

/// `DokumentIndex` literal: every unit key in source order, detail only where selected.
pub fn dokument_index(idx: &NormIndex, auswahl: &Auswahl, vollstaendig: bool) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "{{ bjnrDoknr := {}", lean_str(&idx.bjnr_doknr));
    let _ = writeln!(s, "    giiSlug := {}", lean_str(&idx.gii_slug));
    let _ = writeln!(s, "    sourceSha256 := {}", lean_str(&idx.source_sha256));
    let _ = writeln!(s, "    fassungStand := {}", lean_str(&idx.fassung_stand));
    let _ = writeln!(
        s,
        "    vollstaendig := {}",
        if vollstaendig { "true" } else { "false" }
    );
    let mut eintraege: Vec<String> = Vec::new();
    let mut gesehen = BTreeSet::new();
    for e in &idx.einheiten {
        let erst = gesehen.insert(e.enbez.clone());
        let detail = erst && auswahl.detail.contains(&e.enbez);
        eintraege.push(einheit_eintrag(e, detail));
    }
    for z in &auswahl.zusatz {
        let b = idx
            .bereich_fuer(z)
            .map(|b| b.roh.clone())
            .unwrap_or_default();
        eintraege.push(format!(
            "{{ enbez := {}, status := .weggefallen }} /- aus Bereich {} -/",
            lean_str(z),
            kommentar(&b)
        ));
    }
    let _ = write!(
        s,
        "    einheiten := [\n      {}] }}",
        eintraege.join(",\n      ")
    );
    s
}

pub fn modulname(prefix: &str, id: &str) -> String {
    let mut base: String = id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    while base.contains("__") {
        base = base.replace("__", "_");
    }
    let base: String = base.trim_matches('_').chars().take(60).collect();
    let h = &sha256_hex(id.as_bytes())[..8];
    format!("{prefix}_{base}_{h}")
}

pub struct Zertifikat {
    pub modul: String,
    pub datei: PathBuf,
    pub inhalt: String,
}

impl Zertifikat {
    pub fn schreiben(&self) -> Result<()> {
        if let Some(p) = self.datei.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::write(&self.datei, &self.inhalt)
            .with_context(|| format!("{}", self.datei.display()))
    }
}

fn zeilen_umbruch(s: &str, breite: usize) -> String {
    let mut out = String::new();
    let mut zeile = 0;
    for w in s.split(' ') {
        if zeile + w.len() > breite && zeile > 0 {
            out.push_str("\n  ");
            zeile = 0;
        }
        out.push_str(w);
        out.push(' ');
        zeile += w.len() + 1;
    }
    out.trim_end().to_string()
}

/// Certificate for one sanction finding. `gesetz` is the authorising law of a chain (if any).
pub fn befund_zertifikat(
    lean_dir: &Path,
    b: &Befund,
    quelle: &NormIndex,
    ziel: &NormIndex,
    gesetz: Option<&NormIndex>,
) -> Zertifikat {
    let modul = modulname("B", &b.id);
    let v = &b.verweis;
    let mut s = String::new();
    let _ = writeln!(s, "{MARKER_SCAN} — nicht von Hand bearbeiten");
    let _ = writeln!(s, "import LeanRecht.Kernel\n");
    let _ = writeln!(s, "/-!\n# Befund `{}`\n", kommentar(&b.id));
    let _ = writeln!(s, "{}\n", kommentar(&zeilen_umbruch(&b.titel, 90)));
    let _ = writeln!(
        s,
        "* Kategorie: `{:?}`, Konfidenz: {}",
        b.kategorie, b.konfidenz
    );
    let _ = writeln!(s, "* Fundtext: „{}“", kommentar(&v.fundtext));
    let _ = writeln!(
        s,
        "* Quelle: `{}` (SHA-256 `{}`), Bytes [{}, {})",
        kommentar(&quelle.source_path),
        quelle.source_sha256,
        v.quelle.byte_span.0,
        v.quelle.byte_span.1
    );
    let _ = writeln!(s, "* Fassung: {}", kommentar(&v.quelle.fassung_stand));
    let _ = writeln!(s, "* Ziel: {}", kommentar(&b.ziel_detail));
    let _ = writeln!(s, "* Gegenbeleg: {}", kommentar(&gegenbeleg(&b.gegenbeleg)));
    let _ = writeln!(s, "-/\n");
    let _ = writeln!(s, "namespace LeanRecht.Certs.{modul}\nopen LeanRecht\n");
    let auswahl = Auswahl::fuer(ziel, &[v]);
    let _ = writeln!(
        s,
        "def zielIndex : DokumentIndex :=\n  {}\n",
        dokument_index(ziel, &auswahl, ziel.vollstaendig)
    );
    let _ = writeln!(s, "def verweis : Verweis :=\n  {}\n", verweis(v));
    let hinweise: Vec<String> = std::iter::once(b.ziel_detail.clone())
        .chain(b.goldlabel_bezug.iter().cloned())
        .map(|h| lean_str(&h))
        .collect();
    let _ = writeln!(
        s,
        "def zertifikat : Zertifikat :=\n  {{ befundId := {}, verweis := verweis, status := {},\n    gegenbeleg := {},\n    hinweise := [{}] }}\n",
        lean_str(&b.id),
        pruef_status(b.status),
        gegenbeleg(&b.gegenbeleg),
        hinweise.join(", ")
    );
    let _ = writeln!(s, "set_option maxRecDepth 200000 in");
    let _ = writeln!(
        s,
        "theorem befund : pruefeVerweisIn zielIndex verweis = {} := by decide\n",
        pruef_status(b.status)
    );
    let _ = writeln!(
        s,
        "theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=\n  befund\n"
    );
    if let (Some(k), Some(g)) = (&b.kette, gesetz)
        && b.kategorie != Kategorie::KetteRueckverweisGebrochen
        && k.gesetz_slug == g.gii_slug
        && quelle.gii_slug == ziel.gii_slug
    {
        let ga = Auswahl::fuer(g, &[&k.anker]);
        let _ = writeln!(s, "/-! ## Gesetzesübergreifende Sanktionskette -/\n");
        let _ = writeln!(
            s,
            "def gesetzIndex : DokumentIndex :=\n  {}\n",
            dokument_index(g, &ga, g.vollstaendig)
        );
        let _ = writeln!(
            s,
            "def rueckverweis : Verweis :=\n  {}\n",
            verweis(&k.anker)
        );
        let _ = writeln!(
            s,
            "def kette : Sanktionskette :=\n  {{ verordnung := zielIndex, gesetz := gesetzIndex, rueckverweis := rueckverweis,\n    bezugsnorm := verweis }}\n"
        );
        let _ = writeln!(s, "set_option maxRecDepth 200000 in");
        let _ = writeln!(
            s,
            "theorem rueckverweis_status : pruefeVerweisIn gesetzIndex rueckverweis = {} := by decide\n",
            pruef_status(k.anker_status)
        );
        let _ = writeln!(s, "set_option maxRecDepth 200000 in");
        let _ = writeln!(
            s,
            "theorem klausel : klauselAnZiel gesetzIndex rueckverweis = {} := by decide\n",
            if k.klausel.is_some() { "true" } else { "false" }
        );
        let _ = writeln!(s, "set_option maxRecDepth 200000 in");
        let _ = writeln!(
            s,
            "theorem kette_status : pruefeSanktionsKette kette = {} := by decide\n",
            ketten_status(&k.status)
        );
    }
    let _ = writeln!(s, "end LeanRecht.Certs.{modul}");
    Zertifikat {
        datei: lean_dir
            .join("LeanRecht/Certs")
            .join(format!("{modul}.lean")),
        modul: format!("LeanRecht.Certs.{modul}"),
        inhalt: s,
    }
}

/// Removes previously generated certificates carrying `marker` (never hand-written files).
pub fn alte_entfernen(
    lean_dir: &Path,
    marker: &str,
    behalten: &BTreeSet<PathBuf>,
) -> Result<usize> {
    let dir = lean_dir.join("LeanRecht/Certs");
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
        if kopf.lines().next().is_some_and(|l| l.starts_with(marker)) {
            std::fs::remove_file(&p)?;
            n += 1;
        }
    }
    Ok(n)
}

/// Writes `LeanRecht/AllCerts.lean` importing every module under `LeanRecht/Certs/`.
pub fn all_certs_schreiben(lean_dir: &Path) -> Result<Vec<String>> {
    let dir = lean_dir.join("LeanRecht/Certs");
    std::fs::create_dir_all(&dir)?;
    let mut module: Vec<String> = std::fs::read_dir(&dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "lean"))
        .filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().to_string()))
        .map(|s| format!("LeanRecht.Certs.{s}"))
        .collect();
    module.sort();
    let mut s = String::from(
        "-- leanrecht:generated (AllCerts) — von `leanrecht anchor-check`/`scan-sanctions` erzeugt\nimport LeanRecht.Kernel\n",
    );
    for m in &module {
        let _ = writeln!(s, "import {m}");
    }
    std::fs::write(lean_dir.join("LeanRecht/AllCerts.lean"), s)?;
    Ok(module)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_and_names() {
        assert_eq!(lean_str("a\"b\\c\nd"), "\"a\\\"b\\\\c\\nd\"");
        let m = modulname("B", "awaffv:§ 34 Nr. 11->awaffv:§ 12 Abs. 2");
        assert!(m.starts_with("B_awaffv_34_Nr_11_awaffv_12_Abs_2_"));
        assert!(m.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'));
        assert_eq!(pfad(&Pfad::default()), "{}");
        let p = Pfad {
            absatz: Some("2".into()),
            satz_heuristik: Some("2".into()),
            ..Pfad::default()
        };
        assert_eq!(
            pfad(&p),
            "{ absatz := (some \"2\"), satzHeuristik := (some \"2\") }"
        );
    }
}
