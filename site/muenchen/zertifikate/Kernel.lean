import LeanRecht.Kernel

/-!
# LeanRecht.Muenchen.Kernel

Dreistufige Prüfung Münchner Ortsrechts: Stadtrecht → Freistaat Bayern → Bund.

* `pruefeVerweisDreistufig` erweitert `pruefeVerweisIn` um Landesrecht (`ZielEbene.land`).
  Für jede andere Zielebene entscheidet sie genau wie der Bundeskern
  (`dreistufig_wie_bundeskern`). Statische oder ungeklärte Zeitbindung bleibt offen, und
  „fehlt“ gibt es nur bei nachgewiesen vollständigem Zieldokument
  (`dreistufig_fehlt_nur_vollstaendig`).
* `pruefeErlass` prüft die dynamische Nennung eines ganzen Gesetzes gegen ein kuratiertes
  Register aufgehobener Gesetze. Sie behauptet nie „fehlt“ (`erlass_nie_fehlt`), und ein
  nicht registriertes Gesetz bleibt offen.
* `dmZuEuroCent` rechnet DM-Altbeträge exakt mit dem amtlichen Kurs 1 € = 1,95583 DM um
  (kaufmännisch gerundet auf volle Cent).

Rust-Spiegel: `crates/leanrecht-muenchen/src/scan.rs` (`pruefe_dreistufig`, `pruefe_erlass`)
und `erlasse.rs` (`dm_zu_euro_cent`).
-/

namespace LeanRecht.Muenchen
open LeanRecht

/-! ## Verweise über drei Ebenen -/

/-- Wie `pruefeVerweisIn`, aber auch Landesrecht (`.land`) wird gegen den Index geprüft. -/
def pruefeVerweisDreistufig (idx : DokumentIndex) (v : Verweis) : PruefStatus :=
  match v.zeitbindung with
  | .statisch _ => .datenlageOffen
  | .unbekannt => .datenlageOffen
  | .dynamisch =>
    match v.zielEbene with
    | .intern | .externBund | .land =>
      if v.zielSlug == idx.giiSlug then pruefePfad idx v.zielEinheit v.zielPfad
      else .datenlageOffen
    | _ => .datenlageOffen

theorem dreistufig_statisch_offen (idx : DokumentIndex) (v : Verweis) (f : String)
    (h : v.zeitbindung = .statisch f) : pruefeVerweisDreistufig idx v = .datenlageOffen := by
  simp [pruefeVerweisDreistufig, h]

theorem dreistufig_unbekannt_offen (idx : DokumentIndex) (v : Verweis)
    (h : v.zeitbindung = .unbekannt) : pruefeVerweisDreistufig idx v = .datenlageOffen := by
  simp [pruefeVerweisDreistufig, h]

/-- Außerhalb des Landesrechts entscheidet die dreistufige Prüfung exakt wie der Bundeskern. -/
theorem dreistufig_wie_bundeskern (idx : DokumentIndex) (v : Verweis)
    (h : v.zielEbene ≠ .land) : pruefeVerweisDreistufig idx v = pruefeVerweisIn idx v := by
  unfold pruefeVerweisDreistufig pruefeVerweisIn
  cases hz : v.zeitbindung <;> cases he : v.zielEbene <;> simp_all

/-- Ein Verweis auf ein anderes Dokument als den geprüften Index bleibt offen. -/
theorem dreistufig_fremdes_ziel_offen (idx : DokumentIndex) (v : Verweis)
    (h : v.zielSlug ≠ idx.giiSlug) : pruefeVerweisDreistufig idx v = .datenlageOffen := by
  unfold pruefeVerweisDreistufig
  cases v.zeitbindung <;> cases v.zielEbene <;> simp [h]

/-- EU-Recht und unbekannte Ebenen werden nie entschieden. -/
theorem dreistufig_eu_offen (idx : DokumentIndex) (v : Verweis)
    (h : v.zielEbene = .eu ∨ v.zielEbene = .unbekannt) :
    pruefeVerweisDreistufig idx v = .datenlageOffen := by
  unfold pruefeVerweisDreistufig
  rcases h with h | h <;> cases v.zeitbindung <;> simp [h]

/-- Teilimport-Schutz: ohne Vollständigkeitsnachweis bleibt jeder Verweis offen. -/
theorem dreistufig_teilimport_offen (idx : DokumentIndex) (v : Verweis)
    (h : idx.vollstaendig = false) : pruefeVerweisDreistufig idx v = .datenlageOffen := by
  unfold pruefeVerweisDreistufig pruefePfad
  cases v.zeitbindung <;> cases v.zielEbene <;> simp [h]

/-- „Fehlt“ nur im nachweislich vollständigen Zieldokument und nur bei dynamischem Verweis. -/
theorem dreistufig_fehlt_nur_vollstaendig (idx : DokumentIndex) (v : Verweis)
    (h : pruefeVerweisDreistufig idx v = .zielFehltInVollstaendigemDokument) :
    idx.vollstaendig = true ∧ v.zeitbindung = .dynamisch ∧ v.zielSlug = idx.giiSlug := by
  cases hv : idx.vollstaendig
  · rw [dreistufig_teilimport_offen idx v hv] at h
    cases h
  · refine ⟨rfl, ?_, ?_⟩
    · cases hz : v.zeitbindung with
      | dynamisch => rfl
      | statisch f => rw [dreistufig_statisch_offen idx v f hz] at h; cases h
      | unbekannt => rw [dreistufig_unbekannt_offen idx v hz] at h; cases h
    · apply Classical.byContradiction
      intro hs
      rw [dreistufig_fremdes_ziel_offen idx v hs] at h
      cases h

/-! ## Dynamische Nennung ganzer Gesetze -/

/-- Eintrag im kuratierten Register aufgehobener Gesetze; `aufgehobenAb` als JJJJMMTT. -/
structure ErlassEintrag where
  id : String
  name : String
  aufgehobenAb : Option Nat
  nachfolger : String
  deriving Repr

/-- Nennung eines ganzen Gesetzes („nach dem Bayerischen Meldegesetz“) im Ortsrecht. -/
structure ErlassNennung where
  quelle : NormOrt
  zitat : String
  erlassId : String
  zeitbindung : Zeitbindung
  deriving Repr

def findeErlass (reg : List ErlassEintrag) (id : String) : Option ErlassEintrag :=
  reg.find? (fun e => e.id == id)

/-- Stichtagsprüfung einer Gesetzesnennung. Nicht registrierte Gesetze und Einträge ohne
Aufhebungsdatum bleiben offen; „fehlt“ kommt nie vor. -/
def pruefeErlass (reg : List ErlassEintrag) (stichtag : Nat) (n : ErlassNennung) : PruefStatus :=
  match n.zeitbindung with
  | .dynamisch =>
    match findeErlass reg n.erlassId with
    | none => .datenlageOffen
    | some e =>
      match e.aufgehobenAb with
      | some d => if d ≤ stichtag then .zielAufgehoben else .zielVorhanden
      | none => .datenlageOffen
  | _ => .datenlageOffen

theorem erlass_nie_fehlt (reg : List ErlassEintrag) (s : Nat) (n : ErlassNennung) :
    pruefeErlass reg s n ≠ .zielFehltInVollstaendigemDokument := by
  unfold pruefeErlass
  split
  · split
    · simp
    · split
      · split <;> simp
      · simp
  · simp

theorem erlass_statisch_offen (reg : List ErlassEintrag) (s : Nat) (n : ErlassNennung)
    (f : String) (h : n.zeitbindung = .statisch f) : pruefeErlass reg s n = .datenlageOffen := by
  simp [pruefeErlass, h]

theorem erlass_unbekannt_offen (reg : List ErlassEintrag) (s : Nat) (n : ErlassNennung)
    (h : n.zeitbindung = .unbekannt) : pruefeErlass reg s n = .datenlageOffen := by
  simp [pruefeErlass, h]

theorem erlass_unregistriert_offen (reg : List ErlassEintrag) (s : Nat) (n : ErlassNennung)
    (h : findeErlass reg n.erlassId = none) : pruefeErlass reg s n = .datenlageOffen := by
  unfold pruefeErlass
  cases n.zeitbindung <;> simp [h]

/-- Eine Aufhebung bleibt bestehen: wer am Stichtag `s₁` aufgehoben ist, ist es an jedem
späteren Stichtag auch. -/
theorem erlass_aufhebung_bleibt (reg : List ErlassEintrag) (s₁ s₂ : Nat) (n : ErlassNennung)
    (h : pruefeErlass reg s₁ n = .zielAufgehoben) (hs : s₁ ≤ s₂) :
    pruefeErlass reg s₂ n = .zielAufgehoben := by
  unfold pruefeErlass at *
  cases hz : n.zeitbindung <;> simp [hz] at h ⊢
  cases hf : findeErlass reg n.erlassId <;> simp [hf] at h ⊢
  rename_i e
  cases hd : e.aufgehobenAb <;> simp [hd] at h ⊢
  omega

/-! ## DM-Altbeträge -/

/-- DM-Pfennig → Euro-Cent zum amtlichen Kurs 1 € = 1,95583 DM, kaufmännisch gerundet:
`⌊(c · 100 000 · 2 + 195 583) / (2 · 195 583)⌋`. -/
def dmZuEuroCent (c : Nat) : Nat := (c * 100000 * 2 + 195583) / (2 * 195583)

/-- Rundungsschranke: der Eurobetrag liegt höchstens einen halben Cent neben dem exakten Wert. -/
theorem dm_rundung (c : Nat) :
    391166 * dmZuEuroCent c ≤ 200000 * c + 195583 ∧
      200000 * c + 195583 < 391166 * (dmZuEuroCent c + 1) := by
  unfold dmZuEuroCent
  omega

theorem dm_monoton (c₁ c₂ : Nat) (h : c₁ ≤ c₂) : dmZuEuroCent c₁ ≤ dmZuEuroCent c₂ := by
  unfold dmZuEuroCent
  omega

/-- 100 000 DM (Bußgeldhöchstbetrag alter Fassungen) = 51 129,19 €. -/
theorem dm_100000 : dmZuEuroCent 10000000 = 5112919 := by decide +kernel

/-- 1 000 DM = 511,29 €; 5 DM = 2,56 €. -/
theorem dm_beispiele : dmZuEuroCent 100000 = 51129 ∧ dmZuEuroCent 500 = 256 := by
  decide +kernel

end LeanRecht.Muenchen
