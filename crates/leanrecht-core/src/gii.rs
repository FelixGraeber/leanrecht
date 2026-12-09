//! GII XML parser (gesetze-im-internet.de `gii-norm.dtd`).
//!
//! One file → one [`NormIndex`]. Byte spans index the unmodified raw file; the SHA-256 is taken
//! over the same bytes. Malformed or truncated files are salvaged up to the last complete
//! `</norm>` and always marked `vollstaendig = false`.

use crate::model::{
    Absatz, Bereich, Buchstabe, EinheitStatus, GoldLabel, GoldLabelOrt, NormEinheit, NormIndex,
    Nummer, SanktionsArt,
};
use anyhow::{Context, Result};
use rayon::prelude::*;
use regex::Regex;
use roxmltree::{Document, Node, ParsingOptions};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// Collapses all whitespace (incl. NBSP) to single spaces and trims.
pub fn clean_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut space = false;
    for c in s.chars() {
        if c.is_whitespace() || c == '\u{a0}' || c == '\u{202f}' {
            space = true;
        } else {
            if space && !out.is_empty() {
                out.push(' ');
            }
            space = false;
            out.push(c);
        }
    }
    out
}

static WEGGEFALLEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:\(\s*(?:weggefallen|aufgehoben)\s*\)|weggefallen|aufgehoben|[-–—])\s*[.,;]?$")
        .unwrap()
});
static ABSATZ_LABEL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\((\d{1,3}[a-z]{0,2})\)\s*").unwrap());
static ABSATZ_IM_TEXT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|[.:;] )\((\d{1,3}[a-z]?)\) [A-ZÄÖÜ]").unwrap());
static BEREICH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:\(XXXX\)\s*)?(§§|Art|Artikel)\s+(\d+)([a-z]*)\s+(bis|und)\s+(\d+)([a-z]*)$")
        .unwrap()
});
static KLAUSEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"auf diese (Bußgeld|Straf)?[- ]?[vV]orschrift(?:en)? verweis").unwrap()
});
static NICHT_AUSFUEHRBAR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"nicht ausf(?:ü|ue)hrbar").unwrap());
static AENDERUNGSBEFEHL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:Art\.|§) ?\d+[a-z]*(?: (?:Abs\.|Nr\.|Buchst\.|DBuchst\.|Satz) ?[0-9a-z]+)*(?: (?:d\.|des))? (?:G|V|Bek|VO)\.? v\. \d{1,2}\.\d{1,2}\.\d{4}(?: I)?(?: Nr\. \d+| \d+)?").unwrap()
});
static STELLE_IM_HINWEIS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\(\+\+\+\s*((?:§|Art\.?|Anlage|Inhaltsübersicht)[^:+]{0,60}):").unwrap()
});
static STELLE_NICHT_VORHANDEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"da ((?:§|Art\.?) ?\d+[a-z]*(?: Abs\. \d+[a-z]*)?(?: Satz \d+)?) nicht vorhanden")
        .unwrap()
});

pub fn ist_weggefallen_text(s: &str) -> bool {
    WEGGEFALLEN.is_match(s.trim())
}

/// "§ 34" / "§34" / "Art 80" / "Artikel 80" → canonical "§ 34" / "Art. 80".
pub fn kanonisch_enbez(roh: &str) -> String {
    let s = clean_ws(roh);
    let s = s.trim_start_matches("(XXXX)").trim();
    if let Some(rest) = s.strip_prefix("§§") {
        return format!("§§ {}", rest.trim());
    }
    if let Some(rest) = s.strip_prefix('§') {
        return format!("§ {}", rest.trim());
    }
    for p in ["Artikel ", "Art. ", "Art "] {
        if let Some(rest) = s.strip_prefix(p) {
            return format!("Art. {}", rest.trim());
        }
    }
    s.to_string()
}

#[derive(Default)]
struct TextAcc {
    s: String,
}

impl TextAcc {
    fn push(&mut self, t: &str) {
        self.s.push_str(t);
    }
    fn sep(&mut self) {
        self.s.push(' ');
    }
}

fn is_block(name: &str) -> bool {
    matches!(
        name,
        "P" | "DT"
            | "DD"
            | "LA"
            | "BR"
            | "entry"
            | "row"
            | "table"
            | "DL"
            | "Title"
            | "pre"
            | "Subtitle"
            | "Content"
            | "tgroup"
            | "tbody"
            | "thead"
    )
}

/// Text of `node`; `skip_dl` drops nested `<DL>` subtrees (to get a level's own text).
fn collect(node: Node, acc: &mut TextAcc, skip_dl: bool) {
    for child in node.children() {
        if child.is_text() {
            acc.push(child.text().unwrap_or(""));
            continue;
        }
        if !child.is_element() {
            continue;
        }
        let name = child.tag_name().name();
        match name {
            "Footnotes" | "FnR" | "kommentar" | "TOC" => continue,
            "DL" if skip_dl => {
                acc.sep();
                continue;
            }
            _ => {}
        }
        let block = is_block(name);
        if block {
            acc.sep();
        }
        collect(child, acc, skip_dl);
        if block {
            acc.sep();
        }
    }
}

fn text_of(node: Node, skip_dl: bool) -> String {
    let mut acc = TextAcc::default();
    collect(node, &mut acc, skip_dl);
    clean_ws(&acc.s)
}

fn span(node: Node) -> (usize, usize) {
    let r = node.range();
    (r.start, r.end)
}

fn child<'a, 'i>(node: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    node.children()
        .find(|c| c.is_element() && c.tag_name().name() == name)
}

fn child_text(node: Node, name: &str) -> Option<String> {
    child(node, name)
        .map(|c| text_of(c, false))
        .filter(|s| !s.is_empty())
}

/// DL elements below `node` that are not nested inside another DD below `node`.
fn top_level_dls<'a, 'i>(node: Node<'a, 'i>, out: &mut Vec<Node<'a, 'i>>) {
    for c in node.children().filter(|c| c.is_element()) {
        match c.tag_name().name() {
            "DL" => out.push(c),
            "DD" | "table" | "Footnotes" => {}
            _ => top_level_dls(c, out),
        }
    }
}

fn dl_items<'a, 'i>(dl: Node<'a, 'i>) -> Vec<(String, Node<'a, 'i>)> {
    let mut items = Vec::new();
    let mut label: Option<String> = None;
    for c in dl.children().filter(|c| c.is_element()) {
        match c.tag_name().name() {
            "DT" => label = Some(text_of(c, false)),
            "DD" => {
                if let Some(l) = label.take() {
                    items.push((l, c));
                }
            }
            _ => {}
        }
    }
    items
}

fn nummer_label(dt: &str) -> Option<String> {
    let t = dt.trim().trim_end_matches(['.', ')']).trim();
    let ok = !t.is_empty()
        && t.chars().next().is_some_and(|c| c.is_ascii_digit())
        && t.chars()
            .all(|c| c.is_ascii_digit() || c.is_ascii_lowercase() || c == '.');
    ok.then(|| t.to_string())
}

fn buchstabe_label(dt: &str) -> Option<String> {
    let t = dt.trim().trim_end_matches(')').trim();
    let ok = (1..=3).contains(&t.len()) && t.chars().all(|c| c.is_ascii_lowercase());
    ok.then(|| t.to_string())
}

fn label_key(l: &str) -> (u32, String) {
    let digits: String = l.chars().take_while(|c| c.is_ascii_digit()).collect();
    (digits.parse().unwrap_or(0), l[digits.len()..].to_string())
}

fn monoton(labels: &[String]) -> bool {
    labels
        .windows(2)
        .all(|w| label_key(&w[0]) < label_key(&w[1]))
}

fn status_aus_text(t: &str) -> EinheitStatus {
    if ist_weggefallen_text(t) {
        EinheitStatus::Weggefallen
    } else {
        EinheitStatus::Aktiv
    }
}

/// The clause names its kind ("Bußgeldvorschrift"/"Strafvorschrift"), unlike the generic
/// "auf diese Vorschrift verweist" (also used for e.g. sentencing rules, StGB § 49 Abs. 2).
pub fn klausel_explizit(text: &str) -> bool {
    KLAUSEL.captures_iter(text).any(|c| c.get(1).is_some())
}

/// Byte position of the last Rückverweisungsklausel in `text`.
pub fn klausel_pos(text: &str) -> Option<usize> {
    KLAUSEL.find_iter(text).last().map(|m| m.start())
}

pub fn klausel_art(text: &str) -> Option<SanktionsArt> {
    let m = KLAUSEL.captures(text)?;
    Some(match m.get(1).map(|g| g.as_str()) {
        Some("Straf") => SanktionsArt::Straf,
        _ => SanktionsArt::Bussgeld,
    })
}

/// Text between the previous list (or the start of the parent) and `dl`.
fn vortext(dl: Node) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut sib = dl.prev_sibling();
    while let Some(s) = sib {
        if s.is_element() && s.tag_name().name() == "DL" {
            break;
        }
        if s.is_text() {
            parts.push(s.text().unwrap_or("").to_string());
        } else if s.is_element() {
            parts.push(text_of(s, true));
        }
        sib = s.prev_sibling();
    }
    parts.reverse();
    let t = clean_ws(&parts.join(" "));
    let start = t.char_indices().rev().nth(299).map(|(i, _)| i).unwrap_or(0);
    t[start..].to_string()
}

/// Parses numbers (and their letters) of the top-level lists below `holder`.
/// Returns `(nummern, list introductions, consistent)`.
fn parse_nummern(holder: Node, listen_offset: usize) -> (Vec<Nummer>, Vec<String>, bool) {
    let mut dls = Vec::new();
    if holder.tag_name().name() == "DL" {
        dls.push(holder);
    } else {
        top_level_dls(holder, &mut dls);
    }
    let mut nummern = Vec::new();
    let mut einleitungen = Vec::new();
    let mut ok = true;
    for (li, dl) in dls.into_iter().enumerate() {
        einleitungen.push(vortext(dl));
        for (dt, dd) in dl_items(dl) {
            let Some(label) = nummer_label(&dt) else {
                // Non-arabic top-level list (letters, dashes): numbers unknown here.
                if buchstabe_label(&dt).is_none() && !dt.trim().is_empty() {
                    ok = false;
                }
                continue;
            };
            let text = text_of(dd, false);
            let eigentext = text_of(dd, true);
            let mut buchstaben = Vec::new();
            let mut inner = Vec::new();
            top_level_dls(dd, &mut inner);
            for idl in inner {
                for (bdt, bdd) in dl_items(idl) {
                    if let Some(bl) = buchstabe_label(&bdt) {
                        let bt = text_of(bdd, false);
                        buchstaben.push(Buchstabe {
                            label: bl,
                            status: status_aus_text(&bt),
                            text: bt,
                            byte_span: span(bdd),
                        });
                    }
                }
            }
            nummern.push(Nummer {
                label,
                status: status_aus_text(&text),
                rueckverweisungsklausel: klausel_art(&text),
                text,
                eigentext,
                byte_span: span(dd),
                buchstaben,
                liste: listen_offset + li,
            });
        }
    }
    let labels: Vec<String> = nummern.iter().map(|n| n.label.clone()).collect();
    if !monoton(&labels) {
        ok = false;
    }
    (nummern, einleitungen, ok)
}

struct AbsatzBau<'a, 'i> {
    label: String,
    nodes: Vec<Node<'a, 'i>>,
}

fn parse_gliederung(content: Node) -> (Vec<Absatz>, bool) {
    let mut bau: Vec<AbsatzBau> = Vec::new();
    let mut ok = true;
    for c in content.children().filter(|c| c.is_element()) {
        let name = c.tag_name().name();
        if name == "table" {
            ok = false;
        }
        if name == "P" {
            let t = text_of(c, true);
            if let Some(m) = ABSATZ_LABEL.captures(&t) {
                bau.push(AbsatzBau {
                    label: m[1].to_string(),
                    nodes: vec![c],
                });
                continue;
            }
        }
        match bau.last_mut() {
            Some(a) => a.nodes.push(c),
            None => bau.push(AbsatzBau {
                label: String::new(),
                nodes: vec![c],
            }),
        }
    }
    // An uncounted lead-in followed by counted paragraphs is irregular.
    if bau.len() > 1 && bau.iter().any(|a| a.label.is_empty()) {
        ok = false;
    }
    let labels: Vec<String> = bau
        .iter()
        .filter(|a| !a.label.is_empty())
        .map(|a| a.label.clone())
        .collect();
    if !labels.is_empty() && (labels[0] != "1" || !monoton(&labels)) {
        ok = false;
    }
    let mut absaetze = Vec::new();
    for a in bau {
        let mut text = String::new();
        let mut eigen = String::new();
        let mut nummern = Vec::new();
        let mut einleitungen: Vec<String> = Vec::new();
        for n in &a.nodes {
            text.push_str(&text_of(*n, false));
            text.push(' ');
            eigen.push_str(&text_of(*n, true));
            eigen.push(' ');
            let (mut nn, mut ee, nok) = parse_nummern(*n, einleitungen.len());
            ok &= nok;
            nummern.append(&mut nn);
            einleitungen.append(&mut ee);
        }
        let text = clean_ws(&text);
        let eigentext = clean_ws(&eigen);
        let rest = ABSATZ_LABEL.replace(&text, "").to_string();
        let first = a.nodes.first().map(|n| span(*n)).unwrap_or((0, 0));
        let last = a.nodes.last().map(|n| span(*n)).unwrap_or((0, 0));
        let klausel = klausel_art(&eigentext);
        absaetze.push(Absatz {
            status: if a.label.is_empty() {
                EinheitStatus::Aktiv
            } else {
                status_aus_text(&rest)
            },
            label: a.label,
            rueckverweisungsklausel: klausel,
            text,
            eigentext,
            byte_span: (first.0, last.1),
            nummern,
            listen_einleitungen: einleitungen,
        });
    }
    let labels_n: Vec<Vec<String>> = absaetze
        .iter()
        .map(|a| a.nummern.iter().map(|n| n.label.clone()).collect())
        .collect();
    if labels_n.iter().any(|l| !monoton(l)) {
        ok = false;
    }
    (absaetze, ok)
}

fn goldlabel_grund(t: &str) -> String {
    let l = t.to_lowercase();
    let g = if l.contains("nicht vorhanden") || l.contains("keinen satz") || l.contains("kein satz")
    {
        "ziel_nicht_vorhanden"
    } else if l.contains("unstimmigkeit") {
        "textliche_unstimmigkeit"
    } else if l.contains("in kraft getreten") {
        "bereits_in_kraft"
    } else if l.contains("aufgeh") {
        "ziel_aufgehoben"
    } else if l.contains("bestimmtheit") {
        "unbestimmt"
    } else if l.contains("inhaltsübersicht") {
        "keine_inhaltsuebersicht"
    } else if l.contains("sinngemäß") {
        "sinngemaess_konsolidiert"
    } else {
        "sonstig"
    };
    g.to_string()
}

/// "(+++ … +++)" blocks containing "nicht ausführbar"; outside such blocks only when `frei`.
fn hinweis_bloecke(text: &str, frei: bool) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("(+++") {
        let after = &rest[start..];
        let end = after.find("+++)").map(|e| e + 4).unwrap_or(after.len());
        let block = &after[..end];
        if NICHT_AUSFUEHRBAR.is_match(block) {
            out.push(block.to_string());
        }
        rest = &after[end..];
    }
    if frei && out.is_empty() {
        for m in NICHT_AUSFUEHRBAR.find_iter(text) {
            let s = text[..m.start()]
                .rfind(['.', ';'])
                .map(|i| i + 1)
                .unwrap_or(0);
            let s = text[s..m.start()]
                .char_indices()
                .next()
                .map(|(i, _)| s + i)
                .unwrap_or(s);
            let lo = s.max(m.start().saturating_sub(400));
            let lo = (lo..=m.start())
                .find(|i| text.is_char_boundary(*i))
                .unwrap_or(m.start());
            let e = text[m.end()..]
                .find(['.', ';'])
                .map(|i| m.end() + i + 1)
                .unwrap_or(text.len());
            out.push(text[lo..e].trim().to_string());
        }
    }
    out
}

fn goldlabel(
    idx: &NormIndex,
    ort: GoldLabelOrt,
    einheit: Option<&str>,
    zitat: String,
    byte_span: (usize, usize),
) -> GoldLabel {
    let stelle = STELLE_IM_HINWEIS
        .captures(&zitat)
        .map(|c| c[1].trim().to_string())
        .or_else(|| {
            STELLE_NICHT_VORHANDEN
                .captures(&zitat)
                .map(|c| c[1].to_string())
        });
    GoldLabel {
        gii_slug: idx.gii_slug.clone(),
        bjnr_doknr: idx.bjnr_doknr.clone(),
        jurabk: idx.jurabk.clone(),
        ort,
        einheit: einheit.map(str::to_string),
        betroffene_stelle: stelle,
        aenderungsbefehl: AENDERUNGSBEFEHL
            .find(&zitat)
            .map(|m| m.as_str().to_string()),
        grund: goldlabel_grund(&zitat),
        zitat,
        byte_span,
        source_sha256: idx.source_sha256.clone(),
    }
}

fn leerer_index(slug: &str, path: &str, sha: String, len: usize, grund: String) -> NormIndex {
    NormIndex {
        bjnr_doknr: String::new(),
        gii_slug: slug.to_string(),
        source_path: path.to_string(),
        source_sha256: sha,
        source_bytes: len,
        builddate: String::new(),
        jurabk: slug.to_string(),
        amtabk: None,
        kurzue: None,
        langue: None,
        ausfertigung_datum: None,
        fassung_stand: String::new(),
        standangaben: Vec::new(),
        vollstaendig: false,
        unvollstaendig_grund: Some(grund),
        einheiten: Vec::new(),
        bereiche: Vec::new(),
        goldlabels: Vec::new(),
    }
}

fn parse_options<'i>() -> ParsingOptions<'i> {
    ParsingOptions {
        allow_dtd: true,
        ..ParsingOptions::default()
    }
}

/// Parses one GII XML file given as raw bytes.
pub fn parse_bytes(bytes: &[u8], slug: &str, path: &str) -> NormIndex {
    let sha = sha256_hex(bytes);
    let text = match std::str::from_utf8(bytes) {
        Ok(t) => t,
        Err(e) => {
            return leerer_index(slug, path, sha, bytes.len(), format!("kein UTF-8: {e}"));
        }
    };
    match Document::parse_with_options(text, parse_options()) {
        Ok(doc) => build_index(&doc, slug, path, sha, bytes.len(), None),
        Err(err) => {
            // Salvage everything up to the last complete norm; never claim completeness.
            let grund = format!("XML unvollständig/fehlerhaft: {err}");
            let Some(cut) = text.rfind("</norm>") else {
                return leerer_index(slug, path, sha, bytes.len(), grund);
            };
            let salvaged = format!("{}</dokumente>", &text[..cut + "</norm>".len()]);
            match Document::parse_with_options(&salvaged, parse_options()) {
                Ok(doc) => build_index(&doc, slug, path, sha, bytes.len(), Some(grund)),
                Err(_) => leerer_index(slug, path, sha, bytes.len(), grund),
            }
        }
    }
}

fn build_index(
    doc: &Document,
    slug: &str,
    path: &str,
    sha: String,
    len: usize,
    unvollstaendig: Option<String>,
) -> NormIndex {
    let root = doc.root_element();
    let mut idx = leerer_index(slug, path, sha, len, String::new());
    idx.unvollstaendig_grund = unvollstaendig;
    idx.bjnr_doknr = root.attribute("doknr").unwrap_or("").to_string();
    idx.builddate = root.attribute("builddate").unwrap_or("").to_string();
    if root.tag_name().name() != "dokumente" && idx.unvollstaendig_grund.is_none() {
        idx.unvollstaendig_grund = Some(format!("Wurzel <{}>", root.tag_name().name()));
    }

    let norms: Vec<Node> = root
        .children()
        .filter(|c| c.is_element() && c.tag_name().name() == "norm")
        .collect();
    if norms.is_empty() && idx.unvollstaendig_grund.is_none() {
        idx.unvollstaendig_grund = Some("keine <norm>".into());
    }

    // Document metadata from the first norm.
    if let Some(meta) = norms.first().and_then(|n| child(*n, "metadaten")) {
        idx.jurabk = child_text(meta, "jurabk").unwrap_or_else(|| slug.to_string());
        idx.amtabk = child_text(meta, "amtabk");
        idx.kurzue = child_text(meta, "kurzue");
        idx.langue = child_text(meta, "langue");
        idx.ausfertigung_datum = child_text(meta, "ausfertigung-datum");
        for sa in meta
            .children()
            .filter(|c| c.is_element() && c.tag_name().name() == "standangabe")
        {
            let typ = child_text(sa, "standtyp").unwrap_or_default();
            let kom = child_text(sa, "standkommentar").unwrap_or_default();
            if let Some(k) = child(sa, "standkommentar")
                && NICHT_AUSFUEHRBAR.is_match(&kom)
            {
                let gl = goldlabel(
                    &idx,
                    GoldLabelOrt::Standkommentar,
                    None,
                    kom.clone(),
                    span(k),
                );
                idx.goldlabels.push(gl);
            }
            idx.standangaben.push((typ, kom));
        }
    }
    idx.fassung_stand = idx
        .standangaben
        .iter()
        .find(|(t, _)| t == "Stand" || t == "Neuf")
        .map(|(t, k)| format!("{t}: {k}"))
        .unwrap_or_else(|| format!("builddate {}", idx.builddate));

    let mut einheiten: Vec<NormEinheit> = Vec::new();
    for norm in &norms {
        let doknr = norm.attribute("doknr").unwrap_or("").to_string();
        let meta = child(*norm, "metadaten");
        let enbez_roh = meta.and_then(|m| child_text(m, "enbez"));
        let titel = meta.and_then(|m| child_text(m, "titel"));
        let textdaten = child(*norm, "textdaten");
        let content = textdaten
            .and_then(|t| child(t, "text"))
            .and_then(|t| child(t, "Content"));
        let text = content.map(|c| text_of(c, false)).unwrap_or_default();
        let kursiv: Vec<String> = content
            .map(|c| {
                c.descendants()
                    .filter(|n| n.is_element() && n.tag_name().name() == "I")
                    .filter(|n| {
                        !n.ancestors()
                            .any(|a| matches!(a.tag_name().name(), "Footnotes" | "FnR"))
                    })
                    .map(|n| text_of(n, false))
                    .filter(|t| !t.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let mut fussnoten = textdaten
            .and_then(|t| child(t, "fussnoten"))
            .map(|f| text_of(f, false))
            .unwrap_or_default();
        if let Some(fns) = textdaten
            .and_then(|t| child(t, "text"))
            .and_then(|t| child(t, "Footnotes"))
        {
            fussnoten.push(' ');
            fussnoten.push_str(&text_of(fns, false));
        }

        // Gold labels in editor notes.
        let einheit_name = enbez_roh.as_deref().map(kanonisch_enbez);
        if let Some(f) = textdaten.and_then(|t| child(t, "fussnoten"))
            && NICHT_AUSFUEHRBAR.is_match(&fussnoten)
        {
            for b in hinweis_bloecke(&fussnoten, true) {
                let gl = goldlabel(
                    &idx,
                    GoldLabelOrt::Fussnote,
                    einheit_name.as_deref(),
                    b,
                    span(f),
                );
                idx.goldlabels.push(gl);
            }
        }
        if let Some(c) = content
            && text.contains("(+++")
            && NICHT_AUSFUEHRBAR.is_match(&text)
        {
            for b in hinweis_bloecke(&text, false) {
                let gl = goldlabel(
                    &idx,
                    GoldLabelOrt::TextHinweis,
                    einheit_name.as_deref(),
                    b,
                    span(c),
                );
                idx.goldlabels.push(gl);
            }
        }

        let Some(enbez_roh) = enbez_roh else { continue };
        let enbez = kanonisch_enbez(&enbez_roh);
        if enbez.is_empty() || enbez == "(XXXX)" {
            continue;
        }
        let titel_weg = titel.as_deref().is_some_and(ist_weggefallen_text);
        let status = if titel_weg || (!text.is_empty() && ist_weggefallen_text(&text)) {
            EinheitStatus::Weggefallen
        } else if text.is_empty() {
            EinheitStatus::Unbekannt
        } else {
            EinheitStatus::Aktiv
        };
        let (gliederung, mut bekannt) = match content {
            Some(c) if status == EinheitStatus::Aktiv => parse_gliederung(c),
            _ => (Vec::new(), false),
        };
        // Guard: a "(n) Xxx" paragraph marker that was not captured as a paragraph.
        let labels: Vec<String> = gliederung.iter().map(|a| a.label.clone()).collect();
        if ABSATZ_IM_TEXT
            .captures_iter(&text)
            .any(|m| !labels.iter().any(|l| l == &m[1]))
        {
            bekannt = false;
        }
        let nummern = gliederung
            .iter()
            .flat_map(|a| {
                a.nummern
                    .iter()
                    .map(move |n| format!("{}/{}", a.label, n.label))
            })
            .collect();

        // Range entries: "(XXXX) §§ 16a bis 16c" (usually repealed).
        if let Some(m) = BEREICH.captures(&clean_ws(&enbez_roh)) {
            let praefix = if &m[1] == "§§" { "§" } else { "Art." };
            let von = (m[2].parse::<u32>().unwrap_or(0), m[3].to_string());
            let bis = (m[5].parse::<u32>().unwrap_or(0), m[6].to_string());
            let mut glieder: Vec<String> = Vec::new();
            let mut aufzaehlbar = true;
            if &m[4] == "und" {
                glieder.push(format!("{praefix} {}{}", von.0, von.1));
                glieder.push(format!("{praefix} {}{}", bis.0, bis.1));
            } else if von.0 == bis.0 && von.1.len() <= 1 && bis.1.len() == 1 {
                let a = von.1.chars().next().map(|c| c as u8).unwrap_or(b'a' - 1);
                let a = if von.1.is_empty() { b'a' - 1 } else { a };
                let z = bis.1.as_bytes()[0];
                if von.1.is_empty() {
                    glieder.push(format!("{praefix} {}", von.0));
                }
                for c in a.max(b'a')..=z {
                    glieder.push(format!("{praefix} {}{}", von.0, c as char));
                }
            } else if von.1.is_empty() && bis.1.is_empty() && bis.0 >= von.0 && bis.0 - von.0 < 500
            {
                for n in von.0..=bis.0 {
                    glieder.push(format!("{praefix} {n}"));
                }
            } else {
                aufzaehlbar = false;
                glieder.push(format!("{praefix} {}{}", von.0, von.1));
                glieder.push(format!("{praefix} {}{}", bis.0, bis.1));
            }
            if !aufzaehlbar {
                idx.bereiche.push(Bereich {
                    praefix: praefix.to_string(),
                    von: von.clone(),
                    bis: bis.clone(),
                    roh: enbez_roh.clone(),
                });
            }
            for g in glieder {
                einheiten.push(NormEinheit {
                    enbez: g,
                    enbez_roh: enbez_roh.clone(),
                    doknr: doknr.clone(),
                    titel: titel.clone(),
                    status,
                    absaetze: Vec::new(),
                    nummern: Vec::new(),
                    gliederung: Vec::new(),
                    gliederung_bekannt: false,
                    text: text.clone(),
                    fussnoten: fussnoten.clone(),
                    kursiv: kursiv.clone(),
                    byte_span: span(*norm),
                    aus_bereich: Some(enbez_roh.clone()),
                });
            }
            continue;
        }

        einheiten.push(NormEinheit {
            enbez,
            enbez_roh,
            doknr,
            titel,
            status,
            absaetze: labels,
            nummern,
            gliederung,
            gliederung_bekannt: bekannt,
            text,
            fussnoten,
            kursiv,
            byte_span: span(*norm),
            aus_bereich: None,
        });
    }

    // Duplicate designations are ambiguous: keep the first entry, downgrade it unless all agree.
    let mut erste: HashMap<String, usize> = HashMap::new();
    let mut konflikt: Vec<usize> = Vec::new();
    for (i, e) in einheiten.iter().enumerate() {
        match erste.get(&e.enbez) {
            None => {
                erste.insert(e.enbez.clone(), i);
            }
            Some(&j) => {
                let beide_weg = einheiten[j].status == EinheitStatus::Weggefallen
                    && e.status == EinheitStatus::Weggefallen;
                if !beide_weg {
                    konflikt.push(j);
                }
            }
        }
    }
    for j in konflikt {
        einheiten[j].status = EinheitStatus::Unbekannt;
        einheiten[j].gliederung_bekannt = false;
    }

    idx.vollstaendig = idx.unvollstaendig_grund.is_none();
    idx.einheiten = einheiten;
    idx
}

pub fn parse_file(path: &Path, slug: &str) -> Result<NormIndex> {
    let bytes = std::fs::read(path).with_context(|| format!("lesen {}", path.display()))?;
    Ok(parse_bytes(&bytes, slug, &path.to_string_lossy()))
}

/// All `<slug>/<name>.xml` files below `<data_dir>/xml`, sorted for determinism.
pub fn list_xml(data_dir: &Path) -> Result<Vec<(String, PathBuf)>> {
    let xml_dir = data_dir.join("xml");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&xml_dir).with_context(|| format!("{}", xml_dir.display()))? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let slug = entry.file_name().to_string_lossy().to_string();
        let mut files: Vec<PathBuf> = std::fs::read_dir(entry.path())?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("xml")))
            .collect();
        files.sort();
        for f in files {
            out.push((slug.clone(), f));
        }
    }
    out.sort();
    Ok(out)
}

pub fn find_xml(data_dir: &Path, slug: &str) -> Result<PathBuf> {
    let dir = data_dir.join("xml").join(slug);
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .with_context(|| format!("{}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("xml")))
        .collect();
    files.sort();
    files
        .into_iter()
        .next()
        .with_context(|| format!("keine XML-Datei in {}", dir.display()))
}

pub fn load_slug(data_dir: &Path, slug: &str) -> Result<NormIndex> {
    parse_file(&find_xml(data_dir, slug)?, slug)
}

/// Parses the whole corpus in parallel. Unreadable files become incomplete indices.
pub fn load_corpus(data_dir: &Path) -> Result<Vec<NormIndex>> {
    let files = list_xml(data_dir)?;
    Ok(files
        .par_iter()
        .map(|(slug, path)| {
            parse_file(path, slug).unwrap_or_else(|e| {
                leerer_index(
                    slug,
                    &path.to_string_lossy(),
                    String::new(),
                    0,
                    e.to_string(),
                )
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Pfad, PruefStatus, pruefe_pfad};

    pub const MINI: &str = r#"<?xml version="1.0" encoding="UTF-8" ?><!DOCTYPE dokumente SYSTEM "http://www.gesetze-im-internet.de/dtd/1.01/gii-norm.dtd">
<dokumente builddate="20250101000000" doknr="BJNR000000001"><norm builddate="20250101000000" doknr="BJNR000000001"><metadaten><jurabk>TestV</jurabk><amtabk>TestV</amtabk><langue>Test-Verordnung</langue><standangabe checked="ja"><standtyp>Stand</standtyp><standkommentar>Zuletzt geändert durch Art. 1 V v. 1.1.2025 I Nr. 1</standkommentar></standangabe><standangabe checked="ja"><standtyp>Sonst</standtyp><standkommentar>Änderung durch Art. 2 Nr. 1 G v. 2.12.2024 I Nr. 387 ist nicht ausführbar, da § 9 nicht vorhanden ist</standkommentar></standangabe></metadaten><textdaten><text format="XML"><Content><P>x</P></Content></text></textdaten></norm>
<norm doknr="BJNR000000001BJNE000100000"><metadaten><jurabk>TestV</jurabk><enbez>§ 1</enbez><titel format="XML">Pflichten</titel></metadaten><textdaten><text format="XML"><Content><P>(1) Erster Absatz.</P><P>(2) Zweiter <DL Font="normal" Type="arabic"><DT>1.</DT><DD Font="normal"><LA Size="normal">eins <DL Type="alpha"><DT>a)</DT><DD><LA>alpha</LA></DD><DT>b)</DT><DD><LA>(weggefallen)</LA></DD></DL></LA></DD><DT>2.</DT><DD><LA>(weggefallen)</LA></DD></DL></P><P>(2a) (weggefallen)</P></Content></text><fussnoten/></textdaten></norm>
<norm doknr="BJNR000000001BJNE000200000"><metadaten><jurabk>TestV</jurabk><enbez>§ 2</enbez><titel format="XML">(weggefallen)</titel></metadaten><textdaten><text format="XML"><Content><P>-</P></Content></text></textdaten></norm>
<norm doknr="BJNR000000001BJNE000300000"><metadaten><jurabk>TestV</jurabk><enbez>(XXXX) §§ 3a bis 3c</enbez><titel format="XML">(weggefallen)</titel></metadaten><textdaten><text format="XML"><Content><P>-</P></Content></text></textdaten></norm>
<norm doknr="BJNR000000001BJNE000400000"><metadaten><jurabk>TestV</jurabk><enbez>§ 4</enbez><titel format="XML">Ordnungswidrigkeiten</titel></metadaten><textdaten><text format="XML"><Content><P>Ordnungswidrig im Sinne des § 53 Abs. 1 Nr. 23 des Testgesetzes handelt, wer <DL Type="arabic"><DT>1.</DT><DD><LA>entgegen § 2 Abs. 1 Satz 2 etwas tut,</LA></DD><DT>2.</DT><DD><LA>entgegen § 1 Absatz 7 etwas unterlässt.</LA></DD></DL></P></Content></text><fussnoten><Content><P>(+++ § 4 Nr. 3: Änderungsanweisung d. Art. 1 Nr. 3 V v. 2.3.2026 I Nr. 54 mWv 30.5.2026 aufgrund textlicher Unstimmigkeit nicht ausführbar +++)</P></Content></fussnoten></textdaten></norm>
<norm doknr="BJNR000000001BJNE000500000"><metadaten><jurabk>TestV</jurabk><enbez>(XXXX) §§ 7a bis 9</enbez><titel format="XML">(weggefallen)</titel></metadaten><textdaten><text format="XML"><Content><P>-</P></Content></text></textdaten></norm>
</dokumente>"#;

    #[test]
    fn parses_structure_status_and_spans() {
        let idx = parse_bytes(MINI.as_bytes(), "testv", "mini.xml");
        assert!(idx.vollstaendig, "{:?}", idx.unvollstaendig_grund);
        assert_eq!(idx.bjnr_doknr, "BJNR000000001");
        assert_eq!(idx.jurabk, "TestV");
        assert_eq!(idx.source_sha256, sha256_hex(MINI.as_bytes()));
        let e1 = idx.einheit("§ 1").unwrap();
        assert_eq!(e1.absaetze, vec!["1", "2", "2a"]);
        assert!(e1.gliederung_bekannt);
        assert_eq!(e1.gliederung[2].status, EinheitStatus::Weggefallen);
        let n = &e1.gliederung[1].nummern;
        assert_eq!(n.len(), 2);
        assert_eq!(n[0].buchstaben.len(), 2);
        assert_eq!(n[0].buchstaben[1].status, EinheitStatus::Weggefallen);
        assert_eq!(n[1].status, EinheitStatus::Weggefallen);
        let (a, b) = e1.byte_span;
        assert!(MINI[a..b].starts_with("<norm") && MINI[a..b].ends_with("</norm>"));
        let (a, b) = n[0].byte_span;
        assert!(MINI[a..b].starts_with("<DD"));
        assert_eq!(
            idx.einheit("§ 2").unwrap().status,
            EinheitStatus::Weggefallen
        );
        for s in ["§ 3a", "§ 3b", "§ 3c"] {
            assert_eq!(
                idx.einheit(s).unwrap().status,
                EinheitStatus::Weggefallen,
                "{s}"
            );
        }
        // Non-enumerable range "§§ 7a bis 9": § 7b and § 8 are repealed, § 10 is missing.
        assert_eq!(
            pruefe_pfad(&idx, "§ 7b", &Pfad::default()),
            PruefStatus::ZielAufgehoben
        );
        assert_eq!(
            pruefe_pfad(&idx, "§ 8", &Pfad::default()),
            PruefStatus::ZielAufgehoben
        );
        assert_eq!(
            pruefe_pfad(&idx, "§ 10", &Pfad::default()),
            PruefStatus::ZielFehltInVollstaendigemDokument
        );
    }

    #[test]
    fn extracts_gold_labels() {
        let idx = parse_bytes(MINI.as_bytes(), "testv", "mini.xml");
        assert_eq!(idx.goldlabels.len(), 2);
        let s = &idx.goldlabels[0];
        assert_eq!(s.ort, GoldLabelOrt::Standkommentar);
        assert_eq!(s.betroffene_stelle.as_deref(), Some("§ 9"));
        assert_eq!(s.grund, "ziel_nicht_vorhanden");
        assert_eq!(
            s.aenderungsbefehl.as_deref(),
            Some("Art. 2 Nr. 1 G v. 2.12.2024 I Nr. 387")
        );
        let f = &idx.goldlabels[1];
        assert_eq!(f.ort, GoldLabelOrt::Fussnote);
        assert_eq!(f.einheit.as_deref(), Some("§ 4"));
        assert_eq!(f.betroffene_stelle.as_deref(), Some("§ 4 Nr. 3"));
        assert_eq!(f.grund, "textliche_unstimmigkeit");
    }

    #[test]
    fn truncated_file_is_salvaged_but_never_complete() {
        let cut = MINI
            .find("<norm doknr=\"BJNR000000001BJNE000400000\"")
            .unwrap()
            + 40;
        let idx = parse_bytes(&MINI.as_bytes()[..cut], "testv", "cut.xml");
        assert!(!idx.vollstaendig);
        assert!(idx.unvollstaendig_grund.is_some());
        assert!(idx.einheit("§ 1").is_some(), "salvaged prefix");
        assert!(idx.einheit("§ 4").is_none());
        assert_eq!(
            pruefe_pfad(&idx, "§ 4", &Pfad::default()),
            PruefStatus::DatenlageOffen
        );
        let garbage = parse_bytes(b"<dokumente><norm", "x", "x.xml");
        assert!(!garbage.vollstaendig);
        assert!(garbage.einheiten.is_empty());
    }

    #[test]
    fn canonical_designations() {
        assert_eq!(kanonisch_enbez("§ 34"), "§ 34");
        assert_eq!(kanonisch_enbez("Art 80"), "Art. 80");
        assert_eq!(kanonisch_enbez("Artikel 80a"), "Art. 80a");
        assert!(ist_weggefallen_text("(weggefallen)"));
        assert!(ist_weggefallen_text("-"));
        assert!(!ist_weggefallen_text("entgegen § 2"));
    }
}
