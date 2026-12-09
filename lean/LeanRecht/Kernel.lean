/-!
# LeanRecht.Kernel

Reiner Lean-4-Kern für stichtagsbezogene Verweisprüfung im deutschen Bundesrecht.

* Vierwertiger Prüfstatus (nie binär „aktiv“).
* Drei orthogonale Verweisachsen: `ZielEbene`, `Zeitbindung`, `VerweisFunktion`.
* Teilimport-Schutz: ohne Vollständigkeitsnachweis des Zieldokuments wird nie ein
  fehlendes Ziel behauptet (`partial_import_always_open`).
* Stichtags-atomare Anwendung von Änderungsartikeln (`anwendeBatch`), ereignisabhängige
  Artikel bleiben `unentscheidbar`.

Die Rust-Engine (`crates/leanrecht-core`) spiegelt jede Entscheidungsfunktion dieses Moduls;
Zertifikate unter `LeanRecht/Certs/` beweisen einzelne Befunde per `decide`.
-/

namespace LeanRecht

/-! ## Verweisachsen -/

inductive ZielEbene where
  | intern
  | externBund
  | eu
  | land
  | unbekannt
  deriving DecidableEq, Repr

inductive Zeitbindung where
  | statisch (fassung : String)
  | dynamisch
  | unbekannt
  deriving DecidableEq, Repr

inductive VerweisFunktion where
  | blankettBussgeld
  | blankettStraf
  | rueckverweisung
  | rechtsgrund
  | rechtsfolge
  | entsprechendeAnwendung
  | sonstig
  deriving DecidableEq, Repr

/-! ## Status und Gegenbeleg -/

inductive EinheitStatus where
  | aktiv
  | weggefallen
  | unbekannt
  deriving DecidableEq, Repr

inductive PruefStatus where
  | zielVorhanden
  | zielAufgehoben
  | zielFehltInVollstaendigemDokument
  | datenlageOffen
  deriving DecidableEq, Repr

inductive Gegenbeleg where
  | keiner
  | herausgeberHinweis (text : String)
  | entsprechungsklausel (text : String)
  | fortgeltungsanordnung (text : String)
  | uebergangsvorschrift (text : String)
  deriving DecidableEq, Repr

/-! ## Fundstellen -/

/-- Gliederungspfad unterhalb der Einheit. `satzHeuristik` wird nie geprüft (Heuristik). -/
structure Pfad where
  absatz : Option String := none
  satzHeuristik : Option String := none
  nummer : Option String := none
  buchstabe : Option String := none
  deriving DecidableEq, Repr

/-- Versionierte Fundstelle: Werk-ID, Fassung, Gliederungspfad, Byte-Span im Rohtext. -/
structure NormOrt where
  bjnrDoknr : String
  giiSlug : String
  eli : Option String := none
  jurabk : String
  fassungStand : String
  sourceSha256 : String
  einheit : String
  pfad : Pfad := {}
  byteSpan : Nat × Nat
  deriving Repr

structure Verweis where
  quelle : NormOrt
  zitat : String
  zielSlug : String
  zielEinheit : String
  zielPfad : Pfad := {}
  zielEbene : ZielEbene
  zeitbindung : Zeitbindung
  funktion : VerweisFunktion
  deriving Repr

/-! ## Minimalindex eines Zieldokuments -/

structure BuchstabeEintrag where
  label : String
  status : EinheitStatus := .aktiv
  deriving Repr

structure NummerEintrag where
  label : String
  status : EinheitStatus := .aktiv
  buchstaben : List BuchstabeEintrag := []
  rueckverweisungsklausel : Bool := false
  deriving Repr

/-- `label = ""` bezeichnet den ungezählten Absatz einer Einheit ohne Absatznummern. -/
structure AbsatzEintrag where
  label : String
  status : EinheitStatus := .aktiv
  nummern : List NummerEintrag := []
  rueckverweisungsklausel : Bool := false
  deriving Repr

/-- `gliederungBekannt = false`: Absätze/Nummern wurden nicht (verlässlich) erfasst. -/
structure EinheitEintrag where
  enbez : String
  status : EinheitStatus := .aktiv
  gliederungBekannt : Bool := false
  absaetze : List AbsatzEintrag := []
  deriving Repr

structure DokumentIndex where
  bjnrDoknr : String
  giiSlug : String
  sourceSha256 : String
  fassungStand : String
  vollstaendig : Bool
  einheiten : List EinheitEintrag
  deriving Repr

/-! ## Entscheidungsfunktionen -/

def findeEinheit (idx : DokumentIndex) (enbez : String) : Option EinheitEintrag :=
  idx.einheiten.find? (fun e => e.enbez == enbez)

/-- Einheiten-Ebene: der vierwertige Kernentscheid. -/
def pruefeVerweis (idx : DokumentIndex) (enbez : String) : PruefStatus :=
  if idx.vollstaendig then
    match findeEinheit idx enbez with
    | none => .zielFehltInVollstaendigemDokument
    | some e =>
      match e.status with
      | .aktiv => .zielVorhanden
      | .weggefallen => .zielAufgehoben
      | .unbekannt => .datenlageOffen
  else
    .datenlageOffen

def pruefeBuchstabe (n : NummerEintrag) (b : Option String) : PruefStatus :=
  match b with
  | none => .zielVorhanden
  | some l =>
    if n.buchstaben.isEmpty then .datenlageOffen
    else
      match n.buchstaben.find? (fun x => x.label == l) with
      | none => .zielFehltInVollstaendigemDokument
      | some x =>
        match x.status with
        | .aktiv => .zielVorhanden
        | .weggefallen => .zielAufgehoben
        | .unbekannt => .datenlageOffen

def pruefeNummer (a : AbsatzEintrag) (p : Pfad) : PruefStatus :=
  match p.nummer with
  | none => .zielVorhanden
  | some n =>
    if a.nummern.isEmpty then .datenlageOffen
    else
      match a.nummern.find? (fun x => x.label == n) with
      | none => .zielFehltInVollstaendigemDokument
      | some x =>
        match x.status with
        | .aktiv => pruefeBuchstabe x p.buchstabe
        | .weggefallen => .zielAufgehoben
        | .unbekannt => .datenlageOffen

def pruefeImAbsatz (a : AbsatzEintrag) (p : Pfad) : PruefStatus :=
  match a.status with
  | .aktiv => pruefeNummer a p
  | .weggefallen => .zielAufgehoben
  | .unbekannt => .datenlageOffen

def pruefeAbsatz (e : EinheitEintrag) (p : Pfad) : PruefStatus :=
  match p.absatz with
  | some l =>
    match e.absaetze.find? (fun x => x.label == l) with
    | some a => pruefeImAbsatz a p
    | none =>
      -- „Absatz 1“ einer Einheit mit nur einem ungezählten Absatz: Redaktionssignal, kein Bruch.
      match e.absaetze with
      | [a] => if a.label == "" && l == "1" then .datenlageOffen else .zielFehltInVollstaendigemDokument
      | _ => .zielFehltInVollstaendigemDokument
  | none =>
    match p.nummer with
    | none => .zielVorhanden
    | some _ =>
      -- Nummer ohne Absatzangabe nur in Einheiten ohne gezählte Absätze.
      match e.absaetze with
      | [a] => if a.label == "" then pruefeImAbsatz a p else .datenlageOffen
      | _ => .datenlageOffen

/-- Vollständiger Pfadentscheid. Sätze werden nie geprüft (Segmentierung ist Heuristik). -/
def pruefePfad (idx : DokumentIndex) (enbez : String) (p : Pfad) : PruefStatus :=
  if idx.vollstaendig then
    match findeEinheit idx enbez with
    | none => .zielFehltInVollstaendigemDokument
    | some e =>
      match e.status with
      | .weggefallen => .zielAufgehoben
      | .unbekannt => .datenlageOffen
      | .aktiv =>
        if p.absatz.isNone && p.nummer.isNone then .zielVorhanden
        else if e.gliederungBekannt then pruefeAbsatz e p
        else .datenlageOffen
  else
    .datenlageOffen

/-- Prüfung eines konkreten Verweises gegen den Index der aktuellen Fassung.
Statische oder ungeklärte Zeitbindung und nicht-bundesrechtliche Ziele bleiben offen. -/
def pruefeVerweisIn (idx : DokumentIndex) (v : Verweis) : PruefStatus :=
  match v.zeitbindung with
  | .statisch _ => .datenlageOffen
  | .unbekannt => .datenlageOffen
  | .dynamisch =>
    match v.zielEbene with
    | .intern | .externBund =>
      if v.zielSlug == idx.giiSlug then pruefePfad idx v.zielEinheit v.zielPfad
      else .datenlageOffen
    | _ => .datenlageOffen

/-! ## Sanktionsketten (Verordnung → Gesetz → Rückverweisungsklausel → Bezugsnorm) -/

def absatzKlausel (a : AbsatzEintrag) (nummer : Option String) : Bool :=
  match nummer with
  | none => a.rueckverweisungsklausel || a.nummern.any (fun n => n.rueckverweisungsklausel)
  | some l =>
    a.rueckverweisungsklausel ||
      match a.nummern.find? (fun x => x.label == l) with
      | none => false
      | some x => x.rueckverweisungsklausel

/-- Rückverweisungsklausel an der Zielstelle (Nummer, sonst deren Absatz; ohne Absatzangabe
irgendein Absatz der Einheit). -/
def klauselAnZiel (idx : DokumentIndex) (v : Verweis) : Bool :=
  match findeEinheit idx v.zielEinheit with
  | none => false
  | some e =>
    match v.zielPfad.absatz with
    | some l =>
      match e.absaetze.find? (fun x => x.label == l) with
      | none => false
      | some a => absatzKlausel a v.zielPfad.nummer
    | none => e.absaetze.any (fun a => absatzKlausel a v.zielPfad.nummer)

structure Sanktionskette where
  verordnung : DokumentIndex
  gesetz : DokumentIndex
  /-- „im Sinne des § Y … des Gesetzes“ bzw. „Nach § Y … wird bestraft“ -/
  rueckverweis : Verweis
  /-- „entgegen § X …“ in der Verordnung -/
  bezugsnorm : Verweis
  deriving Repr

inductive KettenStatus where
  | intakt
  | bezugsnormGebrochen (status : PruefStatus)
  | rueckverweisGebrochen (status : PruefStatus)
  | klauselFehlt
  | offen
  deriving DecidableEq, Repr

def istBruch (s : PruefStatus) : Bool :=
  s == .zielAufgehoben || s == .zielFehltInVollstaendigemDokument

def pruefeSanktionsKette (k : Sanktionskette) : KettenStatus :=
  let r := pruefeVerweisIn k.gesetz k.rueckverweis
  let b := pruefeVerweisIn k.verordnung k.bezugsnorm
  if istBruch b then .bezugsnormGebrochen b
  else if istBruch r then .rueckverweisGebrochen r
  else if r == .datenlageOffen || b == .datenlageOffen then .offen
  else if klauselAnZiel k.gesetz k.rueckverweis then .intakt
  else .klauselFehlt

/-! ## Änderungsbefehle und Stichtags-Atomarität -/

inductive PatchOp where
  /-- Absatz neu fassen (oder anfügen, falls nicht vorhanden). Wirkung auf den Verweisgraphen:
      alle Verweise, die aus diesem Absatz stammen, werden durch `neueVerweise` (die aus dem
      neuen Wortlaut extrahierten Verweise) ersetzt. -/
  | replaceAbsatz (enbez : String) (neu : AbsatzEintrag) (neueVerweise : List Verweis)
  /-- Einheit einfügen (ersetzt einen gleichnamigen Eintrag). -/
  | insertParagraf (eintrag : EinheitEintrag)
  /-- Wortersetzung an einer Fundstelle; Wirkung auf den Verweisgraphen:
      Verweise dieser Fundstelle mit Ziel `alt` zeigen danach auf `neu`. -/
  | replaceWords (quelleEinheit : String) (quelleAbsatz : Option String) (alt neu : String)
  /-- Einheit aufheben; Verweise aus ihrem Wortlaut entfallen. -/
  | repealParagraf (enbez : String)
  | eventDependentUndecidable (beschreibung : String)
  /-- Einheit einfügen oder in neuer Fassung setzen (ersetzt jeden gleichnamigen Eintrag),
      zusammen mit den Verweisen ihres neuen Wortlauts: alle Verweise aus dieser Einheit werden
      durch `neueVerweise` ersetzt. So übersetzt `ci-lint` jeden wortlautändernden Befehl. -/
  | insertParagrafMit (eintrag : EinheitEintrag) (neueVerweise : List Verweis)
  deriving Repr

inductive Inkrafttreten where
  | stichtag (tag : String)
  | ereignisabhaengig (ereignis : String)
  deriving DecidableEq, Repr

structure Aenderungsartikel where
  bezeichnung : String
  zielSlug : String
  inkrafttreten : Inkrafttreten
  ops : List PatchOp
  deriving Repr

inductive StichtagsStatus where
  | wirksam
  | nichtWirksam
  | unentscheidbar
  deriving DecidableEq, Repr

def stichtagsStatus (a : Aenderungsartikel) (tag : String) : StichtagsStatus :=
  match a.inkrafttreten with
  | .stichtag t => if t == tag then .wirksam else .nichtWirksam
  | .ereignisabhaengig _ => .unentscheidbar

structure Rechtsstand where
  dokumente : List DokumentIndex
  verweise : List Verweis
  deriving Repr

def ersetzeAbsatz (l : List AbsatzEintrag) (neu : AbsatzEintrag) : List AbsatzEintrag :=
  if l.any (fun a => a.label == neu.label) then
    l.map (fun a => if a.label == neu.label then neu else a)
  else
    l ++ [neu]

def anwendeAufDokument (d : DokumentIndex) (op : PatchOp) : DokumentIndex :=
  match op with
  | .replaceAbsatz enbez neu _ =>
    { d with einheiten := d.einheiten.map (fun e =>
        if e.enbez == enbez then { e with absaetze := ersetzeAbsatz e.absaetze neu } else e) }
  | .insertParagraf eintrag | .insertParagrafMit eintrag _ =>
    if d.einheiten.any (fun e => e.enbez == eintrag.enbez) then
      { d with einheiten := d.einheiten.map (fun e => if e.enbez == eintrag.enbez then eintrag else e) }
    else
      { d with einheiten := d.einheiten ++ [eintrag] }
  | .repealParagraf enbez =>
    { d with einheiten := d.einheiten.map (fun e =>
        if e.enbez == enbez then { e with status := .weggefallen, absaetze := [] } else e) }
  | .replaceWords .. => d
  | .eventDependentUndecidable _ => d

def anwendeAufVerweis (slug : String) (op : PatchOp) (v : Verweis) : Verweis :=
  match op with
  | .replaceWords qe qa alt neu =>
    if v.quelle.giiSlug == slug && v.quelle.einheit == qe && v.quelle.pfad.absatz == qa
        && v.zielEinheit == alt then
      { v with zielEinheit := neu }
    else v
  | _ => v

/-- Stammt der Verweis aus Absatz `absatz` der Einheit `enbez` im Dokument `slug`? -/
def ausAbsatz (slug enbez : String) (absatz : Option String) (v : Verweis) : Bool :=
  v.quelle.giiSlug == slug && v.quelle.einheit == enbez && v.quelle.pfad.absatz == absatz

/-- Stammt der Verweis aus der Einheit `enbez` im Dokument `slug`? -/
def ausEinheit (slug enbez : String) (v : Verweis) : Bool :=
  v.quelle.giiSlug == slug && v.quelle.einheit == enbez

def anwendeAufVerweise (slug : String) (op : PatchOp) (vs : List Verweis) : List Verweis :=
  match op with
  | .replaceAbsatz enbez neu neue =>
    vs.filter (fun v => !ausAbsatz slug enbez (some neu.label) v) ++ neue
  | .insertParagrafMit eintrag neue =>
    vs.filter (fun v => !ausEinheit slug eintrag.enbez v) ++ neue
  | .repealParagraf enbez => vs.filter (fun v => !ausEinheit slug enbez v)
  | _ => vs.map (anwendeAufVerweis slug op)

def anwendeOp (s : Rechtsstand) (slug : String) (op : PatchOp) : Rechtsstand :=
  { dokumente := s.dokumente.map (fun d => if d.giiSlug == slug then anwendeAufDokument d op else d)
    verweise := anwendeAufVerweise slug op s.verweise }

def anwendeArtikel (s : Rechtsstand) (a : Aenderungsartikel) : Rechtsstand :=
  a.ops.foldl (fun acc op => anwendeOp acc a.zielSlug op) s

/-- Alle am Stichtag `tag` wirksamen Artikel werden gemeinsam angewendet, bevor geprüft wird.
Ereignisabhängige Artikel werden nie angewendet (unentscheidbar). -/
def anwendeBatch (s : Rechtsstand) (arts : List Aenderungsartikel) (tag : String) : Rechtsstand :=
  arts.foldl (fun acc a => if stichtagsStatus a tag == .wirksam then anwendeArtikel acc a else acc) s

def Rechtsstand.dokument (s : Rechtsstand) (slug : String) : Option DokumentIndex :=
  s.dokumente.find? (fun d => d.giiSlug == slug)

def pruefeImStand (s : Rechtsstand) (v : Verweis) : PruefStatus :=
  match s.dokument v.zielSlug with
  | none => .datenlageOffen
  | some idx => pruefeVerweisIn idx v

def pruefeAlle (s : Rechtsstand) : List PruefStatus :=
  s.verweise.map (pruefeImStand s)

/-- Zielangaben (Einheiten) der Verweise, die aus einem bestimmten Absatz stammen. -/
def zieleVon (s : Rechtsstand) (slug enbez : String) (absatz : Option String) : List String :=
  (s.verweise.filter (ausAbsatz slug enbez absatz)).map (·.zielEinheit)

/-- Prüfstatus aller Verweise auf die Zieleinheit `ziel`. -/
def statusFuer (s : Rechtsstand) (ziel : String) : List PruefStatus :=
  (s.verweise.filter (fun v => v.zielEinheit == ziel)).map (pruefeImStand s)

def unentscheidbareArtikel (arts : List Aenderungsartikel) (tag : String) : List String :=
  (arts.filter (fun a => stichtagsStatus a tag == .unentscheidbar)).map (·.bezeichnung)

/-! ## CI-Delta: behobene und neu eingeführte Fehler eines Stichtags -/

/-- Gleiche Fundstelle und gleiches Ziel (Schlüssel der Rust-Engine; Wortlaut und Byte-Span
    können sich durch die Neufassung verschieben). -/
def Verweis.gleicheStelle (a b : Verweis) : Bool :=
  a.quelle.giiSlug == b.quelle.giiSlug && a.quelle.einheit == b.quelle.einheit &&
    a.quelle.pfad == b.quelle.pfad && a.zielSlug == b.zielSlug &&
    a.zielEinheit == b.zielEinheit && a.zielPfad == b.zielPfad

/-- Fundstelle und Ziel als lesbares Paar (für Zertifikatsaussagen). -/
def Verweis.stelle (v : Verweis) : String × String :=
  (v.quelle.giiSlug ++ " " ++ v.quelle.einheit, v.zielSlug ++ " " ++ v.zielEinheit)

/-- Gebrochene Verweise eines Rechtsstands (`zielAufgehoben` oder `zielFehlt…`). -/
def gebrochen (s : Rechtsstand) : List Verweis :=
  s.verweise.filter (fun v => istBruch (pruefeImStand s v))

/-- Fehler, die `nachher` neu hat. -/
def neuGebrochen (vorher nachher : Rechtsstand) : List Verweis :=
  (gebrochen nachher).filter (fun v => !(gebrochen vorher).any (Verweis.gleicheStelle v))

/-- Bestandsfehler, die `nachher` nicht mehr hat. -/
def behoben (vorher nachher : Rechtsstand) : List Verweis :=
  (gebrochen vorher).filter (fun v => !(gebrochen nachher).any (Verweis.gleicheStelle v))

/-! ## Zertifikat -/

structure Zertifikat where
  befundId : String
  verweis : Verweis
  status : PruefStatus
  gegenbeleg : Gegenbeleg
  hinweise : List String := []
  deriving Repr

/-! ## Allgemeine Korrektheitssätze -/

theorem partial_import_always_open :
    ∀ (idx : DokumentIndex) (enbez : String),
      idx.vollstaendig = false → pruefeVerweis idx enbez = .datenlageOffen := by
  intro idx enbez h
  simp [pruefeVerweis, h]

theorem partial_import_pfad_open :
    ∀ (idx : DokumentIndex) (enbez : String) (p : Pfad),
      idx.vollstaendig = false → pruefePfad idx enbez p = .datenlageOffen := by
  intro idx enbez p h
  simp [pruefePfad, h]

/-- Ein „fehlt“-Befund setzt Vollständigkeit voraus und schließt jeden gleichnamigen Eintrag aus. -/
theorem fehlt_sound (idx : DokumentIndex) (enbez : String)
    (h : pruefeVerweis idx enbez = .zielFehltInVollstaendigemDokument) :
    idx.vollstaendig = true ∧ ∀ e ∈ idx.einheiten, e.enbez ≠ enbez := by
  unfold pruefeVerweis at h
  by_cases hv : idx.vollstaendig = true
  · refine ⟨hv, ?_⟩
    simp only [hv, ite_true] at h
    cases hf : findeEinheit idx enbez with
    | some e =>
      rw [hf] at h
      cases hs : e.status <;> simp [hs] at h
    | none =>
      intro e he heq
      unfold findeEinheit at hf
      rw [List.find?_eq_none] at hf
      exact hf e he (by simp [heq])
  · simp [hv] at h

/-- Ein „aufgehoben“-Befund beruht auf einem tatsächlich als weggefallen indexierten Eintrag. -/
theorem aufgehoben_sound (idx : DokumentIndex) (enbez : String)
    (h : pruefeVerweis idx enbez = .zielAufgehoben) :
    ∃ e ∈ idx.einheiten, e.enbez = enbez ∧ e.status = .weggefallen := by
  unfold pruefeVerweis at h
  by_cases hv : idx.vollstaendig = true
  · simp only [hv, ite_true] at h
    cases hf : findeEinheit idx enbez with
    | none => rw [hf] at h; simp at h
    | some e =>
      rw [hf] at h
      unfold findeEinheit at hf
      have hmem := List.mem_of_find?_eq_some hf
      have hp := List.find?_some hf
      refine ⟨e, hmem, by simpa using hp, ?_⟩
      cases hs : e.status <;> simp [hs] at h ⊢
  · simp [hv] at h

theorem statisch_bleibt_offen (idx : DokumentIndex) (v : Verweis) (f : String)
    (h : v.zeitbindung = .statisch f) : pruefeVerweisIn idx v = .datenlageOffen := by
  simp [pruefeVerweisIn, h]

theorem ereignis_unentscheidbar (a : Aenderungsartikel) (tag ereignis : String)
    (h : a.inkrafttreten = .ereignisabhaengig ereignis) :
    stichtagsStatus a tag = .unentscheidbar := by
  simp [stichtagsStatus, h]

/-- Ereignisabhängige Artikel verändern den Rechtsstand an keinem Stichtag. -/
theorem anwendeBatch_ereignis_noop (s : Rechtsstand) (arts : List Aenderungsartikel) (tag : String)
    (h : ∀ a ∈ arts, ∃ e, a.inkrafttreten = .ereignisabhaengig e) :
    anwendeBatch s arts tag = s := by
  unfold anwendeBatch
  induction arts generalizing s with
  | nil => rfl
  | cons a rest ih =>
    obtain ⟨e, he⟩ := h a (List.mem_cons_self ..)
    have hs : stichtagsStatus a tag = .unentscheidbar := ereignis_unentscheidbar a tag e he
    simp only [List.foldl_cons, hs]
    exact ih s (fun b hb => h b (List.mem_cons_of_mem _ hb))

/-! ## Rückwärtsprüfung: Aufhebung trifft jeden zitierenden Verweis -/

theorem findeEinheit_aufgehoben (d : DokumentIndex) (enbez : String)
    (he : ∃ e ∈ d.einheiten, e.enbez = enbez) :
    ∃ e, findeEinheit (anwendeAufDokument d (.repealParagraf enbez)) enbez = some e ∧
      e.status = .weggefallen := by
  obtain ⟨e₀, hm, hn⟩ := he
  unfold findeEinheit anwendeAufDokument
  simp only [List.find?_map]
  have hcomp : ((fun e : EinheitEintrag => e.enbez == enbez) ∘ fun e =>
      if (e.enbez == enbez) = true then
        { e with status := EinheitStatus.weggefallen, absaetze := [] } else e) =
      fun e => e.enbez == enbez := by
    funext e
    by_cases h : e.enbez = enbez <;> simp [h]
  rw [hcomp]
  cases hf : d.einheiten.find? (fun e => e.enbez == enbez) with
  | none =>
    rw [List.find?_eq_none] at hf
    have := hf e₀ hm
    simp [hn] at this
  | some e =>
    have hp := List.find?_some hf
    have h : e.enbez = enbez := by simpa using hp
    exact ⟨_, rfl, by simp [h]⟩

/-- Wird eine Einheit eines vollständigen Dokuments aufgehoben, so lautet jeder dynamische
    Bundesrechtsverweis auf sie danach `zielAufgehoben` – unabhängig vom Pfad darunter. -/
theorem repeal_bricht_verweis (d : DokumentIndex) (enbez : String) (v : Verweis)
    (hv : d.vollstaendig = true) (he : ∃ e ∈ d.einheiten, e.enbez = enbez)
    (hz : v.zeitbindung = .dynamisch) (heb : v.zielEbene = .intern ∨ v.zielEbene = .externBund)
    (hs : v.zielSlug = d.giiSlug) (hn : v.zielEinheit = enbez) :
    pruefeVerweisIn (anwendeAufDokument d (.repealParagraf enbez)) v = .zielAufgehoben := by
  obtain ⟨e, hf, hst⟩ := findeEinheit_aufgehoben d enbez he
  have hslug : (anwendeAufDokument d (.repealParagraf enbez)).giiSlug = d.giiSlug := rfl
  have hvoll : (anwendeAufDokument d (.repealParagraf enbez)).vollstaendig = d.vollstaendig := rfl
  have hp : pruefePfad (anwendeAufDokument d (.repealParagraf enbez)) enbez v.zielPfad =
      .zielAufgehoben := by
    unfold pruefePfad
    simp [hvoll, hv, hf, hst]
  unfold pruefeVerweisIn
  rw [hz]
  rcases heb with h | h <;> simp [h, hslug, hs, hn, hp]

/-- Rückwärtsprüfung im Rechtsstand: Die Aufhebung von `enbez` in `slug` macht jeden
    dynamischen Bundesrechtsverweis auf diese Einheit – aus welchem Gesetz auch immer –
    zu `zielAufgehoben`. -/
theorem repeal_trifft_jeden_zitierenden (s : Rechtsstand) (slug enbez : String)
    (d : DokumentIndex) (v : Verweis) (hd : s.dokument slug = some d)
    (hv : d.vollstaendig = true) (he : ∃ e ∈ d.einheiten, e.enbez = enbez)
    (hz : v.zeitbindung = .dynamisch) (heb : v.zielEbene = .intern ∨ v.zielEbene = .externBund)
    (hs : v.zielSlug = slug) (hn : v.zielEinheit = enbez) :
    pruefeImStand (anwendeOp s slug (.repealParagraf enbez)) v = .zielAufgehoben := by
  have hds := List.find?_some hd
  have hslug : d.giiSlug = slug := by simpa using hds
  have hdok : (anwendeOp s slug (.repealParagraf enbez)).dokument v.zielSlug =
      some (anwendeAufDokument d (.repealParagraf enbez)) := by
    unfold anwendeOp Rechtsstand.dokument
    simp only [List.find?_map]
    have hcomp : ((fun x : DokumentIndex => x.giiSlug == v.zielSlug) ∘
        fun x => if x.giiSlug == slug then anwendeAufDokument x (.repealParagraf enbez) else x) =
        fun x => x.giiSlug == v.zielSlug := by
      funext x
      by_cases h : x.giiSlug = slug <;> simp [h, anwendeAufDokument]
    rw [hcomp, hs]
    unfold Rechtsstand.dokument at hd
    rw [hd]
    simp [hslug]
  unfold pruefeImStand
  rw [hdok]
  exact repeal_bricht_verweis d enbez v hv he hz heb (by rw [hs, hslug]) hn

end LeanRecht
