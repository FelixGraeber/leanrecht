/-!
# Zweitwohnungsteuer München mit Art. 3 Abs. 3 BayKAG

Formalisiert die Zweitwohnungsteuersatzung der Landeshauptstadt München (ZwStS,
Stadtrecht Nr. 997, `data/muenchen/ortsrecht/0997.md`, SHA-256 `ffac5b4a…dc28`) zusammen mit
der Einkommensgrenze des Art. 3 Abs. 3 BayKAG (`data/bayern/baykag/art-003.md`,
SHA-256 `b519dec9…afc`). Exakte Ganzzahlarithmetik:

* Mieten und Einkünfte in **Cent**, die Bemessungsgrundlage in **vollen Euro** (§ 4 Abs. 4),
  die Jahressteuer in Cent (p % von B Euro sind genau p·B Cent), Teiljahresbeträge in
  **Viertelcent** (p·B·m/12 Cent = (p/3)·B·m Viertelcent für p ∈ {9, 18}, ohne Rundung).

**Steuerjahr.** § 5 ZwStS galt in der Ursprungsfassung vom 22.12.2006 mit **9 v. H.**
(Stadtrecht Nr. 997, Version 1: https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/997/version1/0.html);
die Änderungssatzung vom 06.07.2021 (MüABl. S. 524) setzt **18 v. H.** mit Wirkung zum
**01.01.2022** (geltende Fassung, „Fassung gültig ab: 2022-01-01“). `steuersatzProzent jahr`
bildet genau diesen Wechsel ab. Alle übrigen Regeln (§ 4, § 6, Art. 3 Abs. 3 BayKAG) sind in der
am Stichtag 14.12.2026 geltenden Fassung modelliert; frühere Fassungen des Art. 3 Abs. 3 BayKAG
(Einkommensgrenzen) sind nicht Gegenstand dieses Moduls.

Wörtliche Grundlagen (Byte-genau geprüft von `leanrecht-muenchen::zweitwohnungsteuer::belege`):

* § 4 Abs. 2 ZwStS: „gilt als Nettokaltmiete die um einen Abzug von 10 % verminderte
  Bruttokaltmiete“ bzw. „… von 20 % verminderte Bruttowarmmiete“.
* § 4 Abs. 4 ZwStS: „Die Bemessungsgrundlage ist auf volle Euro abzurunden.“
* § 5 ZwStS: „Die Steuer beträgt jährlich 18 v.H. der Bemessungsgrundlage.“ (seit 2022; zuvor 9 v.H.)
* § 6 Abs. 1–3 ZwStS: Teil des Kalenderjahres; Beginn am ersten Tag des Folgemonats;
  Ende mit Ablauf des Monats, in dem die Zweitwohnungseigenschaft entfällt. Die
  Folgemonatsregel gilt auch für einen Eintritt am Monatsersten; das VG München hat genau diesen
  Grenzfall gebilligt (Urteil M 10 K 21.1982 u. a., Rn. 3 und 40: Mietbeginn 1. Juli,
  Steuerbeginn 1. August), siehe `vg_muenchen_folgemonat`.
* § 11 ZwStS: für 2006 Besteuerungszeitraum Februar bis Dezember, „Der Jahresbetrag beträgt 11/12
  der sich aus §§ 4 und 5 ergebenden Beträge.“ — mit dem damaligen Satz von 9 %:
  12 000 € · 9 % · 11/12 = **990 €** (`paragraph11_beispiel`).
* Art. 3 Abs. 3 Sätze 2–8 BayKAG: keine Steuer bis 29 000 € (Ehegatten/Lebenspartner
  37 000 €); darüber höchstens ein Drittel des Überschusses; nur auf Antrag.

**`antrag = true` bedeutet einen fristgerechten Antrag** nach Art. 3 Abs. 3 Satz 7 BayKAG
(gestellt bis zum Ende des Kalendermonats, der auf das Steuerjahr folgt). Die Frist selbst, die
Prognose der Einkünfte des Steuerjahres (Satz 5, hier nur als Vergleich in `massgeblich`) und
der Vorbehalt der Nachforderung (Satz 8) modelliert dieses Modul nicht; ein verspäteter Antrag
ist hier `antrag = false`.

Ergebnis: Art. 3 Abs. 3 BayKAG hat **keine Klippe**. Die festgesetzte Steuer steigt ab der
Grenze mit höchstens einem Drittel des Mehreinkommens (`gleitender_einstieg`) und erreicht
die volle Steuer genau bei `Grenze + 3 · Steuer` (`volle_steuer_ab`, `unter_schwelle_gemindert`).
Rust-Spiegel: `crates/leanrecht-muenchen/src/zweitwohnungsteuer.rs`; `gitter_bitgleich`
beweist alle Gitterpunkte gegen die von Rust erzeugte Tabelle.
-/

namespace LeanRecht.Muenchen.Zweitwohnungsteuer

/-! ## § 4 ZwStS: Bemessungsgrundlage -/

inductive Mietart where
  /-- § 4 Abs. 1: Jahresnettokaltmiete. -/
  | nettokalt
  /-- § 4 Abs. 2 Satz 1: Bruttokaltmiete, Abzug 10 %. -/
  | bruttokalt
  /-- § 4 Abs. 2 Satz 2: Bruttowarmmiete, Abzug 20 %. -/
  | bruttowarm
  deriving DecidableEq, Repr

def Mietart.code : Mietart → Nat
  | .nettokalt => 0
  | .bruttokalt => 1
  | .bruttowarm => 2

/-- Anteil der Miete in Prozent, der als Nettokaltmiete gilt. -/
def Mietart.prozent : Mietart → Nat
  | .nettokalt => 100
  | .bruttokalt => 90
  | .bruttowarm => 80

/-- § 4 Abs. 1, 2, 4: volle Euro, abgerundet, aus der Jahresmiete in Cent. -/
def bemessung (a : Mietart) (jahresmieteCent : Nat) : Nat :=
  jahresmieteCent * a.prozent / 10000

/-! ## § 5 ZwStS: Steuersatz nach Steuerjahr -/

/-- § 5 ZwStS: 9 v. H. für die Steuerjahre bis 2021 (Ursprungsfassung 2006), 18 v. H. ab dem
Steuerjahr 2022 (Änderungssatzung vom 06.07.2021, gültig ab 01.01.2022). -/
def steuersatzProzent (jahr : Nat) : Nat := if jahr < 2022 then 9 else 18

/-- § 5: p v. H. der Bemessungsgrundlage, in Cent (p % von B Euro sind genau p·B Cent). -/
def jahressteuer (jahr bemessungEuro : Nat) : Nat := steuersatzProzent jahr * bemessungEuro

/-! ## § 6 und § 11 ZwStS: Monate der Steuerpflicht -/

/-- § 6 Abs. 2 ZwStS: erster Monat der Steuerpflicht. Sonst 01.01. bzw. der Folgemonat des
Eintritts; § 11 für 2006: frühestens Februar („Die Steuerpflicht entsteht am 01. Februar“). -/
def beginn (jahr : Nat) (eintritt : Option (Nat × Nat)) : Nat :=
  if jahr = 2006 then
    match eintritt with
    | none => 2
    | some (m, t) => if m < 2 ∨ (m = 2 ∧ t = 1) then 2 else m + 1
  else
    match eintritt with
    | none => 1
    | some (m, t) => if m = 1 ∧ t = 1 then 1 else m + 1

/-- § 6 Abs. 2 und 3: Monate der Steuerpflicht im Kalenderjahr. `eintritt` = (Monat, Tag) des
Eintritts (`none` = schon vor dem Jahr), `wegfall` = Monat des Wegfalls (`none` = besteht fort). -/
def monate (jahr : Nat) (eintritt : Option (Nat × Nat)) (wegfall : Option Nat) : Nat :=
  let b := beginn jahr eintritt
  let ende := wegfall.getD 12
  if b ≤ ende then ende + 1 - b else 0

/-- § 6 Abs. 1 Satz 3 (und § 11): Teiljahresbetrag in Viertelcent, p·B·m/12 Cent exakt. -/
def teilsteuerViertelcent (jahr bemessungEuro monate : Nat) : Nat :=
  steuersatzProzent jahr / 3 * (bemessungEuro * monate)

/-! ## Art. 3 Abs. 3 BayKAG: Einkommensgrenze -/

/-- Sätze 2 und 3: 29 000 € bzw. 37 000 € (Ehegatten, Lebenspartner), in Cent. -/
def grenze (gemeinsam : Bool) : Nat := if gemeinsam then 3700000 else 2900000

/-- Sätze 4 und 5: Einkünfte des vorletzten Jahres plus nicht steuerpflichtiger Rentenanteil,
oder die voraussichtlich niedrigeren des Steuerjahres. -/
def massgeblich (vorletztes zuschlag : Nat) (steuerjahr : Option (Nat × Nat)) : Nat :=
  match steuerjahr with
  | some (e, z) => if e + z < vorletztes + zuschlag then e + z else vorletztes + zuschlag
  | none => vorletztes + zuschlag

/-- Satz 6: größter Cent-Betrag, der ein Drittel des Überschusses nicht übersteigt. -/
def kappung (einkuenfte grenze : Nat) : Nat := (einkuenfte - grenze) / 3

/-- Sätze 2–7: festgesetzte Steuer in Cent. `antrag = true` heißt **fristgerechter** Antrag
(Satz 7: bis zum Ende des Kalendermonats, der auf das Steuerjahr folgt); ohne ihn keine
Milderung. -/
def festgesetzt (antrag : Bool) (steuer einkuenfte grenze : Nat) : Nat :=
  if antrag = false then steuer
  else if einkuenfte ≤ grenze then 0
  else min steuer (kappung einkuenfte grenze)

/-- Dieselbe Festsetzung für einen Teiljahresbetrag in Viertelcent; die Kappung bleibt der
größte Cent-Betrag (Satz 6). -/
def festgesetztViertel (antrag : Bool) (teilViertel einkuenfte grenze : Nat) : Nat :=
  if antrag = false then teilViertel
  else if einkuenfte ≤ grenze then 0
  else min teilViertel (4 * kappung einkuenfte grenze)

/-! ## Sätze über § 4 und § 5 ZwStS -/

/-- § 4 Abs. 4: B ist abgerundet — B volle Euro liegen nicht über der geminderten Miete, B + 1
schon. -/
theorem bemessung_abgerundet (a : Mietart) (m : Nat) :
    10000 * bemessung a m ≤ m * a.prozent ∧ m * a.prozent < 10000 * (bemessung a m + 1) := by
  cases a <;> simp only [bemessung, Mietart.prozent] <;> omega

/-- § 4 Abs. 4: B ist der größte volle Eurobetrag unterhalb der geminderten Miete. -/
theorem bemessung_maximal (a : Mietart) (m k : Nat) (h : 10000 * k ≤ m * a.prozent) :
    k ≤ bemessung a m := by
  cases a <;> simp only [bemessung, Mietart.prozent] at * <;> omega

/-- § 4 Abs. 2: bei gleicher Miete gilt Bruttowarm ≤ Bruttokalt ≤ Nettokalt. -/
theorem abzug_reihenfolge (m : Nat) :
    bemessung .bruttowarm m ≤ bemessung .bruttokalt m ∧
      bemessung .bruttokalt m ≤ bemessung .nettokalt m := by
  simp only [bemessung, Mietart.prozent]
  omega

theorem bemessung_monoton (a : Mietart) (m₁ m₂ : Nat) (h : m₁ ≤ m₂) :
    bemessung a m₁ ≤ bemessung a m₂ := by
  cases a <;> simp only [bemessung, Mietart.prozent] <;> omega

/-- Nettokaltmiete: keine Rundungsverluste über einen Euro hinaus. -/
theorem bemessung_nettokalt_euro (m : Nat) : bemessung .nettokalt m = m / 100 := by
  simp only [bemessung, Mietart.prozent]
  omega

/-- § 5: 9 v. H. bis 2021, 18 v. H. ab 2022. -/
theorem steuersatz_werte :
    steuersatzProzent 2006 = 9 ∧ steuersatzProzent 2021 = 9 ∧ steuersatzProzent 2022 = 18 ∧
      steuersatzProzent 2026 = 18 := by decide

theorem steuersatz_vor_2022 (j : Nat) (h : j < 2022) : steuersatzProzent j = 9 := by
  simp [steuersatzProzent, h]

theorem steuersatz_ab_2022 (j : Nat) (h : 2022 ≤ j) : steuersatzProzent j = 18 := by
  simp [steuersatzProzent, Nat.not_lt.mpr h]

/-- Der Satzwechsel zum 01.01.2022 verdoppelt die Jahressteuer bei gleicher Bemessung. -/
theorem satzwechsel_verdoppelt (b : Nat) : jahressteuer 2022 b = 2 * jahressteuer 2021 b := by
  simp [jahressteuer, steuersatzProzent] <;> omega

/-- 12 000 € Bemessungsgrundlage: 1 080 € im Steuerjahr 2021, 2 160 € ab 2022. -/
theorem beispiel_satzwechsel_2021_2022 :
    jahressteuer 2021 12000 = 108000 ∧ jahressteuer 2022 12000 = 216000 := by decide

/-- § 5: p % von B Euro sind exakt p·B Cent — keine weitere Rundung. -/
theorem jahressteuer_exakt (j b : Nat) :
    100 * jahressteuer j b = steuersatzProzent j * (100 * b) := by
  unfold jahressteuer steuersatzProzent
  split <;> omega

theorem jahressteuer_monoton (j b₁ b₂ : Nat) (h : b₁ ≤ b₂) :
    jahressteuer j b₁ ≤ jahressteuer j b₂ := by
  unfold jahressteuer steuersatzProzent
  split <;> omega

/-- Die Jahressteuer ist in jedem Steuerjahr höchstens 18 % der (ungeminderten) Jahresmiete. -/
theorem jahressteuer_schranke (j : Nat) (a : Mietart) (m : Nat) :
    100 * jahressteuer j (bemessung a m) ≤ 18 * m := by
  cases a <;> simp only [jahressteuer, steuersatzProzent, bemessung, Mietart.prozent] <;>
    split <;> omega

/-! ## Sätze über § 6 und § 11 ZwStS -/

theorem beginn_pos (j : Nat) (e : Option (Nat × Nat)) : 1 ≤ beginn j e := by
  unfold beginn
  split <;> split <;> (try split) <;> omega

theorem monate_hoechstens_zwoelf (j : Nat) (e : Option (Nat × Nat)) (w : Option Nat)
    (hw : ∀ x, w = some x → x ≤ 12) : monate j e w ≤ 12 := by
  have hb := beginn_pos j e
  have hende : w.getD 12 ≤ 12 := by
    cases w with
    | none => simp
    | some x => simpa using hw x rfl
  unfold monate
  simp only
  split <;> omega

theorem monate_ganzes_jahr : monate 2026 none none = 12 := by decide

/-- § 6 Abs. 2 Satz 1: Eintritt am 01.01. zählt den Januar mit. -/
theorem monate_eintritt_neujahr : monate 2026 (some (1, 1)) none = 12 := by decide

/-- § 6 Abs. 2 Satz 2: Eintritt am 15.03. → Pflicht ab 01.04., also neun Monate. -/
theorem monate_eintritt_maerz : monate 2026 (some (3, 15)) none = 9 := by decide

/-- Auch ein Eintritt am Monatsersten (nach dem 01.01.) zählt erst ab dem Folgemonat. -/
theorem monate_eintritt_monatserster : monate 2026 (some (3, 1)) none = 9 := by decide

/-- VG München, M 10 K 21.1982 u. a. (Rn. 3 und 40): Mietbeginn am 1. Juli, Steuerpflicht ab
1. August — fünf Monate (August bis Dezember). -/
theorem vg_muenchen_folgemonat : beginn 2021 (some (7, 1)) = 8 ∧ monate 2021 (some (7, 1)) none = 5 := by
  decide

/-- § 6 Abs. 3: Wegfall im Juni → Januar bis Juni. -/
theorem monate_wegfall_juni : monate 2026 none (some 6) = 6 := by decide

/-- Eintritt im Dezember: keine Steuerpflicht mehr in diesem Jahr. -/
theorem monate_eintritt_dezember : monate 2026 (some (12, 2)) none = 0 := by decide

/-- § 11 Satz 2 und 3: 2006 umfasst der Besteuerungszeitraum Februar bis Dezember. -/
theorem monate_2006 : monate 2006 none none = 11 ∧ monate 2006 (some (2, 1)) none = 11 ∧
    monate 2006 (some (3, 15)) none = 9 := by decide

/-- Umordnung des Produkts für `teilsteuer_exakt` (Kommutativ- und Assoziativgesetz). -/
theorem teilsteuer_umordnen (k b m : Nat) : m * (4 * (k * b)) = 4 * k * (b * m) := by
  simp only [Nat.mul_comm, Nat.mul_assoc, Nat.mul_left_comm]

/-- § 6 Abs. 1 Satz 3: der Teiljahresbetrag ist exakt m/12 der Jahressteuer (in Viertelcent). -/
theorem teilsteuer_exakt (j b m : Nat) :
    12 * teilsteuerViertelcent j b m = m * (4 * jahressteuer j b) := by
  unfold teilsteuerViertelcent jahressteuer
  rw [teilsteuer_umordnen]
  unfold steuersatzProzent
  split <;> omega

theorem teilsteuer_volles_jahr (j b : Nat) :
    teilsteuerViertelcent j b 12 = 4 * jahressteuer j b := by
  have := teilsteuer_exakt j b 12
  omega

/-- § 11 Satz 4 ZwStS (Jahr 2006): 11/12 des Jahresbetrags, exakt. -/
theorem paragraph11_elf_zwoelftel (b : Nat) :
    12 * teilsteuerViertelcent 2006 b (monate 2006 none none) = 11 * (4 * jahressteuer 2006 b) :=
  teilsteuer_exakt 2006 b 11

/-- 2006 galten 9 %: 12 000 € · 9 % · 11/12 = 990 € (396 000 Viertelcent) — nicht 1 980 €. -/
theorem paragraph11_beispiel :
    teilsteuerViertelcent 2006 12000 (monate 2006 none none) = 4 * 99000 ∧
      teilsteuerViertelcent 2006 12000 (monate 2006 none none) ≠ 4 * 198000 := by decide

theorem teilsteuer_monoton (j b m₁ m₂ : Nat) (h : m₁ ≤ m₂) :
    teilsteuerViertelcent j b m₁ ≤ teilsteuerViertelcent j b m₂ :=
  Nat.mul_le_mul_left _ (Nat.mul_le_mul_left _ h)

/-! ## Sätze über Art. 3 Abs. 3 BayKAG -/

theorem grenzwerte : grenze false = 2900000 ∧ grenze true = 3700000 := by decide

/-- Satz 7: ohne (fristgerechten) Antrag gibt es keine Milderung. -/
theorem ohne_antrag_volle_steuer (s e g : Nat) : festgesetzt false s e g = s := by
  simp [festgesetzt]

/-- Satz 2: bis zur Grenze (einschließlich) wird keine Steuer erhoben. -/
theorem keine_steuer_bis_grenze (s e g : Nat) (h : e ≤ g) : festgesetzt true s e g = 0 := by
  simp [festgesetzt, h]

/-- Die Milderung erhöht die Steuer nie. -/
theorem festgesetzt_hoechstens_steuer (a : Bool) (s e g : Nat) : festgesetzt a s e g ≤ s := by
  unfold festgesetzt
  split
  · exact Nat.le_refl s
  · split
    · exact Nat.zero_le s
    · exact Nat.min_le_left _ _

/-- Satz 6: höchstens ein Drittel des Überschusses. -/
theorem festgesetzt_hoechstens_drittel (s e g : Nat) :
    3 * festgesetzt true s e g ≤ e - g := by
  unfold festgesetzt kappung
  simp only [Bool.true_eq_false, ↓reduceIte]
  split
  · omega
  · have := Nat.min_le_right s ((e - g) / 3)
    omega

/-- Satz 6: die Kappung ist der größte Cent-Betrag, der ein Drittel nicht übersteigt. -/
theorem kappung_maximal (e g : Nat) :
    3 * kappung e g ≤ e - g ∧ e - g < 3 * (kappung e g + 1) := by
  unfold kappung
  omega

/-- Monotonie: mehr Einkünfte führen nie zu weniger Steuer. -/
theorem festgesetzt_monoton (a : Bool) (s g e₁ e₂ : Nat) (h : e₁ ≤ e₂) :
    festgesetzt a s e₁ g ≤ festgesetzt a s e₂ g := by
  unfold festgesetzt kappung
  cases a
  · simp
  · simp only [Bool.true_eq_false, ↓reduceIte]
    split <;> split
    · exact Nat.le_refl 0
    · exact Nat.zero_le _
    · omega
    · have h1 := Nat.min_le_left s ((e₁ - g) / 3)
      have h2 := Nat.min_le_right s ((e₁ - g) / 3)
      have h3 : min s ((e₁ - g) / 3) ≤ min s ((e₂ - g) / 3) := by
        rw [Nat.le_min]
        exact ⟨h1, Nat.le_trans h2 (by omega)⟩
      exact h3

/-- Gleitender Einstieg statt Klippe: `d` Cent mehr Einkünfte erhöhen die Steuer um höchstens
⌈d/3⌉ Cent (genauer: `3 · Δ ≤ d + 2`). -/
theorem gleitender_einstieg (s g e d : Nat) :
    3 * festgesetzt true s (e + d) g ≤ 3 * festgesetzt true s e g + d + 2 := by
  unfold festgesetzt kappung
  simp only [Bool.true_eq_false, ↓reduceIte]
  split <;> split
  · omega
  · omega
  · have := Nat.min_le_right s ((e + d - g) / 3)
    omega
  · rcases Nat.le_total s ((e - g) / 3) with hs | hs
    · rw [Nat.min_eq_left hs]
      have := Nat.min_le_left s ((e + d - g) / 3)
      omega
    · rw [Nat.min_eq_right hs]
      have := Nat.min_le_right s ((e + d - g) / 3)
      omega

/-- Stetigkeit an der Grenze: knapp darüber ist die Steuer höchstens ein Drittel des
Überschusses — kein Sprung von 0 auf die volle Steuer. -/
theorem stetig_an_grenze (s g d : Nat) : festgesetzt true s (g + d) g ≤ d / 3 := by
  have := festgesetzt_hoechstens_drittel s (g + d) g
  omega

/-- Exakter Übergang: ab `Grenze + 3 · Steuer` gilt die volle Steuer … -/
theorem volle_steuer_ab (s g e : Nat) (hs : 0 < s) (h : g + 3 * s ≤ e) :
    festgesetzt true s e g = s := by
  unfold festgesetzt kappung
  simp only [Bool.true_eq_false, ↓reduceIte]
  have hne : ¬ e ≤ g := by omega
  simp only [hne, ↓reduceIte]
  exact Nat.min_eq_left (by omega)

/-- … und knapp darunter ist sie (auf Antrag) echt gemindert. -/
theorem unter_schwelle_gemindert (s g e : Nat) (hs : 0 < s) (h : e < g + 3 * s) :
    festgesetzt true s e g < s := by
  have := festgesetzt_hoechstens_drittel s e g
  have hk := festgesetzt_hoechstens_steuer true s e g
  omega

/-- Für das ganze Jahr ist die Festsetzung in Viertelcent genau das Vierfache der in Cent. -/
theorem festgesetztViertel_ganzjahr (a : Bool) (s e g : Nat) :
    festgesetztViertel a (4 * s) e g = 4 * festgesetzt a s e g := by
  unfold festgesetztViertel festgesetzt
  cases a
  · simp
  · simp only [Bool.true_eq_false, ↓reduceIte]
    split
    · rfl
    · rw [Nat.min_def, Nat.min_def]
      split <;> split <;> omega

/-- Satz 5 kann die maßgeblichen Einkünfte nur senken. -/
theorem massgeblich_hoechstens_vorletztes (v z : Nat) (sj : Option (Nat × Nat)) :
    massgeblich v z sj ≤ v + z := by
  unfold massgeblich
  split
  · split <;> omega
  · exact Nat.le_refl _

theorem massgeblich_niedrigeres_steuerjahr (v z e z' : Nat) (h : e + z' < v + z) :
    massgeblich v z (some (e, z')) = e + z' := by
  simp [massgeblich, h]

/-! ## Zusammengesetzte Rechnung und konkrete Beispiele -/

/-- Steuer für eine Monatsmiete (Cent) über das ganze Jahr, mit Art. 3 Abs. 3 BayKAG, in Cent. -/
def steuerJahr (jahr : Nat) (a : Mietart) (monatsmieteCent : Nat) (gemeinsam : Bool)
    (einkuenfteCent : Nat) (antrag : Bool) : Nat :=
  festgesetzt antrag (jahressteuer jahr (bemessung a (12 * monatsmieteCent))) einkuenfteCent
    (grenze gemeinsam)

/-- Steuer für ein (Teil-)Jahr nach § 6 in Viertelcent — das, was der Rechner auf
leanrecht.de/muenchen/ zeigt. -/
def steuerViertel (jahr : Nat) (a : Mietart) (monatsmieteCent : Nat) (gemeinsam : Bool)
    (einkuenfteCent : Nat) (antrag : Bool) (eintritt : Option (Nat × Nat))
    (wegfall : Option Nat) : Nat :=
  festgesetztViertel antrag
    (teilsteuerViertelcent jahr (bemessung a (12 * monatsmieteCent)) (monate jahr eintritt wegfall))
    einkuenfteCent (grenze gemeinsam)

/-- Ganzjährig (außer im Sonderjahr 2006) stimmen Teiljahres- und Jahresrechnung überein. -/
theorem steuerViertel_ganzjahr (j : Nat) (hj : j ≠ 2006) (a : Mietart) (m : Nat) (g : Bool)
    (e : Nat) (an : Bool) : steuerViertel j a m g e an none none = 4 * steuerJahr j a m g e an := by
  have hm : monate j none none = 12 := by simp [monate, beginn, hj]
  unfold steuerViertel steuerJahr
  rw [hm, teilsteuer_volles_jahr, festgesetztViertel_ganzjahr]

/-- 1 000 € Nettokaltmiete im Monat: B = 12 000 €, Steuer 2 160 € (seit 2022). -/
theorem beispiel_nettokalt :
    bemessung .nettokalt 1200000 = 12000 ∧ jahressteuer 2026 12000 = 216000 := by decide

/-- 1 111,11 € Bruttokaltmiete: 13 333,32 € · 0,9 = 11 999,988 € → 11 999 € (§ 4 Abs. 4). -/
theorem beispiel_bruttokalt_abrundung :
    bemessung .bruttokalt 1333332 = 11999 ∧ jahressteuer 2026 11999 = 215982 := by decide

/-- 1 250 € Bruttowarmmiete: 15 000 € · 0,8 = 12 000 €. -/
theorem beispiel_bruttowarm : bemessung .bruttowarm 1500000 = 12000 := by decide

/-- Ledig, 32 000 €: höchstens (32 000 − 29 000) / 3 = 1 000 €. -/
theorem beispiel_ledig_32000 :
    steuerJahr 2026 .nettokalt 100000 false 3200000 true = 100000 := by decide

/-- Schwelle der vollen Steuer ab 2022: 29 000 € + 3 · 2 160 € = 35 480 €. -/
theorem beispiel_schwelle_35480 :
    steuerJahr 2026 .nettokalt 100000 false 3548000 true = 216000 ∧
      steuerJahr 2026 .nettokalt 100000 false 3547999 true = 215999 := by decide

/-- Schwelle der vollen Steuer 2021 (9 %): 29 000 € + 3 · 1 080 € = 32 240 €. -/
theorem beispiel_schwelle_2021_32240 :
    steuerJahr 2021 .nettokalt 100000 false 3224000 true = 108000 ∧
      steuerJahr 2021 .nettokalt 100000 false 3223999 true = 107999 := by decide

/-- Ehegatten, 40 000 €: (40 000 − 37 000) / 3 = 1 000 €. -/
theorem beispiel_ehegatten_40000 :
    steuerJahr 2026 .nettokalt 100000 true 4000000 true = 100000 := by decide

/-- Ohne fristgerechten Antrag: volle Steuer trotz 20 000 € Einkünften. -/
theorem beispiel_ohne_antrag :
    steuerJahr 2026 .nettokalt 100000 false 2000000 false = 216000 := by decide

/-- An der Grenze: 0, 0, 0 und dann 1 Cent — keine Klippe. -/
theorem beispiel_keine_klippe :
    festgesetzt true 216000 2900000 2900000 = 0 ∧ festgesetzt true 216000 2900002 2900000 = 0 ∧
      festgesetzt true 216000 2900003 2900000 = 1 := by decide

/-- Teiljahr: Einzug 1. Juli 2026, 1 000 € Nettokalt, 33 000 € Einkünfte, Antrag: 5/12 von
2 160 € = 900 € liegen unter der Kappung von 1 333,33 €. -/
theorem beispiel_teiljahr_juli :
    steuerViertel 2026 .nettokalt 100000 false 3300000 true (some (7, 1)) none = 4 * 90000 := by
  decide

/-! ## Bit-Gleichheit mit dem Rust-Spiegel -/

def jahre : List Nat := [2006, 2021, 2022]
def mietarten : List Mietart := [.nettokalt, .bruttokalt, .bruttowarm]
def monatsmieten : List Nat := [83333, 100000, 111111]
def einkuenfteEuro : List Nat := [29000, 29001, 32000, 35480, 37000, 40000, 100000]
/-- Eintritt: `none` (schon vor dem Jahr) und 1. Juli (VG München). -/
def eintritte : List (Option (Nat × Nat)) := [none, some (7, 1)]

def eintrittCode : Option (Nat × Nat) → Nat
  | none => 0
  | some (m, t) => 100 * m + t

/-- `[jahr, art, monatsmiete, gemeinsam, einkünfte, antrag, eintritt, B, Jahressteuer, Monate,
Teilbetrag (Viertelcent), festgesetzt (Viertelcent)]`. -/
def gitterzeile (j : Nat) (a : Mietart) (m : Nat) (g : Bool) (e : Nat) (an : Bool)
    (ein : Option (Nat × Nat)) : List Nat :=
  let b := bemessung a (12 * m)
  let s := jahressteuer j b
  let mo := monate j ein none
  let t := teilsteuerViertelcent j b mo
  [j, a.code, m, if g then 1 else 0, e, if an then 1 else 0, eintrittCode ein, b, s, mo, t,
    festgesetztViertel an t e (grenze g)]

def gitter : List (List Nat) :=
  jahre.flatMap fun j => mietarten.flatMap fun a => monatsmieten.flatMap fun m =>
    [false, true].flatMap fun g => einkuenfteEuro.flatMap fun e =>
      [false, true].flatMap fun an => eintritte.map fun ein => gitterzeile j a m g (e * 100) an ein

-- Von `cargo test -p leanrecht-muenchen -- --ignored tabelle_schreiben` erzeugt.
set_option maxRecDepth 10000 in
-- BEGIN tabelleZwSt
def tabelleZwSt : List (List Nat) := [
  [2006, 0, 83333, 0, 2900000, 0, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 0, 2900000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 0, 2900000, 1, 0, 9999, 89991, 11, 329967, 0],
  [2006, 0, 83333, 0, 2900000, 1, 701, 9999, 89991, 5, 149985, 0],
  [2006, 0, 83333, 0, 2900100, 0, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 0, 2900100, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 0, 2900100, 1, 0, 9999, 89991, 11, 329967, 132],
  [2006, 0, 83333, 0, 2900100, 1, 701, 9999, 89991, 5, 149985, 132],
  [2006, 0, 83333, 0, 3200000, 0, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 0, 3200000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 0, 3200000, 1, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 0, 3200000, 1, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 0, 3548000, 0, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 0, 3548000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 0, 3548000, 1, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 0, 3548000, 1, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 0, 3700000, 0, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 0, 3700000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 0, 3700000, 1, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 0, 3700000, 1, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 0, 4000000, 0, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 0, 4000000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 0, 4000000, 1, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 0, 4000000, 1, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 0, 10000000, 0, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 0, 10000000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 0, 10000000, 1, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 0, 10000000, 1, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 1, 2900000, 0, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 1, 2900000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 1, 2900000, 1, 0, 9999, 89991, 11, 329967, 0],
  [2006, 0, 83333, 1, 2900000, 1, 701, 9999, 89991, 5, 149985, 0],
  [2006, 0, 83333, 1, 2900100, 0, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 1, 2900100, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 1, 2900100, 1, 0, 9999, 89991, 11, 329967, 0],
  [2006, 0, 83333, 1, 2900100, 1, 701, 9999, 89991, 5, 149985, 0],
  [2006, 0, 83333, 1, 3200000, 0, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 1, 3200000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 1, 3200000, 1, 0, 9999, 89991, 11, 329967, 0],
  [2006, 0, 83333, 1, 3200000, 1, 701, 9999, 89991, 5, 149985, 0],
  [2006, 0, 83333, 1, 3548000, 0, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 1, 3548000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 1, 3548000, 1, 0, 9999, 89991, 11, 329967, 0],
  [2006, 0, 83333, 1, 3548000, 1, 701, 9999, 89991, 5, 149985, 0],
  [2006, 0, 83333, 1, 3700000, 0, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 1, 3700000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 1, 3700000, 1, 0, 9999, 89991, 11, 329967, 0],
  [2006, 0, 83333, 1, 3700000, 1, 701, 9999, 89991, 5, 149985, 0],
  [2006, 0, 83333, 1, 4000000, 0, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 1, 4000000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 1, 4000000, 1, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 1, 4000000, 1, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 1, 10000000, 0, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 1, 10000000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 83333, 1, 10000000, 1, 0, 9999, 89991, 11, 329967, 329967],
  [2006, 0, 83333, 1, 10000000, 1, 701, 9999, 89991, 5, 149985, 149985],
  [2006, 0, 100000, 0, 2900000, 0, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 0, 2900000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 0, 2900000, 1, 0, 12000, 108000, 11, 396000, 0],
  [2006, 0, 100000, 0, 2900000, 1, 701, 12000, 108000, 5, 180000, 0],
  [2006, 0, 100000, 0, 2900100, 0, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 0, 2900100, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 0, 2900100, 1, 0, 12000, 108000, 11, 396000, 132],
  [2006, 0, 100000, 0, 2900100, 1, 701, 12000, 108000, 5, 180000, 132],
  [2006, 0, 100000, 0, 3200000, 0, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 0, 3200000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 0, 3200000, 1, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 0, 3200000, 1, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 0, 3548000, 0, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 0, 3548000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 0, 3548000, 1, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 0, 3548000, 1, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 0, 3700000, 0, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 0, 3700000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 0, 3700000, 1, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 0, 3700000, 1, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 0, 4000000, 0, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 0, 4000000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 0, 4000000, 1, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 0, 4000000, 1, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 0, 10000000, 0, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 0, 10000000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 0, 10000000, 1, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 0, 10000000, 1, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 1, 2900000, 0, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 1, 2900000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 1, 2900000, 1, 0, 12000, 108000, 11, 396000, 0],
  [2006, 0, 100000, 1, 2900000, 1, 701, 12000, 108000, 5, 180000, 0],
  [2006, 0, 100000, 1, 2900100, 0, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 1, 2900100, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 1, 2900100, 1, 0, 12000, 108000, 11, 396000, 0],
  [2006, 0, 100000, 1, 2900100, 1, 701, 12000, 108000, 5, 180000, 0],
  [2006, 0, 100000, 1, 3200000, 0, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 1, 3200000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 1, 3200000, 1, 0, 12000, 108000, 11, 396000, 0],
  [2006, 0, 100000, 1, 3200000, 1, 701, 12000, 108000, 5, 180000, 0],
  [2006, 0, 100000, 1, 3548000, 0, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 1, 3548000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 1, 3548000, 1, 0, 12000, 108000, 11, 396000, 0],
  [2006, 0, 100000, 1, 3548000, 1, 701, 12000, 108000, 5, 180000, 0],
  [2006, 0, 100000, 1, 3700000, 0, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 1, 3700000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 1, 3700000, 1, 0, 12000, 108000, 11, 396000, 0],
  [2006, 0, 100000, 1, 3700000, 1, 701, 12000, 108000, 5, 180000, 0],
  [2006, 0, 100000, 1, 4000000, 0, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 1, 4000000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 1, 4000000, 1, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 1, 4000000, 1, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 1, 10000000, 0, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 1, 10000000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 100000, 1, 10000000, 1, 0, 12000, 108000, 11, 396000, 396000],
  [2006, 0, 100000, 1, 10000000, 1, 701, 12000, 108000, 5, 180000, 180000],
  [2006, 0, 111111, 0, 2900000, 0, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 0, 2900000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 0, 2900000, 1, 0, 13333, 119997, 11, 439989, 0],
  [2006, 0, 111111, 0, 2900000, 1, 701, 13333, 119997, 5, 199995, 0],
  [2006, 0, 111111, 0, 2900100, 0, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 0, 2900100, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 0, 2900100, 1, 0, 13333, 119997, 11, 439989, 132],
  [2006, 0, 111111, 0, 2900100, 1, 701, 13333, 119997, 5, 199995, 132],
  [2006, 0, 111111, 0, 3200000, 0, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 0, 3200000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 0, 3200000, 1, 0, 13333, 119997, 11, 439989, 400000],
  [2006, 0, 111111, 0, 3200000, 1, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 0, 3548000, 0, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 0, 3548000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 0, 3548000, 1, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 0, 3548000, 1, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 0, 3700000, 0, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 0, 3700000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 0, 3700000, 1, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 0, 3700000, 1, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 0, 4000000, 0, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 0, 4000000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 0, 4000000, 1, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 0, 4000000, 1, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 0, 10000000, 0, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 0, 10000000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 0, 10000000, 1, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 0, 10000000, 1, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 1, 2900000, 0, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 1, 2900000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 1, 2900000, 1, 0, 13333, 119997, 11, 439989, 0],
  [2006, 0, 111111, 1, 2900000, 1, 701, 13333, 119997, 5, 199995, 0],
  [2006, 0, 111111, 1, 2900100, 0, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 1, 2900100, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 1, 2900100, 1, 0, 13333, 119997, 11, 439989, 0],
  [2006, 0, 111111, 1, 2900100, 1, 701, 13333, 119997, 5, 199995, 0],
  [2006, 0, 111111, 1, 3200000, 0, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 1, 3200000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 1, 3200000, 1, 0, 13333, 119997, 11, 439989, 0],
  [2006, 0, 111111, 1, 3200000, 1, 701, 13333, 119997, 5, 199995, 0],
  [2006, 0, 111111, 1, 3548000, 0, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 1, 3548000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 1, 3548000, 1, 0, 13333, 119997, 11, 439989, 0],
  [2006, 0, 111111, 1, 3548000, 1, 701, 13333, 119997, 5, 199995, 0],
  [2006, 0, 111111, 1, 3700000, 0, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 1, 3700000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 1, 3700000, 1, 0, 13333, 119997, 11, 439989, 0],
  [2006, 0, 111111, 1, 3700000, 1, 701, 13333, 119997, 5, 199995, 0],
  [2006, 0, 111111, 1, 4000000, 0, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 1, 4000000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 1, 4000000, 1, 0, 13333, 119997, 11, 439989, 400000],
  [2006, 0, 111111, 1, 4000000, 1, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 1, 10000000, 0, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 1, 10000000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 0, 111111, 1, 10000000, 1, 0, 13333, 119997, 11, 439989, 439989],
  [2006, 0, 111111, 1, 10000000, 1, 701, 13333, 119997, 5, 199995, 199995],
  [2006, 1, 83333, 0, 2900000, 0, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 0, 2900000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 0, 2900000, 1, 0, 8999, 80991, 11, 296967, 0],
  [2006, 1, 83333, 0, 2900000, 1, 701, 8999, 80991, 5, 134985, 0],
  [2006, 1, 83333, 0, 2900100, 0, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 0, 2900100, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 0, 2900100, 1, 0, 8999, 80991, 11, 296967, 132],
  [2006, 1, 83333, 0, 2900100, 1, 701, 8999, 80991, 5, 134985, 132],
  [2006, 1, 83333, 0, 3200000, 0, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 0, 3200000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 0, 3200000, 1, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 0, 3200000, 1, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 0, 3548000, 0, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 0, 3548000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 0, 3548000, 1, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 0, 3548000, 1, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 0, 3700000, 0, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 0, 3700000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 0, 3700000, 1, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 0, 3700000, 1, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 0, 4000000, 0, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 0, 4000000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 0, 4000000, 1, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 0, 4000000, 1, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 0, 10000000, 0, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 0, 10000000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 0, 10000000, 1, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 0, 10000000, 1, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 1, 2900000, 0, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 1, 2900000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 1, 2900000, 1, 0, 8999, 80991, 11, 296967, 0],
  [2006, 1, 83333, 1, 2900000, 1, 701, 8999, 80991, 5, 134985, 0],
  [2006, 1, 83333, 1, 2900100, 0, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 1, 2900100, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 1, 2900100, 1, 0, 8999, 80991, 11, 296967, 0],
  [2006, 1, 83333, 1, 2900100, 1, 701, 8999, 80991, 5, 134985, 0],
  [2006, 1, 83333, 1, 3200000, 0, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 1, 3200000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 1, 3200000, 1, 0, 8999, 80991, 11, 296967, 0],
  [2006, 1, 83333, 1, 3200000, 1, 701, 8999, 80991, 5, 134985, 0],
  [2006, 1, 83333, 1, 3548000, 0, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 1, 3548000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 1, 3548000, 1, 0, 8999, 80991, 11, 296967, 0],
  [2006, 1, 83333, 1, 3548000, 1, 701, 8999, 80991, 5, 134985, 0],
  [2006, 1, 83333, 1, 3700000, 0, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 1, 3700000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 1, 3700000, 1, 0, 8999, 80991, 11, 296967, 0],
  [2006, 1, 83333, 1, 3700000, 1, 701, 8999, 80991, 5, 134985, 0],
  [2006, 1, 83333, 1, 4000000, 0, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 1, 4000000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 1, 4000000, 1, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 1, 4000000, 1, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 1, 10000000, 0, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 1, 10000000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 83333, 1, 10000000, 1, 0, 8999, 80991, 11, 296967, 296967],
  [2006, 1, 83333, 1, 10000000, 1, 701, 8999, 80991, 5, 134985, 134985],
  [2006, 1, 100000, 0, 2900000, 0, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 0, 2900000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 0, 2900000, 1, 0, 10800, 97200, 11, 356400, 0],
  [2006, 1, 100000, 0, 2900000, 1, 701, 10800, 97200, 5, 162000, 0],
  [2006, 1, 100000, 0, 2900100, 0, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 0, 2900100, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 0, 2900100, 1, 0, 10800, 97200, 11, 356400, 132],
  [2006, 1, 100000, 0, 2900100, 1, 701, 10800, 97200, 5, 162000, 132],
  [2006, 1, 100000, 0, 3200000, 0, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 0, 3200000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 0, 3200000, 1, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 0, 3200000, 1, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 0, 3548000, 0, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 0, 3548000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 0, 3548000, 1, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 0, 3548000, 1, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 0, 3700000, 0, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 0, 3700000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 0, 3700000, 1, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 0, 3700000, 1, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 0, 4000000, 0, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 0, 4000000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 0, 4000000, 1, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 0, 4000000, 1, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 0, 10000000, 0, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 0, 10000000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 0, 10000000, 1, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 0, 10000000, 1, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 1, 2900000, 0, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 1, 2900000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 1, 2900000, 1, 0, 10800, 97200, 11, 356400, 0],
  [2006, 1, 100000, 1, 2900000, 1, 701, 10800, 97200, 5, 162000, 0],
  [2006, 1, 100000, 1, 2900100, 0, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 1, 2900100, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 1, 2900100, 1, 0, 10800, 97200, 11, 356400, 0],
  [2006, 1, 100000, 1, 2900100, 1, 701, 10800, 97200, 5, 162000, 0],
  [2006, 1, 100000, 1, 3200000, 0, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 1, 3200000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 1, 3200000, 1, 0, 10800, 97200, 11, 356400, 0],
  [2006, 1, 100000, 1, 3200000, 1, 701, 10800, 97200, 5, 162000, 0],
  [2006, 1, 100000, 1, 3548000, 0, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 1, 3548000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 1, 3548000, 1, 0, 10800, 97200, 11, 356400, 0],
  [2006, 1, 100000, 1, 3548000, 1, 701, 10800, 97200, 5, 162000, 0],
  [2006, 1, 100000, 1, 3700000, 0, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 1, 3700000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 1, 3700000, 1, 0, 10800, 97200, 11, 356400, 0],
  [2006, 1, 100000, 1, 3700000, 1, 701, 10800, 97200, 5, 162000, 0],
  [2006, 1, 100000, 1, 4000000, 0, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 1, 4000000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 1, 4000000, 1, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 1, 4000000, 1, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 1, 10000000, 0, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 1, 10000000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 100000, 1, 10000000, 1, 0, 10800, 97200, 11, 356400, 356400],
  [2006, 1, 100000, 1, 10000000, 1, 701, 10800, 97200, 5, 162000, 162000],
  [2006, 1, 111111, 0, 2900000, 0, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 0, 2900000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 0, 2900000, 1, 0, 11999, 107991, 11, 395967, 0],
  [2006, 1, 111111, 0, 2900000, 1, 701, 11999, 107991, 5, 179985, 0],
  [2006, 1, 111111, 0, 2900100, 0, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 0, 2900100, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 0, 2900100, 1, 0, 11999, 107991, 11, 395967, 132],
  [2006, 1, 111111, 0, 2900100, 1, 701, 11999, 107991, 5, 179985, 132],
  [2006, 1, 111111, 0, 3200000, 0, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 0, 3200000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 0, 3200000, 1, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 0, 3200000, 1, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 0, 3548000, 0, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 0, 3548000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 0, 3548000, 1, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 0, 3548000, 1, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 0, 3700000, 0, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 0, 3700000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 0, 3700000, 1, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 0, 3700000, 1, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 0, 4000000, 0, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 0, 4000000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 0, 4000000, 1, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 0, 4000000, 1, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 0, 10000000, 0, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 0, 10000000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 0, 10000000, 1, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 0, 10000000, 1, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 1, 2900000, 0, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 1, 2900000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 1, 2900000, 1, 0, 11999, 107991, 11, 395967, 0],
  [2006, 1, 111111, 1, 2900000, 1, 701, 11999, 107991, 5, 179985, 0],
  [2006, 1, 111111, 1, 2900100, 0, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 1, 2900100, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 1, 2900100, 1, 0, 11999, 107991, 11, 395967, 0],
  [2006, 1, 111111, 1, 2900100, 1, 701, 11999, 107991, 5, 179985, 0],
  [2006, 1, 111111, 1, 3200000, 0, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 1, 3200000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 1, 3200000, 1, 0, 11999, 107991, 11, 395967, 0],
  [2006, 1, 111111, 1, 3200000, 1, 701, 11999, 107991, 5, 179985, 0],
  [2006, 1, 111111, 1, 3548000, 0, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 1, 3548000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 1, 3548000, 1, 0, 11999, 107991, 11, 395967, 0],
  [2006, 1, 111111, 1, 3548000, 1, 701, 11999, 107991, 5, 179985, 0],
  [2006, 1, 111111, 1, 3700000, 0, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 1, 3700000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 1, 3700000, 1, 0, 11999, 107991, 11, 395967, 0],
  [2006, 1, 111111, 1, 3700000, 1, 701, 11999, 107991, 5, 179985, 0],
  [2006, 1, 111111, 1, 4000000, 0, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 1, 4000000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 1, 4000000, 1, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 1, 4000000, 1, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 1, 10000000, 0, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 1, 10000000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 1, 111111, 1, 10000000, 1, 0, 11999, 107991, 11, 395967, 395967],
  [2006, 1, 111111, 1, 10000000, 1, 701, 11999, 107991, 5, 179985, 179985],
  [2006, 2, 83333, 0, 2900000, 0, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 0, 2900000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 0, 2900000, 1, 0, 7999, 71991, 11, 263967, 0],
  [2006, 2, 83333, 0, 2900000, 1, 701, 7999, 71991, 5, 119985, 0],
  [2006, 2, 83333, 0, 2900100, 0, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 0, 2900100, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 0, 2900100, 1, 0, 7999, 71991, 11, 263967, 132],
  [2006, 2, 83333, 0, 2900100, 1, 701, 7999, 71991, 5, 119985, 132],
  [2006, 2, 83333, 0, 3200000, 0, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 0, 3200000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 0, 3200000, 1, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 0, 3200000, 1, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 0, 3548000, 0, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 0, 3548000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 0, 3548000, 1, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 0, 3548000, 1, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 0, 3700000, 0, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 0, 3700000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 0, 3700000, 1, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 0, 3700000, 1, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 0, 4000000, 0, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 0, 4000000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 0, 4000000, 1, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 0, 4000000, 1, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 0, 10000000, 0, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 0, 10000000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 0, 10000000, 1, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 0, 10000000, 1, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 1, 2900000, 0, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 1, 2900000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 1, 2900000, 1, 0, 7999, 71991, 11, 263967, 0],
  [2006, 2, 83333, 1, 2900000, 1, 701, 7999, 71991, 5, 119985, 0],
  [2006, 2, 83333, 1, 2900100, 0, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 1, 2900100, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 1, 2900100, 1, 0, 7999, 71991, 11, 263967, 0],
  [2006, 2, 83333, 1, 2900100, 1, 701, 7999, 71991, 5, 119985, 0],
  [2006, 2, 83333, 1, 3200000, 0, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 1, 3200000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 1, 3200000, 1, 0, 7999, 71991, 11, 263967, 0],
  [2006, 2, 83333, 1, 3200000, 1, 701, 7999, 71991, 5, 119985, 0],
  [2006, 2, 83333, 1, 3548000, 0, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 1, 3548000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 1, 3548000, 1, 0, 7999, 71991, 11, 263967, 0],
  [2006, 2, 83333, 1, 3548000, 1, 701, 7999, 71991, 5, 119985, 0],
  [2006, 2, 83333, 1, 3700000, 0, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 1, 3700000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 1, 3700000, 1, 0, 7999, 71991, 11, 263967, 0],
  [2006, 2, 83333, 1, 3700000, 1, 701, 7999, 71991, 5, 119985, 0],
  [2006, 2, 83333, 1, 4000000, 0, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 1, 4000000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 1, 4000000, 1, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 1, 4000000, 1, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 1, 10000000, 0, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 1, 10000000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 83333, 1, 10000000, 1, 0, 7999, 71991, 11, 263967, 263967],
  [2006, 2, 83333, 1, 10000000, 1, 701, 7999, 71991, 5, 119985, 119985],
  [2006, 2, 100000, 0, 2900000, 0, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 0, 2900000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 0, 2900000, 1, 0, 9600, 86400, 11, 316800, 0],
  [2006, 2, 100000, 0, 2900000, 1, 701, 9600, 86400, 5, 144000, 0],
  [2006, 2, 100000, 0, 2900100, 0, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 0, 2900100, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 0, 2900100, 1, 0, 9600, 86400, 11, 316800, 132],
  [2006, 2, 100000, 0, 2900100, 1, 701, 9600, 86400, 5, 144000, 132],
  [2006, 2, 100000, 0, 3200000, 0, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 0, 3200000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 0, 3200000, 1, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 0, 3200000, 1, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 0, 3548000, 0, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 0, 3548000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 0, 3548000, 1, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 0, 3548000, 1, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 0, 3700000, 0, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 0, 3700000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 0, 3700000, 1, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 0, 3700000, 1, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 0, 4000000, 0, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 0, 4000000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 0, 4000000, 1, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 0, 4000000, 1, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 0, 10000000, 0, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 0, 10000000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 0, 10000000, 1, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 0, 10000000, 1, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 1, 2900000, 0, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 1, 2900000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 1, 2900000, 1, 0, 9600, 86400, 11, 316800, 0],
  [2006, 2, 100000, 1, 2900000, 1, 701, 9600, 86400, 5, 144000, 0],
  [2006, 2, 100000, 1, 2900100, 0, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 1, 2900100, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 1, 2900100, 1, 0, 9600, 86400, 11, 316800, 0],
  [2006, 2, 100000, 1, 2900100, 1, 701, 9600, 86400, 5, 144000, 0],
  [2006, 2, 100000, 1, 3200000, 0, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 1, 3200000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 1, 3200000, 1, 0, 9600, 86400, 11, 316800, 0],
  [2006, 2, 100000, 1, 3200000, 1, 701, 9600, 86400, 5, 144000, 0],
  [2006, 2, 100000, 1, 3548000, 0, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 1, 3548000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 1, 3548000, 1, 0, 9600, 86400, 11, 316800, 0],
  [2006, 2, 100000, 1, 3548000, 1, 701, 9600, 86400, 5, 144000, 0],
  [2006, 2, 100000, 1, 3700000, 0, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 1, 3700000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 1, 3700000, 1, 0, 9600, 86400, 11, 316800, 0],
  [2006, 2, 100000, 1, 3700000, 1, 701, 9600, 86400, 5, 144000, 0],
  [2006, 2, 100000, 1, 4000000, 0, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 1, 4000000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 1, 4000000, 1, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 1, 4000000, 1, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 1, 10000000, 0, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 1, 10000000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 100000, 1, 10000000, 1, 0, 9600, 86400, 11, 316800, 316800],
  [2006, 2, 100000, 1, 10000000, 1, 701, 9600, 86400, 5, 144000, 144000],
  [2006, 2, 111111, 0, 2900000, 0, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 0, 2900000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 0, 2900000, 1, 0, 10666, 95994, 11, 351978, 0],
  [2006, 2, 111111, 0, 2900000, 1, 701, 10666, 95994, 5, 159990, 0],
  [2006, 2, 111111, 0, 2900100, 0, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 0, 2900100, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 0, 2900100, 1, 0, 10666, 95994, 11, 351978, 132],
  [2006, 2, 111111, 0, 2900100, 1, 701, 10666, 95994, 5, 159990, 132],
  [2006, 2, 111111, 0, 3200000, 0, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 0, 3200000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 0, 3200000, 1, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 0, 3200000, 1, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 0, 3548000, 0, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 0, 3548000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 0, 3548000, 1, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 0, 3548000, 1, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 0, 3700000, 0, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 0, 3700000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 0, 3700000, 1, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 0, 3700000, 1, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 0, 4000000, 0, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 0, 4000000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 0, 4000000, 1, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 0, 4000000, 1, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 0, 10000000, 0, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 0, 10000000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 0, 10000000, 1, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 0, 10000000, 1, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 1, 2900000, 0, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 1, 2900000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 1, 2900000, 1, 0, 10666, 95994, 11, 351978, 0],
  [2006, 2, 111111, 1, 2900000, 1, 701, 10666, 95994, 5, 159990, 0],
  [2006, 2, 111111, 1, 2900100, 0, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 1, 2900100, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 1, 2900100, 1, 0, 10666, 95994, 11, 351978, 0],
  [2006, 2, 111111, 1, 2900100, 1, 701, 10666, 95994, 5, 159990, 0],
  [2006, 2, 111111, 1, 3200000, 0, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 1, 3200000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 1, 3200000, 1, 0, 10666, 95994, 11, 351978, 0],
  [2006, 2, 111111, 1, 3200000, 1, 701, 10666, 95994, 5, 159990, 0],
  [2006, 2, 111111, 1, 3548000, 0, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 1, 3548000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 1, 3548000, 1, 0, 10666, 95994, 11, 351978, 0],
  [2006, 2, 111111, 1, 3548000, 1, 701, 10666, 95994, 5, 159990, 0],
  [2006, 2, 111111, 1, 3700000, 0, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 1, 3700000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 1, 3700000, 1, 0, 10666, 95994, 11, 351978, 0],
  [2006, 2, 111111, 1, 3700000, 1, 701, 10666, 95994, 5, 159990, 0],
  [2006, 2, 111111, 1, 4000000, 0, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 1, 4000000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 1, 4000000, 1, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 1, 4000000, 1, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 1, 10000000, 0, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 1, 10000000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2006, 2, 111111, 1, 10000000, 1, 0, 10666, 95994, 11, 351978, 351978],
  [2006, 2, 111111, 1, 10000000, 1, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 0, 83333, 0, 2900000, 0, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 0, 2900000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 0, 2900000, 1, 0, 9999, 89991, 12, 359964, 0],
  [2021, 0, 83333, 0, 2900000, 1, 701, 9999, 89991, 5, 149985, 0],
  [2021, 0, 83333, 0, 2900100, 0, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 0, 2900100, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 0, 2900100, 1, 0, 9999, 89991, 12, 359964, 132],
  [2021, 0, 83333, 0, 2900100, 1, 701, 9999, 89991, 5, 149985, 132],
  [2021, 0, 83333, 0, 3200000, 0, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 0, 3200000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 0, 3200000, 1, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 0, 3200000, 1, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 0, 3548000, 0, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 0, 3548000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 0, 3548000, 1, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 0, 3548000, 1, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 0, 3700000, 0, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 0, 3700000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 0, 3700000, 1, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 0, 3700000, 1, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 0, 4000000, 0, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 0, 4000000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 0, 4000000, 1, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 0, 4000000, 1, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 0, 10000000, 0, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 0, 10000000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 0, 10000000, 1, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 0, 10000000, 1, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 1, 2900000, 0, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 1, 2900000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 1, 2900000, 1, 0, 9999, 89991, 12, 359964, 0],
  [2021, 0, 83333, 1, 2900000, 1, 701, 9999, 89991, 5, 149985, 0],
  [2021, 0, 83333, 1, 2900100, 0, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 1, 2900100, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 1, 2900100, 1, 0, 9999, 89991, 12, 359964, 0],
  [2021, 0, 83333, 1, 2900100, 1, 701, 9999, 89991, 5, 149985, 0],
  [2021, 0, 83333, 1, 3200000, 0, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 1, 3200000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 1, 3200000, 1, 0, 9999, 89991, 12, 359964, 0],
  [2021, 0, 83333, 1, 3200000, 1, 701, 9999, 89991, 5, 149985, 0],
  [2021, 0, 83333, 1, 3548000, 0, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 1, 3548000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 1, 3548000, 1, 0, 9999, 89991, 12, 359964, 0],
  [2021, 0, 83333, 1, 3548000, 1, 701, 9999, 89991, 5, 149985, 0],
  [2021, 0, 83333, 1, 3700000, 0, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 1, 3700000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 1, 3700000, 1, 0, 9999, 89991, 12, 359964, 0],
  [2021, 0, 83333, 1, 3700000, 1, 701, 9999, 89991, 5, 149985, 0],
  [2021, 0, 83333, 1, 4000000, 0, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 1, 4000000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 1, 4000000, 1, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 1, 4000000, 1, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 1, 10000000, 0, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 1, 10000000, 0, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 83333, 1, 10000000, 1, 0, 9999, 89991, 12, 359964, 359964],
  [2021, 0, 83333, 1, 10000000, 1, 701, 9999, 89991, 5, 149985, 149985],
  [2021, 0, 100000, 0, 2900000, 0, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 0, 2900000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 0, 2900000, 1, 0, 12000, 108000, 12, 432000, 0],
  [2021, 0, 100000, 0, 2900000, 1, 701, 12000, 108000, 5, 180000, 0],
  [2021, 0, 100000, 0, 2900100, 0, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 0, 2900100, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 0, 2900100, 1, 0, 12000, 108000, 12, 432000, 132],
  [2021, 0, 100000, 0, 2900100, 1, 701, 12000, 108000, 5, 180000, 132],
  [2021, 0, 100000, 0, 3200000, 0, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 0, 3200000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 0, 3200000, 1, 0, 12000, 108000, 12, 432000, 400000],
  [2021, 0, 100000, 0, 3200000, 1, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 0, 3548000, 0, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 0, 3548000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 0, 3548000, 1, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 0, 3548000, 1, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 0, 3700000, 0, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 0, 3700000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 0, 3700000, 1, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 0, 3700000, 1, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 0, 4000000, 0, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 0, 4000000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 0, 4000000, 1, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 0, 4000000, 1, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 0, 10000000, 0, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 0, 10000000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 0, 10000000, 1, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 0, 10000000, 1, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 1, 2900000, 0, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 1, 2900000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 1, 2900000, 1, 0, 12000, 108000, 12, 432000, 0],
  [2021, 0, 100000, 1, 2900000, 1, 701, 12000, 108000, 5, 180000, 0],
  [2021, 0, 100000, 1, 2900100, 0, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 1, 2900100, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 1, 2900100, 1, 0, 12000, 108000, 12, 432000, 0],
  [2021, 0, 100000, 1, 2900100, 1, 701, 12000, 108000, 5, 180000, 0],
  [2021, 0, 100000, 1, 3200000, 0, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 1, 3200000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 1, 3200000, 1, 0, 12000, 108000, 12, 432000, 0],
  [2021, 0, 100000, 1, 3200000, 1, 701, 12000, 108000, 5, 180000, 0],
  [2021, 0, 100000, 1, 3548000, 0, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 1, 3548000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 1, 3548000, 1, 0, 12000, 108000, 12, 432000, 0],
  [2021, 0, 100000, 1, 3548000, 1, 701, 12000, 108000, 5, 180000, 0],
  [2021, 0, 100000, 1, 3700000, 0, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 1, 3700000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 1, 3700000, 1, 0, 12000, 108000, 12, 432000, 0],
  [2021, 0, 100000, 1, 3700000, 1, 701, 12000, 108000, 5, 180000, 0],
  [2021, 0, 100000, 1, 4000000, 0, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 1, 4000000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 1, 4000000, 1, 0, 12000, 108000, 12, 432000, 400000],
  [2021, 0, 100000, 1, 4000000, 1, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 1, 10000000, 0, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 1, 10000000, 0, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 100000, 1, 10000000, 1, 0, 12000, 108000, 12, 432000, 432000],
  [2021, 0, 100000, 1, 10000000, 1, 701, 12000, 108000, 5, 180000, 180000],
  [2021, 0, 111111, 0, 2900000, 0, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 0, 2900000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 0, 2900000, 1, 0, 13333, 119997, 12, 479988, 0],
  [2021, 0, 111111, 0, 2900000, 1, 701, 13333, 119997, 5, 199995, 0],
  [2021, 0, 111111, 0, 2900100, 0, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 0, 2900100, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 0, 2900100, 1, 0, 13333, 119997, 12, 479988, 132],
  [2021, 0, 111111, 0, 2900100, 1, 701, 13333, 119997, 5, 199995, 132],
  [2021, 0, 111111, 0, 3200000, 0, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 0, 3200000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 0, 3200000, 1, 0, 13333, 119997, 12, 479988, 400000],
  [2021, 0, 111111, 0, 3200000, 1, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 0, 3548000, 0, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 0, 3548000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 0, 3548000, 1, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 0, 3548000, 1, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 0, 3700000, 0, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 0, 3700000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 0, 3700000, 1, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 0, 3700000, 1, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 0, 4000000, 0, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 0, 4000000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 0, 4000000, 1, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 0, 4000000, 1, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 0, 10000000, 0, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 0, 10000000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 0, 10000000, 1, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 0, 10000000, 1, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 1, 2900000, 0, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 1, 2900000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 1, 2900000, 1, 0, 13333, 119997, 12, 479988, 0],
  [2021, 0, 111111, 1, 2900000, 1, 701, 13333, 119997, 5, 199995, 0],
  [2021, 0, 111111, 1, 2900100, 0, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 1, 2900100, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 1, 2900100, 1, 0, 13333, 119997, 12, 479988, 0],
  [2021, 0, 111111, 1, 2900100, 1, 701, 13333, 119997, 5, 199995, 0],
  [2021, 0, 111111, 1, 3200000, 0, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 1, 3200000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 1, 3200000, 1, 0, 13333, 119997, 12, 479988, 0],
  [2021, 0, 111111, 1, 3200000, 1, 701, 13333, 119997, 5, 199995, 0],
  [2021, 0, 111111, 1, 3548000, 0, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 1, 3548000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 1, 3548000, 1, 0, 13333, 119997, 12, 479988, 0],
  [2021, 0, 111111, 1, 3548000, 1, 701, 13333, 119997, 5, 199995, 0],
  [2021, 0, 111111, 1, 3700000, 0, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 1, 3700000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 1, 3700000, 1, 0, 13333, 119997, 12, 479988, 0],
  [2021, 0, 111111, 1, 3700000, 1, 701, 13333, 119997, 5, 199995, 0],
  [2021, 0, 111111, 1, 4000000, 0, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 1, 4000000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 1, 4000000, 1, 0, 13333, 119997, 12, 479988, 400000],
  [2021, 0, 111111, 1, 4000000, 1, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 1, 10000000, 0, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 1, 10000000, 0, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 0, 111111, 1, 10000000, 1, 0, 13333, 119997, 12, 479988, 479988],
  [2021, 0, 111111, 1, 10000000, 1, 701, 13333, 119997, 5, 199995, 199995],
  [2021, 1, 83333, 0, 2900000, 0, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 0, 2900000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 0, 2900000, 1, 0, 8999, 80991, 12, 323964, 0],
  [2021, 1, 83333, 0, 2900000, 1, 701, 8999, 80991, 5, 134985, 0],
  [2021, 1, 83333, 0, 2900100, 0, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 0, 2900100, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 0, 2900100, 1, 0, 8999, 80991, 12, 323964, 132],
  [2021, 1, 83333, 0, 2900100, 1, 701, 8999, 80991, 5, 134985, 132],
  [2021, 1, 83333, 0, 3200000, 0, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 0, 3200000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 0, 3200000, 1, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 0, 3200000, 1, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 0, 3548000, 0, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 0, 3548000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 0, 3548000, 1, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 0, 3548000, 1, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 0, 3700000, 0, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 0, 3700000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 0, 3700000, 1, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 0, 3700000, 1, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 0, 4000000, 0, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 0, 4000000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 0, 4000000, 1, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 0, 4000000, 1, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 0, 10000000, 0, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 0, 10000000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 0, 10000000, 1, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 0, 10000000, 1, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 1, 2900000, 0, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 1, 2900000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 1, 2900000, 1, 0, 8999, 80991, 12, 323964, 0],
  [2021, 1, 83333, 1, 2900000, 1, 701, 8999, 80991, 5, 134985, 0],
  [2021, 1, 83333, 1, 2900100, 0, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 1, 2900100, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 1, 2900100, 1, 0, 8999, 80991, 12, 323964, 0],
  [2021, 1, 83333, 1, 2900100, 1, 701, 8999, 80991, 5, 134985, 0],
  [2021, 1, 83333, 1, 3200000, 0, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 1, 3200000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 1, 3200000, 1, 0, 8999, 80991, 12, 323964, 0],
  [2021, 1, 83333, 1, 3200000, 1, 701, 8999, 80991, 5, 134985, 0],
  [2021, 1, 83333, 1, 3548000, 0, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 1, 3548000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 1, 3548000, 1, 0, 8999, 80991, 12, 323964, 0],
  [2021, 1, 83333, 1, 3548000, 1, 701, 8999, 80991, 5, 134985, 0],
  [2021, 1, 83333, 1, 3700000, 0, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 1, 3700000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 1, 3700000, 1, 0, 8999, 80991, 12, 323964, 0],
  [2021, 1, 83333, 1, 3700000, 1, 701, 8999, 80991, 5, 134985, 0],
  [2021, 1, 83333, 1, 4000000, 0, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 1, 4000000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 1, 4000000, 1, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 1, 4000000, 1, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 1, 10000000, 0, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 1, 10000000, 0, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 83333, 1, 10000000, 1, 0, 8999, 80991, 12, 323964, 323964],
  [2021, 1, 83333, 1, 10000000, 1, 701, 8999, 80991, 5, 134985, 134985],
  [2021, 1, 100000, 0, 2900000, 0, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 0, 2900000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 0, 2900000, 1, 0, 10800, 97200, 12, 388800, 0],
  [2021, 1, 100000, 0, 2900000, 1, 701, 10800, 97200, 5, 162000, 0],
  [2021, 1, 100000, 0, 2900100, 0, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 0, 2900100, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 0, 2900100, 1, 0, 10800, 97200, 12, 388800, 132],
  [2021, 1, 100000, 0, 2900100, 1, 701, 10800, 97200, 5, 162000, 132],
  [2021, 1, 100000, 0, 3200000, 0, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 0, 3200000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 0, 3200000, 1, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 0, 3200000, 1, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 0, 3548000, 0, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 0, 3548000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 0, 3548000, 1, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 0, 3548000, 1, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 0, 3700000, 0, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 0, 3700000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 0, 3700000, 1, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 0, 3700000, 1, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 0, 4000000, 0, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 0, 4000000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 0, 4000000, 1, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 0, 4000000, 1, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 0, 10000000, 0, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 0, 10000000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 0, 10000000, 1, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 0, 10000000, 1, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 1, 2900000, 0, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 1, 2900000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 1, 2900000, 1, 0, 10800, 97200, 12, 388800, 0],
  [2021, 1, 100000, 1, 2900000, 1, 701, 10800, 97200, 5, 162000, 0],
  [2021, 1, 100000, 1, 2900100, 0, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 1, 2900100, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 1, 2900100, 1, 0, 10800, 97200, 12, 388800, 0],
  [2021, 1, 100000, 1, 2900100, 1, 701, 10800, 97200, 5, 162000, 0],
  [2021, 1, 100000, 1, 3200000, 0, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 1, 3200000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 1, 3200000, 1, 0, 10800, 97200, 12, 388800, 0],
  [2021, 1, 100000, 1, 3200000, 1, 701, 10800, 97200, 5, 162000, 0],
  [2021, 1, 100000, 1, 3548000, 0, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 1, 3548000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 1, 3548000, 1, 0, 10800, 97200, 12, 388800, 0],
  [2021, 1, 100000, 1, 3548000, 1, 701, 10800, 97200, 5, 162000, 0],
  [2021, 1, 100000, 1, 3700000, 0, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 1, 3700000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 1, 3700000, 1, 0, 10800, 97200, 12, 388800, 0],
  [2021, 1, 100000, 1, 3700000, 1, 701, 10800, 97200, 5, 162000, 0],
  [2021, 1, 100000, 1, 4000000, 0, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 1, 4000000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 1, 4000000, 1, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 1, 4000000, 1, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 1, 10000000, 0, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 1, 10000000, 0, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 100000, 1, 10000000, 1, 0, 10800, 97200, 12, 388800, 388800],
  [2021, 1, 100000, 1, 10000000, 1, 701, 10800, 97200, 5, 162000, 162000],
  [2021, 1, 111111, 0, 2900000, 0, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 0, 2900000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 0, 2900000, 1, 0, 11999, 107991, 12, 431964, 0],
  [2021, 1, 111111, 0, 2900000, 1, 701, 11999, 107991, 5, 179985, 0],
  [2021, 1, 111111, 0, 2900100, 0, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 0, 2900100, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 0, 2900100, 1, 0, 11999, 107991, 12, 431964, 132],
  [2021, 1, 111111, 0, 2900100, 1, 701, 11999, 107991, 5, 179985, 132],
  [2021, 1, 111111, 0, 3200000, 0, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 0, 3200000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 0, 3200000, 1, 0, 11999, 107991, 12, 431964, 400000],
  [2021, 1, 111111, 0, 3200000, 1, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 0, 3548000, 0, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 0, 3548000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 0, 3548000, 1, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 0, 3548000, 1, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 0, 3700000, 0, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 0, 3700000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 0, 3700000, 1, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 0, 3700000, 1, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 0, 4000000, 0, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 0, 4000000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 0, 4000000, 1, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 0, 4000000, 1, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 0, 10000000, 0, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 0, 10000000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 0, 10000000, 1, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 0, 10000000, 1, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 1, 2900000, 0, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 1, 2900000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 1, 2900000, 1, 0, 11999, 107991, 12, 431964, 0],
  [2021, 1, 111111, 1, 2900000, 1, 701, 11999, 107991, 5, 179985, 0],
  [2021, 1, 111111, 1, 2900100, 0, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 1, 2900100, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 1, 2900100, 1, 0, 11999, 107991, 12, 431964, 0],
  [2021, 1, 111111, 1, 2900100, 1, 701, 11999, 107991, 5, 179985, 0],
  [2021, 1, 111111, 1, 3200000, 0, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 1, 3200000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 1, 3200000, 1, 0, 11999, 107991, 12, 431964, 0],
  [2021, 1, 111111, 1, 3200000, 1, 701, 11999, 107991, 5, 179985, 0],
  [2021, 1, 111111, 1, 3548000, 0, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 1, 3548000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 1, 3548000, 1, 0, 11999, 107991, 12, 431964, 0],
  [2021, 1, 111111, 1, 3548000, 1, 701, 11999, 107991, 5, 179985, 0],
  [2021, 1, 111111, 1, 3700000, 0, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 1, 3700000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 1, 3700000, 1, 0, 11999, 107991, 12, 431964, 0],
  [2021, 1, 111111, 1, 3700000, 1, 701, 11999, 107991, 5, 179985, 0],
  [2021, 1, 111111, 1, 4000000, 0, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 1, 4000000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 1, 4000000, 1, 0, 11999, 107991, 12, 431964, 400000],
  [2021, 1, 111111, 1, 4000000, 1, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 1, 10000000, 0, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 1, 10000000, 0, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 1, 111111, 1, 10000000, 1, 0, 11999, 107991, 12, 431964, 431964],
  [2021, 1, 111111, 1, 10000000, 1, 701, 11999, 107991, 5, 179985, 179985],
  [2021, 2, 83333, 0, 2900000, 0, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 0, 2900000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 0, 2900000, 1, 0, 7999, 71991, 12, 287964, 0],
  [2021, 2, 83333, 0, 2900000, 1, 701, 7999, 71991, 5, 119985, 0],
  [2021, 2, 83333, 0, 2900100, 0, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 0, 2900100, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 0, 2900100, 1, 0, 7999, 71991, 12, 287964, 132],
  [2021, 2, 83333, 0, 2900100, 1, 701, 7999, 71991, 5, 119985, 132],
  [2021, 2, 83333, 0, 3200000, 0, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 0, 3200000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 0, 3200000, 1, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 0, 3200000, 1, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 0, 3548000, 0, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 0, 3548000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 0, 3548000, 1, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 0, 3548000, 1, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 0, 3700000, 0, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 0, 3700000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 0, 3700000, 1, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 0, 3700000, 1, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 0, 4000000, 0, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 0, 4000000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 0, 4000000, 1, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 0, 4000000, 1, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 0, 10000000, 0, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 0, 10000000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 0, 10000000, 1, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 0, 10000000, 1, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 1, 2900000, 0, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 1, 2900000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 1, 2900000, 1, 0, 7999, 71991, 12, 287964, 0],
  [2021, 2, 83333, 1, 2900000, 1, 701, 7999, 71991, 5, 119985, 0],
  [2021, 2, 83333, 1, 2900100, 0, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 1, 2900100, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 1, 2900100, 1, 0, 7999, 71991, 12, 287964, 0],
  [2021, 2, 83333, 1, 2900100, 1, 701, 7999, 71991, 5, 119985, 0],
  [2021, 2, 83333, 1, 3200000, 0, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 1, 3200000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 1, 3200000, 1, 0, 7999, 71991, 12, 287964, 0],
  [2021, 2, 83333, 1, 3200000, 1, 701, 7999, 71991, 5, 119985, 0],
  [2021, 2, 83333, 1, 3548000, 0, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 1, 3548000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 1, 3548000, 1, 0, 7999, 71991, 12, 287964, 0],
  [2021, 2, 83333, 1, 3548000, 1, 701, 7999, 71991, 5, 119985, 0],
  [2021, 2, 83333, 1, 3700000, 0, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 1, 3700000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 1, 3700000, 1, 0, 7999, 71991, 12, 287964, 0],
  [2021, 2, 83333, 1, 3700000, 1, 701, 7999, 71991, 5, 119985, 0],
  [2021, 2, 83333, 1, 4000000, 0, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 1, 4000000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 1, 4000000, 1, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 1, 4000000, 1, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 1, 10000000, 0, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 1, 10000000, 0, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 83333, 1, 10000000, 1, 0, 7999, 71991, 12, 287964, 287964],
  [2021, 2, 83333, 1, 10000000, 1, 701, 7999, 71991, 5, 119985, 119985],
  [2021, 2, 100000, 0, 2900000, 0, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 0, 2900000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 0, 2900000, 1, 0, 9600, 86400, 12, 345600, 0],
  [2021, 2, 100000, 0, 2900000, 1, 701, 9600, 86400, 5, 144000, 0],
  [2021, 2, 100000, 0, 2900100, 0, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 0, 2900100, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 0, 2900100, 1, 0, 9600, 86400, 12, 345600, 132],
  [2021, 2, 100000, 0, 2900100, 1, 701, 9600, 86400, 5, 144000, 132],
  [2021, 2, 100000, 0, 3200000, 0, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 0, 3200000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 0, 3200000, 1, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 0, 3200000, 1, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 0, 3548000, 0, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 0, 3548000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 0, 3548000, 1, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 0, 3548000, 1, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 0, 3700000, 0, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 0, 3700000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 0, 3700000, 1, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 0, 3700000, 1, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 0, 4000000, 0, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 0, 4000000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 0, 4000000, 1, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 0, 4000000, 1, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 0, 10000000, 0, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 0, 10000000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 0, 10000000, 1, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 0, 10000000, 1, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 1, 2900000, 0, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 1, 2900000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 1, 2900000, 1, 0, 9600, 86400, 12, 345600, 0],
  [2021, 2, 100000, 1, 2900000, 1, 701, 9600, 86400, 5, 144000, 0],
  [2021, 2, 100000, 1, 2900100, 0, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 1, 2900100, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 1, 2900100, 1, 0, 9600, 86400, 12, 345600, 0],
  [2021, 2, 100000, 1, 2900100, 1, 701, 9600, 86400, 5, 144000, 0],
  [2021, 2, 100000, 1, 3200000, 0, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 1, 3200000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 1, 3200000, 1, 0, 9600, 86400, 12, 345600, 0],
  [2021, 2, 100000, 1, 3200000, 1, 701, 9600, 86400, 5, 144000, 0],
  [2021, 2, 100000, 1, 3548000, 0, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 1, 3548000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 1, 3548000, 1, 0, 9600, 86400, 12, 345600, 0],
  [2021, 2, 100000, 1, 3548000, 1, 701, 9600, 86400, 5, 144000, 0],
  [2021, 2, 100000, 1, 3700000, 0, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 1, 3700000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 1, 3700000, 1, 0, 9600, 86400, 12, 345600, 0],
  [2021, 2, 100000, 1, 3700000, 1, 701, 9600, 86400, 5, 144000, 0],
  [2021, 2, 100000, 1, 4000000, 0, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 1, 4000000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 1, 4000000, 1, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 1, 4000000, 1, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 1, 10000000, 0, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 1, 10000000, 0, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 100000, 1, 10000000, 1, 0, 9600, 86400, 12, 345600, 345600],
  [2021, 2, 100000, 1, 10000000, 1, 701, 9600, 86400, 5, 144000, 144000],
  [2021, 2, 111111, 0, 2900000, 0, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 0, 2900000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 0, 2900000, 1, 0, 10666, 95994, 12, 383976, 0],
  [2021, 2, 111111, 0, 2900000, 1, 701, 10666, 95994, 5, 159990, 0],
  [2021, 2, 111111, 0, 2900100, 0, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 0, 2900100, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 0, 2900100, 1, 0, 10666, 95994, 12, 383976, 132],
  [2021, 2, 111111, 0, 2900100, 1, 701, 10666, 95994, 5, 159990, 132],
  [2021, 2, 111111, 0, 3200000, 0, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 0, 3200000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 0, 3200000, 1, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 0, 3200000, 1, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 0, 3548000, 0, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 0, 3548000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 0, 3548000, 1, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 0, 3548000, 1, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 0, 3700000, 0, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 0, 3700000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 0, 3700000, 1, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 0, 3700000, 1, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 0, 4000000, 0, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 0, 4000000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 0, 4000000, 1, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 0, 4000000, 1, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 0, 10000000, 0, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 0, 10000000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 0, 10000000, 1, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 0, 10000000, 1, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 1, 2900000, 0, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 1, 2900000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 1, 2900000, 1, 0, 10666, 95994, 12, 383976, 0],
  [2021, 2, 111111, 1, 2900000, 1, 701, 10666, 95994, 5, 159990, 0],
  [2021, 2, 111111, 1, 2900100, 0, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 1, 2900100, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 1, 2900100, 1, 0, 10666, 95994, 12, 383976, 0],
  [2021, 2, 111111, 1, 2900100, 1, 701, 10666, 95994, 5, 159990, 0],
  [2021, 2, 111111, 1, 3200000, 0, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 1, 3200000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 1, 3200000, 1, 0, 10666, 95994, 12, 383976, 0],
  [2021, 2, 111111, 1, 3200000, 1, 701, 10666, 95994, 5, 159990, 0],
  [2021, 2, 111111, 1, 3548000, 0, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 1, 3548000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 1, 3548000, 1, 0, 10666, 95994, 12, 383976, 0],
  [2021, 2, 111111, 1, 3548000, 1, 701, 10666, 95994, 5, 159990, 0],
  [2021, 2, 111111, 1, 3700000, 0, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 1, 3700000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 1, 3700000, 1, 0, 10666, 95994, 12, 383976, 0],
  [2021, 2, 111111, 1, 3700000, 1, 701, 10666, 95994, 5, 159990, 0],
  [2021, 2, 111111, 1, 4000000, 0, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 1, 4000000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 1, 4000000, 1, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 1, 4000000, 1, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 1, 10000000, 0, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 1, 10000000, 0, 701, 10666, 95994, 5, 159990, 159990],
  [2021, 2, 111111, 1, 10000000, 1, 0, 10666, 95994, 12, 383976, 383976],
  [2021, 2, 111111, 1, 10000000, 1, 701, 10666, 95994, 5, 159990, 159990],
  [2022, 0, 83333, 0, 2900000, 0, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 0, 2900000, 0, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 0, 2900000, 1, 0, 9999, 179982, 12, 719928, 0],
  [2022, 0, 83333, 0, 2900000, 1, 701, 9999, 179982, 5, 299970, 0],
  [2022, 0, 83333, 0, 2900100, 0, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 0, 2900100, 0, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 0, 2900100, 1, 0, 9999, 179982, 12, 719928, 132],
  [2022, 0, 83333, 0, 2900100, 1, 701, 9999, 179982, 5, 299970, 132],
  [2022, 0, 83333, 0, 3200000, 0, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 0, 3200000, 0, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 0, 3200000, 1, 0, 9999, 179982, 12, 719928, 400000],
  [2022, 0, 83333, 0, 3200000, 1, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 0, 3548000, 0, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 0, 3548000, 0, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 0, 3548000, 1, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 0, 3548000, 1, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 0, 3700000, 0, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 0, 3700000, 0, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 0, 3700000, 1, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 0, 3700000, 1, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 0, 4000000, 0, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 0, 4000000, 0, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 0, 4000000, 1, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 0, 4000000, 1, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 0, 10000000, 0, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 0, 10000000, 0, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 0, 10000000, 1, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 0, 10000000, 1, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 1, 2900000, 0, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 1, 2900000, 0, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 1, 2900000, 1, 0, 9999, 179982, 12, 719928, 0],
  [2022, 0, 83333, 1, 2900000, 1, 701, 9999, 179982, 5, 299970, 0],
  [2022, 0, 83333, 1, 2900100, 0, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 1, 2900100, 0, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 1, 2900100, 1, 0, 9999, 179982, 12, 719928, 0],
  [2022, 0, 83333, 1, 2900100, 1, 701, 9999, 179982, 5, 299970, 0],
  [2022, 0, 83333, 1, 3200000, 0, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 1, 3200000, 0, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 1, 3200000, 1, 0, 9999, 179982, 12, 719928, 0],
  [2022, 0, 83333, 1, 3200000, 1, 701, 9999, 179982, 5, 299970, 0],
  [2022, 0, 83333, 1, 3548000, 0, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 1, 3548000, 0, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 1, 3548000, 1, 0, 9999, 179982, 12, 719928, 0],
  [2022, 0, 83333, 1, 3548000, 1, 701, 9999, 179982, 5, 299970, 0],
  [2022, 0, 83333, 1, 3700000, 0, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 1, 3700000, 0, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 1, 3700000, 1, 0, 9999, 179982, 12, 719928, 0],
  [2022, 0, 83333, 1, 3700000, 1, 701, 9999, 179982, 5, 299970, 0],
  [2022, 0, 83333, 1, 4000000, 0, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 1, 4000000, 0, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 1, 4000000, 1, 0, 9999, 179982, 12, 719928, 400000],
  [2022, 0, 83333, 1, 4000000, 1, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 1, 10000000, 0, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 1, 10000000, 0, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 83333, 1, 10000000, 1, 0, 9999, 179982, 12, 719928, 719928],
  [2022, 0, 83333, 1, 10000000, 1, 701, 9999, 179982, 5, 299970, 299970],
  [2022, 0, 100000, 0, 2900000, 0, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 0, 2900000, 0, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 0, 2900000, 1, 0, 12000, 216000, 12, 864000, 0],
  [2022, 0, 100000, 0, 2900000, 1, 701, 12000, 216000, 5, 360000, 0],
  [2022, 0, 100000, 0, 2900100, 0, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 0, 2900100, 0, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 0, 2900100, 1, 0, 12000, 216000, 12, 864000, 132],
  [2022, 0, 100000, 0, 2900100, 1, 701, 12000, 216000, 5, 360000, 132],
  [2022, 0, 100000, 0, 3200000, 0, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 0, 3200000, 0, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 0, 3200000, 1, 0, 12000, 216000, 12, 864000, 400000],
  [2022, 0, 100000, 0, 3200000, 1, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 0, 3548000, 0, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 0, 3548000, 0, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 0, 3548000, 1, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 0, 3548000, 1, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 0, 3700000, 0, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 0, 3700000, 0, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 0, 3700000, 1, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 0, 3700000, 1, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 0, 4000000, 0, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 0, 4000000, 0, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 0, 4000000, 1, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 0, 4000000, 1, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 0, 10000000, 0, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 0, 10000000, 0, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 0, 10000000, 1, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 0, 10000000, 1, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 1, 2900000, 0, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 1, 2900000, 0, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 1, 2900000, 1, 0, 12000, 216000, 12, 864000, 0],
  [2022, 0, 100000, 1, 2900000, 1, 701, 12000, 216000, 5, 360000, 0],
  [2022, 0, 100000, 1, 2900100, 0, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 1, 2900100, 0, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 1, 2900100, 1, 0, 12000, 216000, 12, 864000, 0],
  [2022, 0, 100000, 1, 2900100, 1, 701, 12000, 216000, 5, 360000, 0],
  [2022, 0, 100000, 1, 3200000, 0, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 1, 3200000, 0, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 1, 3200000, 1, 0, 12000, 216000, 12, 864000, 0],
  [2022, 0, 100000, 1, 3200000, 1, 701, 12000, 216000, 5, 360000, 0],
  [2022, 0, 100000, 1, 3548000, 0, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 1, 3548000, 0, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 1, 3548000, 1, 0, 12000, 216000, 12, 864000, 0],
  [2022, 0, 100000, 1, 3548000, 1, 701, 12000, 216000, 5, 360000, 0],
  [2022, 0, 100000, 1, 3700000, 0, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 1, 3700000, 0, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 1, 3700000, 1, 0, 12000, 216000, 12, 864000, 0],
  [2022, 0, 100000, 1, 3700000, 1, 701, 12000, 216000, 5, 360000, 0],
  [2022, 0, 100000, 1, 4000000, 0, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 1, 4000000, 0, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 1, 4000000, 1, 0, 12000, 216000, 12, 864000, 400000],
  [2022, 0, 100000, 1, 4000000, 1, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 1, 10000000, 0, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 1, 10000000, 0, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 100000, 1, 10000000, 1, 0, 12000, 216000, 12, 864000, 864000],
  [2022, 0, 100000, 1, 10000000, 1, 701, 12000, 216000, 5, 360000, 360000],
  [2022, 0, 111111, 0, 2900000, 0, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 0, 2900000, 0, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 0, 2900000, 1, 0, 13333, 239994, 12, 959976, 0],
  [2022, 0, 111111, 0, 2900000, 1, 701, 13333, 239994, 5, 399990, 0],
  [2022, 0, 111111, 0, 2900100, 0, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 0, 2900100, 0, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 0, 2900100, 1, 0, 13333, 239994, 12, 959976, 132],
  [2022, 0, 111111, 0, 2900100, 1, 701, 13333, 239994, 5, 399990, 132],
  [2022, 0, 111111, 0, 3200000, 0, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 0, 3200000, 0, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 0, 3200000, 1, 0, 13333, 239994, 12, 959976, 400000],
  [2022, 0, 111111, 0, 3200000, 1, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 0, 3548000, 0, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 0, 3548000, 0, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 0, 3548000, 1, 0, 13333, 239994, 12, 959976, 864000],
  [2022, 0, 111111, 0, 3548000, 1, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 0, 3700000, 0, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 0, 3700000, 0, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 0, 3700000, 1, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 0, 3700000, 1, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 0, 4000000, 0, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 0, 4000000, 0, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 0, 4000000, 1, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 0, 4000000, 1, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 0, 10000000, 0, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 0, 10000000, 0, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 0, 10000000, 1, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 0, 10000000, 1, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 1, 2900000, 0, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 1, 2900000, 0, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 1, 2900000, 1, 0, 13333, 239994, 12, 959976, 0],
  [2022, 0, 111111, 1, 2900000, 1, 701, 13333, 239994, 5, 399990, 0],
  [2022, 0, 111111, 1, 2900100, 0, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 1, 2900100, 0, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 1, 2900100, 1, 0, 13333, 239994, 12, 959976, 0],
  [2022, 0, 111111, 1, 2900100, 1, 701, 13333, 239994, 5, 399990, 0],
  [2022, 0, 111111, 1, 3200000, 0, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 1, 3200000, 0, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 1, 3200000, 1, 0, 13333, 239994, 12, 959976, 0],
  [2022, 0, 111111, 1, 3200000, 1, 701, 13333, 239994, 5, 399990, 0],
  [2022, 0, 111111, 1, 3548000, 0, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 1, 3548000, 0, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 1, 3548000, 1, 0, 13333, 239994, 12, 959976, 0],
  [2022, 0, 111111, 1, 3548000, 1, 701, 13333, 239994, 5, 399990, 0],
  [2022, 0, 111111, 1, 3700000, 0, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 1, 3700000, 0, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 1, 3700000, 1, 0, 13333, 239994, 12, 959976, 0],
  [2022, 0, 111111, 1, 3700000, 1, 701, 13333, 239994, 5, 399990, 0],
  [2022, 0, 111111, 1, 4000000, 0, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 1, 4000000, 0, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 1, 4000000, 1, 0, 13333, 239994, 12, 959976, 400000],
  [2022, 0, 111111, 1, 4000000, 1, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 1, 10000000, 0, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 1, 10000000, 0, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 0, 111111, 1, 10000000, 1, 0, 13333, 239994, 12, 959976, 959976],
  [2022, 0, 111111, 1, 10000000, 1, 701, 13333, 239994, 5, 399990, 399990],
  [2022, 1, 83333, 0, 2900000, 0, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 0, 2900000, 0, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 0, 2900000, 1, 0, 8999, 161982, 12, 647928, 0],
  [2022, 1, 83333, 0, 2900000, 1, 701, 8999, 161982, 5, 269970, 0],
  [2022, 1, 83333, 0, 2900100, 0, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 0, 2900100, 0, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 0, 2900100, 1, 0, 8999, 161982, 12, 647928, 132],
  [2022, 1, 83333, 0, 2900100, 1, 701, 8999, 161982, 5, 269970, 132],
  [2022, 1, 83333, 0, 3200000, 0, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 0, 3200000, 0, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 0, 3200000, 1, 0, 8999, 161982, 12, 647928, 400000],
  [2022, 1, 83333, 0, 3200000, 1, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 0, 3548000, 0, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 0, 3548000, 0, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 0, 3548000, 1, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 0, 3548000, 1, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 0, 3700000, 0, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 0, 3700000, 0, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 0, 3700000, 1, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 0, 3700000, 1, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 0, 4000000, 0, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 0, 4000000, 0, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 0, 4000000, 1, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 0, 4000000, 1, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 0, 10000000, 0, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 0, 10000000, 0, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 0, 10000000, 1, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 0, 10000000, 1, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 1, 2900000, 0, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 1, 2900000, 0, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 1, 2900000, 1, 0, 8999, 161982, 12, 647928, 0],
  [2022, 1, 83333, 1, 2900000, 1, 701, 8999, 161982, 5, 269970, 0],
  [2022, 1, 83333, 1, 2900100, 0, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 1, 2900100, 0, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 1, 2900100, 1, 0, 8999, 161982, 12, 647928, 0],
  [2022, 1, 83333, 1, 2900100, 1, 701, 8999, 161982, 5, 269970, 0],
  [2022, 1, 83333, 1, 3200000, 0, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 1, 3200000, 0, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 1, 3200000, 1, 0, 8999, 161982, 12, 647928, 0],
  [2022, 1, 83333, 1, 3200000, 1, 701, 8999, 161982, 5, 269970, 0],
  [2022, 1, 83333, 1, 3548000, 0, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 1, 3548000, 0, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 1, 3548000, 1, 0, 8999, 161982, 12, 647928, 0],
  [2022, 1, 83333, 1, 3548000, 1, 701, 8999, 161982, 5, 269970, 0],
  [2022, 1, 83333, 1, 3700000, 0, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 1, 3700000, 0, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 1, 3700000, 1, 0, 8999, 161982, 12, 647928, 0],
  [2022, 1, 83333, 1, 3700000, 1, 701, 8999, 161982, 5, 269970, 0],
  [2022, 1, 83333, 1, 4000000, 0, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 1, 4000000, 0, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 1, 4000000, 1, 0, 8999, 161982, 12, 647928, 400000],
  [2022, 1, 83333, 1, 4000000, 1, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 1, 10000000, 0, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 1, 10000000, 0, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 83333, 1, 10000000, 1, 0, 8999, 161982, 12, 647928, 647928],
  [2022, 1, 83333, 1, 10000000, 1, 701, 8999, 161982, 5, 269970, 269970],
  [2022, 1, 100000, 0, 2900000, 0, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 0, 2900000, 0, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 0, 2900000, 1, 0, 10800, 194400, 12, 777600, 0],
  [2022, 1, 100000, 0, 2900000, 1, 701, 10800, 194400, 5, 324000, 0],
  [2022, 1, 100000, 0, 2900100, 0, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 0, 2900100, 0, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 0, 2900100, 1, 0, 10800, 194400, 12, 777600, 132],
  [2022, 1, 100000, 0, 2900100, 1, 701, 10800, 194400, 5, 324000, 132],
  [2022, 1, 100000, 0, 3200000, 0, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 0, 3200000, 0, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 0, 3200000, 1, 0, 10800, 194400, 12, 777600, 400000],
  [2022, 1, 100000, 0, 3200000, 1, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 0, 3548000, 0, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 0, 3548000, 0, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 0, 3548000, 1, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 0, 3548000, 1, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 0, 3700000, 0, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 0, 3700000, 0, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 0, 3700000, 1, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 0, 3700000, 1, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 0, 4000000, 0, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 0, 4000000, 0, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 0, 4000000, 1, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 0, 4000000, 1, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 0, 10000000, 0, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 0, 10000000, 0, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 0, 10000000, 1, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 0, 10000000, 1, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 1, 2900000, 0, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 1, 2900000, 0, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 1, 2900000, 1, 0, 10800, 194400, 12, 777600, 0],
  [2022, 1, 100000, 1, 2900000, 1, 701, 10800, 194400, 5, 324000, 0],
  [2022, 1, 100000, 1, 2900100, 0, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 1, 2900100, 0, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 1, 2900100, 1, 0, 10800, 194400, 12, 777600, 0],
  [2022, 1, 100000, 1, 2900100, 1, 701, 10800, 194400, 5, 324000, 0],
  [2022, 1, 100000, 1, 3200000, 0, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 1, 3200000, 0, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 1, 3200000, 1, 0, 10800, 194400, 12, 777600, 0],
  [2022, 1, 100000, 1, 3200000, 1, 701, 10800, 194400, 5, 324000, 0],
  [2022, 1, 100000, 1, 3548000, 0, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 1, 3548000, 0, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 1, 3548000, 1, 0, 10800, 194400, 12, 777600, 0],
  [2022, 1, 100000, 1, 3548000, 1, 701, 10800, 194400, 5, 324000, 0],
  [2022, 1, 100000, 1, 3700000, 0, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 1, 3700000, 0, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 1, 3700000, 1, 0, 10800, 194400, 12, 777600, 0],
  [2022, 1, 100000, 1, 3700000, 1, 701, 10800, 194400, 5, 324000, 0],
  [2022, 1, 100000, 1, 4000000, 0, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 1, 4000000, 0, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 1, 4000000, 1, 0, 10800, 194400, 12, 777600, 400000],
  [2022, 1, 100000, 1, 4000000, 1, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 1, 10000000, 0, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 1, 10000000, 0, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 100000, 1, 10000000, 1, 0, 10800, 194400, 12, 777600, 777600],
  [2022, 1, 100000, 1, 10000000, 1, 701, 10800, 194400, 5, 324000, 324000],
  [2022, 1, 111111, 0, 2900000, 0, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 0, 2900000, 0, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 0, 2900000, 1, 0, 11999, 215982, 12, 863928, 0],
  [2022, 1, 111111, 0, 2900000, 1, 701, 11999, 215982, 5, 359970, 0],
  [2022, 1, 111111, 0, 2900100, 0, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 0, 2900100, 0, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 0, 2900100, 1, 0, 11999, 215982, 12, 863928, 132],
  [2022, 1, 111111, 0, 2900100, 1, 701, 11999, 215982, 5, 359970, 132],
  [2022, 1, 111111, 0, 3200000, 0, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 0, 3200000, 0, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 0, 3200000, 1, 0, 11999, 215982, 12, 863928, 400000],
  [2022, 1, 111111, 0, 3200000, 1, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 0, 3548000, 0, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 0, 3548000, 0, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 0, 3548000, 1, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 0, 3548000, 1, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 0, 3700000, 0, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 0, 3700000, 0, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 0, 3700000, 1, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 0, 3700000, 1, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 0, 4000000, 0, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 0, 4000000, 0, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 0, 4000000, 1, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 0, 4000000, 1, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 0, 10000000, 0, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 0, 10000000, 0, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 0, 10000000, 1, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 0, 10000000, 1, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 1, 2900000, 0, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 1, 2900000, 0, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 1, 2900000, 1, 0, 11999, 215982, 12, 863928, 0],
  [2022, 1, 111111, 1, 2900000, 1, 701, 11999, 215982, 5, 359970, 0],
  [2022, 1, 111111, 1, 2900100, 0, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 1, 2900100, 0, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 1, 2900100, 1, 0, 11999, 215982, 12, 863928, 0],
  [2022, 1, 111111, 1, 2900100, 1, 701, 11999, 215982, 5, 359970, 0],
  [2022, 1, 111111, 1, 3200000, 0, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 1, 3200000, 0, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 1, 3200000, 1, 0, 11999, 215982, 12, 863928, 0],
  [2022, 1, 111111, 1, 3200000, 1, 701, 11999, 215982, 5, 359970, 0],
  [2022, 1, 111111, 1, 3548000, 0, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 1, 3548000, 0, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 1, 3548000, 1, 0, 11999, 215982, 12, 863928, 0],
  [2022, 1, 111111, 1, 3548000, 1, 701, 11999, 215982, 5, 359970, 0],
  [2022, 1, 111111, 1, 3700000, 0, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 1, 3700000, 0, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 1, 3700000, 1, 0, 11999, 215982, 12, 863928, 0],
  [2022, 1, 111111, 1, 3700000, 1, 701, 11999, 215982, 5, 359970, 0],
  [2022, 1, 111111, 1, 4000000, 0, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 1, 4000000, 0, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 1, 4000000, 1, 0, 11999, 215982, 12, 863928, 400000],
  [2022, 1, 111111, 1, 4000000, 1, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 1, 10000000, 0, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 1, 10000000, 0, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 1, 111111, 1, 10000000, 1, 0, 11999, 215982, 12, 863928, 863928],
  [2022, 1, 111111, 1, 10000000, 1, 701, 11999, 215982, 5, 359970, 359970],
  [2022, 2, 83333, 0, 2900000, 0, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 0, 2900000, 0, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 0, 2900000, 1, 0, 7999, 143982, 12, 575928, 0],
  [2022, 2, 83333, 0, 2900000, 1, 701, 7999, 143982, 5, 239970, 0],
  [2022, 2, 83333, 0, 2900100, 0, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 0, 2900100, 0, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 0, 2900100, 1, 0, 7999, 143982, 12, 575928, 132],
  [2022, 2, 83333, 0, 2900100, 1, 701, 7999, 143982, 5, 239970, 132],
  [2022, 2, 83333, 0, 3200000, 0, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 0, 3200000, 0, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 0, 3200000, 1, 0, 7999, 143982, 12, 575928, 400000],
  [2022, 2, 83333, 0, 3200000, 1, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 0, 3548000, 0, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 0, 3548000, 0, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 0, 3548000, 1, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 0, 3548000, 1, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 0, 3700000, 0, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 0, 3700000, 0, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 0, 3700000, 1, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 0, 3700000, 1, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 0, 4000000, 0, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 0, 4000000, 0, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 0, 4000000, 1, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 0, 4000000, 1, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 0, 10000000, 0, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 0, 10000000, 0, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 0, 10000000, 1, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 0, 10000000, 1, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 1, 2900000, 0, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 1, 2900000, 0, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 1, 2900000, 1, 0, 7999, 143982, 12, 575928, 0],
  [2022, 2, 83333, 1, 2900000, 1, 701, 7999, 143982, 5, 239970, 0],
  [2022, 2, 83333, 1, 2900100, 0, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 1, 2900100, 0, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 1, 2900100, 1, 0, 7999, 143982, 12, 575928, 0],
  [2022, 2, 83333, 1, 2900100, 1, 701, 7999, 143982, 5, 239970, 0],
  [2022, 2, 83333, 1, 3200000, 0, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 1, 3200000, 0, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 1, 3200000, 1, 0, 7999, 143982, 12, 575928, 0],
  [2022, 2, 83333, 1, 3200000, 1, 701, 7999, 143982, 5, 239970, 0],
  [2022, 2, 83333, 1, 3548000, 0, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 1, 3548000, 0, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 1, 3548000, 1, 0, 7999, 143982, 12, 575928, 0],
  [2022, 2, 83333, 1, 3548000, 1, 701, 7999, 143982, 5, 239970, 0],
  [2022, 2, 83333, 1, 3700000, 0, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 1, 3700000, 0, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 1, 3700000, 1, 0, 7999, 143982, 12, 575928, 0],
  [2022, 2, 83333, 1, 3700000, 1, 701, 7999, 143982, 5, 239970, 0],
  [2022, 2, 83333, 1, 4000000, 0, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 1, 4000000, 0, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 1, 4000000, 1, 0, 7999, 143982, 12, 575928, 400000],
  [2022, 2, 83333, 1, 4000000, 1, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 1, 10000000, 0, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 1, 10000000, 0, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 83333, 1, 10000000, 1, 0, 7999, 143982, 12, 575928, 575928],
  [2022, 2, 83333, 1, 10000000, 1, 701, 7999, 143982, 5, 239970, 239970],
  [2022, 2, 100000, 0, 2900000, 0, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 0, 2900000, 0, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 0, 2900000, 1, 0, 9600, 172800, 12, 691200, 0],
  [2022, 2, 100000, 0, 2900000, 1, 701, 9600, 172800, 5, 288000, 0],
  [2022, 2, 100000, 0, 2900100, 0, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 0, 2900100, 0, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 0, 2900100, 1, 0, 9600, 172800, 12, 691200, 132],
  [2022, 2, 100000, 0, 2900100, 1, 701, 9600, 172800, 5, 288000, 132],
  [2022, 2, 100000, 0, 3200000, 0, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 0, 3200000, 0, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 0, 3200000, 1, 0, 9600, 172800, 12, 691200, 400000],
  [2022, 2, 100000, 0, 3200000, 1, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 0, 3548000, 0, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 0, 3548000, 0, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 0, 3548000, 1, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 0, 3548000, 1, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 0, 3700000, 0, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 0, 3700000, 0, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 0, 3700000, 1, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 0, 3700000, 1, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 0, 4000000, 0, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 0, 4000000, 0, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 0, 4000000, 1, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 0, 4000000, 1, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 0, 10000000, 0, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 0, 10000000, 0, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 0, 10000000, 1, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 0, 10000000, 1, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 1, 2900000, 0, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 1, 2900000, 0, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 1, 2900000, 1, 0, 9600, 172800, 12, 691200, 0],
  [2022, 2, 100000, 1, 2900000, 1, 701, 9600, 172800, 5, 288000, 0],
  [2022, 2, 100000, 1, 2900100, 0, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 1, 2900100, 0, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 1, 2900100, 1, 0, 9600, 172800, 12, 691200, 0],
  [2022, 2, 100000, 1, 2900100, 1, 701, 9600, 172800, 5, 288000, 0],
  [2022, 2, 100000, 1, 3200000, 0, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 1, 3200000, 0, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 1, 3200000, 1, 0, 9600, 172800, 12, 691200, 0],
  [2022, 2, 100000, 1, 3200000, 1, 701, 9600, 172800, 5, 288000, 0],
  [2022, 2, 100000, 1, 3548000, 0, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 1, 3548000, 0, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 1, 3548000, 1, 0, 9600, 172800, 12, 691200, 0],
  [2022, 2, 100000, 1, 3548000, 1, 701, 9600, 172800, 5, 288000, 0],
  [2022, 2, 100000, 1, 3700000, 0, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 1, 3700000, 0, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 1, 3700000, 1, 0, 9600, 172800, 12, 691200, 0],
  [2022, 2, 100000, 1, 3700000, 1, 701, 9600, 172800, 5, 288000, 0],
  [2022, 2, 100000, 1, 4000000, 0, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 1, 4000000, 0, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 1, 4000000, 1, 0, 9600, 172800, 12, 691200, 400000],
  [2022, 2, 100000, 1, 4000000, 1, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 1, 10000000, 0, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 1, 10000000, 0, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 100000, 1, 10000000, 1, 0, 9600, 172800, 12, 691200, 691200],
  [2022, 2, 100000, 1, 10000000, 1, 701, 9600, 172800, 5, 288000, 288000],
  [2022, 2, 111111, 0, 2900000, 0, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 0, 2900000, 0, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 0, 2900000, 1, 0, 10666, 191988, 12, 767952, 0],
  [2022, 2, 111111, 0, 2900000, 1, 701, 10666, 191988, 5, 319980, 0],
  [2022, 2, 111111, 0, 2900100, 0, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 0, 2900100, 0, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 0, 2900100, 1, 0, 10666, 191988, 12, 767952, 132],
  [2022, 2, 111111, 0, 2900100, 1, 701, 10666, 191988, 5, 319980, 132],
  [2022, 2, 111111, 0, 3200000, 0, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 0, 3200000, 0, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 0, 3200000, 1, 0, 10666, 191988, 12, 767952, 400000],
  [2022, 2, 111111, 0, 3200000, 1, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 0, 3548000, 0, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 0, 3548000, 0, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 0, 3548000, 1, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 0, 3548000, 1, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 0, 3700000, 0, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 0, 3700000, 0, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 0, 3700000, 1, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 0, 3700000, 1, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 0, 4000000, 0, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 0, 4000000, 0, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 0, 4000000, 1, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 0, 4000000, 1, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 0, 10000000, 0, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 0, 10000000, 0, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 0, 10000000, 1, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 0, 10000000, 1, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 1, 2900000, 0, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 1, 2900000, 0, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 1, 2900000, 1, 0, 10666, 191988, 12, 767952, 0],
  [2022, 2, 111111, 1, 2900000, 1, 701, 10666, 191988, 5, 319980, 0],
  [2022, 2, 111111, 1, 2900100, 0, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 1, 2900100, 0, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 1, 2900100, 1, 0, 10666, 191988, 12, 767952, 0],
  [2022, 2, 111111, 1, 2900100, 1, 701, 10666, 191988, 5, 319980, 0],
  [2022, 2, 111111, 1, 3200000, 0, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 1, 3200000, 0, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 1, 3200000, 1, 0, 10666, 191988, 12, 767952, 0],
  [2022, 2, 111111, 1, 3200000, 1, 701, 10666, 191988, 5, 319980, 0],
  [2022, 2, 111111, 1, 3548000, 0, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 1, 3548000, 0, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 1, 3548000, 1, 0, 10666, 191988, 12, 767952, 0],
  [2022, 2, 111111, 1, 3548000, 1, 701, 10666, 191988, 5, 319980, 0],
  [2022, 2, 111111, 1, 3700000, 0, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 1, 3700000, 0, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 1, 3700000, 1, 0, 10666, 191988, 12, 767952, 0],
  [2022, 2, 111111, 1, 3700000, 1, 701, 10666, 191988, 5, 319980, 0],
  [2022, 2, 111111, 1, 4000000, 0, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 1, 4000000, 0, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 1, 4000000, 1, 0, 10666, 191988, 12, 767952, 400000],
  [2022, 2, 111111, 1, 4000000, 1, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 1, 10000000, 0, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 1, 10000000, 0, 701, 10666, 191988, 5, 319980, 319980],
  [2022, 2, 111111, 1, 10000000, 1, 0, 10666, 191988, 12, 767952, 767952],
  [2022, 2, 111111, 1, 10000000, 1, 701, 10666, 191988, 5, 319980, 319980]
]
-- END tabelleZwSt

set_option maxRecDepth 100000 in
/-- Lean und Rust rechnen auf allen 1 512 Gitterpunkten bitgleich. -/
theorem gitter_bitgleich : gitter = tabelleZwSt := by decide +kernel

end LeanRecht.Muenchen.Zweitwohnungsteuer
