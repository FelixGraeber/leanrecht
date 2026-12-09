/-!
# LeanRecht.Fristen.Kalender

Proleptisch-gregorianischer Kalender für die Fristberechnung nach §§ 187–193 BGB.

* Tageszählung `zuTagen` / `vonTagen`: Tag 0 ist der 1. März 0000 (proleptisch gregorianisch).
  Das „Märzjahr“ legt den Schalttag an das Jahresende; dadurch ist `jahresBasis` eine
  geschlossene Formel ohne Fallunterscheidung.
* Die Bijektion ist **für alle Tage und alle gültigen Daten** bewiesen
  (`zuTagen_vonTagen`, `vonTagen_zuTagen`), nicht nur auf einem Testbereich.
* `julianischerTag` liefert die Julianische Tageszahl (JDN, Mittag) zur Gegenprobe.
* Ostersonntag nach der anonymen gregorianischen Osterformel (Meeus/Jones/Butcher);
  bewiesen für **jedes** Jahr: das Datum ist ein Sonntag zwischen dem 22. März und dem 25. April.

Die Rust-Spiegelung (`crates/leanrecht-fristen/src/kalender.rs`) bildet jede Funktion 1:1 ab.
-/

namespace LeanRecht.Fristen

/-! ## Datum und Schaltjahr -/

structure Datum where
  jahr : Nat
  monat : Nat
  tag : Nat
  deriving DecidableEq, Repr

/-- Gregorianische Schaltjahrregel. -/
def schaltjahr (y : Nat) : Bool := (y % 4 == 0 && y % 100 != 0) || y % 400 == 0

def tageImMonat (y m : Nat) : Nat :=
  match m with
  | 2 => if schaltjahr y then 29 else 28
  | 4 | 6 | 9 | 11 => 30
  | _ => 31

/-- Gültiges Kalenderdatum ab dem Jahr 1. -/
def Datum.gueltig (d : Datum) : Bool :=
  1 ≤ d.jahr && 1 ≤ d.monat && d.monat ≤ 12 && 1 ≤ d.tag && d.tag ≤ tageImMonat d.jahr d.monat

/-! ## Tageszählung -/

/-- Tage vom 1. März 0000 bis zum 1. März des Jahres `y`. -/
def jahresBasis (y : Nat) : Nat := 365 * y + y / 4 - y / 100 + y / 400

/-- Tag im Märzjahr (0 = 1. März, 305 = 31. Dezember, 306 = 1. Januar, 365 = 29. Februar). -/
def tagImMaerzjahr (m t : Nat) : Nat := (153 * ((m + 9) % 12) + 2) / 5 + t - 1

def zuTagen (d : Datum) : Nat :=
  jahresBasis (if d.monat ≤ 2 then d.jahr - 1 else d.jahr) + tagImMaerzjahr d.monat d.tag

/-- Märzjahr eines Tages: Schätzung `400 z / 146097` liegt höchstens eins daneben. -/
def maerzjahr (z : Nat) : Nat :=
  let y0 := 400 * z / 146097
  if jahresBasis (y0 + 1) ≤ z then y0 + 1 else if jahresBasis y0 ≤ z then y0 else y0 - 1

def vonTagen (z : Nat) : Datum :=
  let j := maerzjahr z
  let r := z - jahresBasis j
  let mp := (5 * r + 2) / 153
  let t := r - (153 * mp + 2) / 5 + 1
  if mp < 10 then ⟨j, mp + 3, t⟩ else ⟨j + 1, mp - 9, t⟩

/-- Julianische Tageszahl (JDN) des Tages `z`; 1. Januar 2000 ↦ 2451545. -/
def julianischerTag (z : Nat) : Nat := z + 1721120

/-! ## Wochentag -/

/-- Wochentage; `sonnabend` ist der Begriff des § 193 BGB. -/
inductive Wochentag where
  | montag
  | dienstag
  | mittwoch
  | donnerstag
  | freitag
  | sonnabend
  | sonntag
  deriving DecidableEq, Repr

/-- 0 = Montag … 5 = Sonnabend, 6 = Sonntag. Tag 0 (1. März 0000) war ein Mittwoch. -/
def wochentagNr (z : Nat) : Nat := (z + 2) % 7

def Wochentag.vonNr : Nat → Wochentag
  | 0 => .montag
  | 1 => .dienstag
  | 2 => .mittwoch
  | 3 => .donnerstag
  | 4 => .freitag
  | 5 => .sonnabend
  | _ => .sonntag

def wochentag (z : Nat) : Wochentag := Wochentag.vonNr (wochentagNr z)

/-! ## Ostersonntag (anonyme gregorianische Osterformel) -/

def osterH (y : Nat) : Nat :=
  let b := y / 100
  let g := (b - (b + 8) / 25 + 1) / 3
  (19 * (y % 19) + b - b / 4 - g + 15) % 30

def osterL (y : Nat) : Nat :=
  (32 + 2 * (y / 100 % 4) + 2 * (y % 100 / 4) - osterH y - y % 100 % 4) % 7

def osterM (y : Nat) : Nat := (y % 19 + 11 * osterH y + 22 * osterL y) / 451

/-- Tage vom 22. März bis Ostersonntag (`h + l - 7m`). -/
def osterVersatz (y : Nat) : Nat := osterH y + osterL y - 7 * osterM y

/-- Ostersonntag als Datum: Monat `(h + l - 7m + 114) / 31`, Tag `… % 31 + 1`. -/
def ostersonntag (y : Nat) : Datum :=
  let x := osterVersatz y + 114
  ⟨y, x / 31, x % 31 + 1⟩

/-- Ostersonntag als Tageszahl. -/
def osterTage (y : Nat) : Nat := zuTagen ⟨y, 3, 22⟩ + osterVersatz y

/-! ## Beispiele (Kernauswertung) -/

theorem schaltjahr_beispiele :
    schaltjahr 2000 = true ∧ schaltjahr 2024 = true ∧ schaltjahr 2026 = false ∧
    schaltjahr 2100 = false ∧ schaltjahr 1900 = false ∧ schaltjahr 2400 = true := by decide

theorem tageImMonat_beispiele :
    tageImMonat 2024 2 = 29 ∧ tageImMonat 2026 2 = 28 ∧ tageImMonat 2100 2 = 28 ∧
    tageImMonat 2000 2 = 29 ∧ tageImMonat 2026 4 = 30 ∧ tageImMonat 2026 12 = 31 := by decide

theorem tageszahl_beispiele :
    zuTagen ⟨2000, 1, 1⟩ = 730425 ∧ julianischerTag (zuTagen ⟨2000, 1, 1⟩) = 2451545 ∧
    vonTagen 730425 = ⟨2000, 1, 1⟩ ∧ zuTagen ⟨2024, 3, 1⟩ - zuTagen ⟨2024, 2, 28⟩ = 2 ∧
    zuTagen ⟨2026, 3, 1⟩ - zuTagen ⟨2026, 2, 28⟩ = 1 := by decide

theorem wochentag_beispiele :
    wochentag (zuTagen ⟨2000, 1, 1⟩) = .sonnabend ∧ wochentag (zuTagen ⟨1970, 1, 1⟩) = .donnerstag ∧
    wochentag (zuTagen ⟨2026, 12, 9⟩) = .mittwoch ∧ wochentag (zuTagen ⟨2026, 2, 28⟩) = .sonnabend ∧
    wochentag (zuTagen ⟨2024, 2, 29⟩) = .donnerstag ∧ wochentag (zuTagen ⟨1, 1, 1⟩) = .montag := by
  decide

theorem ostersonntag_2024_bis_2030 :
    ostersonntag 2024 = ⟨2024, 3, 31⟩ ∧ ostersonntag 2025 = ⟨2025, 4, 20⟩ ∧
    ostersonntag 2026 = ⟨2026, 4, 5⟩ ∧ ostersonntag 2027 = ⟨2027, 3, 28⟩ ∧
    ostersonntag 2028 = ⟨2028, 4, 16⟩ ∧ ostersonntag 2029 = ⟨2029, 4, 1⟩ ∧
    ostersonntag 2030 = ⟨2030, 4, 21⟩ := by decide

theorem ostersonntag_grenzfaelle :
    ostersonntag 1818 = ⟨1818, 3, 22⟩ ∧ ostersonntag 2285 = ⟨2285, 3, 22⟩ ∧
    ostersonntag 1943 = ⟨1943, 4, 25⟩ ∧ ostersonntag 2038 = ⟨2038, 4, 25⟩ ∧
    ostersonntag 1954 = ⟨1954, 4, 18⟩ ∧ ostersonntag 1981 = ⟨1981, 4, 19⟩ := by decide

/-! ## Jahresbasis: Schrittweite, Monotonie, Eindeutigkeit -/

theorem basis_schritt (y : Nat) :
    jahresBasis y + 365 ≤ jahresBasis (y + 1) ∧ jahresBasis (y + 1) ≤ jahresBasis y + 366 := by
  unfold jahresBasis; omega

theorem basis_mono {y1 y2 : Nat} (h : y1 < y2) : jahresBasis y1 + 365 ≤ jahresBasis y2 := by
  induction y2 with
  | zero => omega
  | succ n ih =>
    have := basis_schritt n
    rcases Nat.lt_succ_iff_lt_or_eq.mp h with h' | h'
    · have := ih h'; omega
    · subst h'; omega

/-- Zwei Tage `jahresBasis j + a` mit `a < 365` stimmen nur bei gleichem Märzjahr überein. -/
theorem basis_eindeutig {y1 y2 a b : Nat} (ha : a < 365) (hb : b < 365)
    (h : jahresBasis y1 + a = jahresBasis y2 + b) : y1 = y2 ∧ a = b := by
  rcases Nat.lt_trichotomy y1 y2 with hl | he | hg
  · have := basis_mono hl; omega
  · subst he; omega
  · have := basis_mono hg; omega

theorem schaltjahr_iff (y : Nat) :
    schaltjahr y = true ↔ (y % 4 = 0 ∧ (y % 100 ≠ 0 ∨ y % 400 = 0)) := by
  unfold schaltjahr
  by_cases h4 : y % 4 = 0 <;> by_cases h100 : y % 100 = 0 <;> by_cases h400 : y % 400 = 0 <;>
    simp [h4, h100, h400] <;> omega

/-- Das Märzjahr `y` (1. März `y` bis 28./29. Februar `y + 1`) hat 366 Tage genau im Schaltfall. -/
theorem jahreslaenge (y : Nat) :
    jahresBasis (y + 1) = jahresBasis y + 365 + (if schaltjahr (y + 1) then 1 else 0) := by
  have h4 : (y + 1) / 4 = y / 4 + (if (y + 1) % 4 = 0 then 1 else 0) := by split <;> omega
  have h100 : (y + 1) / 100 = y / 100 + (if (y + 1) % 100 = 0 then 1 else 0) := by
    split <;> omega
  have h400 : (y + 1) / 400 = y / 400 + (if (y + 1) % 400 = 0 then 1 else 0) := by
    split <;> omega
  have hle : y / 100 ≤ y / 4 := by omega
  have i1 : (y + 1) % 400 = 0 → (y + 1) % 100 = 0 := by omega
  have i2 : (y + 1) % 100 = 0 → (y + 1) % 4 = 0 := by omega
  unfold jahresBasis schaltjahr
  rw [h4, h100, h400]
  by_cases a : (y + 1) % 4 = 0 <;> by_cases b : (y + 1) % 100 = 0 <;>
    by_cases c : (y + 1) % 400 = 0 <;> simp_all <;> omega

/-! ## Bijektion Datum ↔ Tageszahl (für alle Tage) -/

theorem schaetzung (z : Nat) : z < jahresBasis (400 * z / 146097 + 1 + 1) ∧
    (400 * z / 146097 = 0 ∨ jahresBasis (400 * z / 146097 - 1) ≤ z) := by
  unfold jahresBasis
  omega

theorem maerzjahr_spec (z : Nat) :
    jahresBasis (maerzjahr z) ≤ z ∧ z < jahresBasis (maerzjahr z + 1) := by
  have hs := schaetzung z
  unfold maerzjahr
  generalize 400 * z / 146097 = y0 at hs ⊢
  simp only []
  split
  · omega
  · split
    · omega
    · rename_i h1 h2
      rcases hs with ⟨_, h0 | h0⟩
      · subst h0; simp [jahresBasis] at h2
      · have : y0 - 1 + 1 = y0 := by
          rcases y0 with _ | y0
          · simp [jahresBasis] at h2
          · rfl
        rw [this]; omega

/-- `zuTagen ∘ vonTagen = id` für **jede** Tageszahl. -/
theorem zuTagen_vonTagen (z : Nat) : zuTagen (vonTagen z) = z := by
  have hs := maerzjahr_spec z
  have hl := basis_schritt (maerzjahr z)
  unfold vonTagen
  dsimp only
  generalize maerzjahr z = j at hs hl ⊢
  have hr : z - jahresBasis j ≤ 365 := by omega
  have hz : z = jahresBasis j + (z - jahresBasis j) := by omega
  generalize z - jahresBasis j = r at hr hz ⊢
  subst hz
  have hmp : (5 * r + 2) / 153 ≤ 11 := by omega
  have hlo : (153 * ((5 * r + 2) / 153) + 2) / 5 ≤ r := by omega
  generalize (5 * r + 2) / 153 = mp at hmp hlo ⊢
  split
  · have e1 : (mp + 3 + 9) % 12 = mp := by omega
    simp only [zuTagen, tagImMaerzjahr, e1, show ¬ (mp + 3 ≤ 2) from by omega, ite_false]
    omega
  · have e1 : (mp - 9 + 9) % 12 = mp := by omega
    simp only [zuTagen, tagImMaerzjahr, e1, show mp - 9 ≤ 2 from by omega, ite_true,
      Nat.add_sub_cancel]
    omega

theorem maerzjahr_von {j r : Nat} (hr : jahresBasis j + r < jahresBasis (j + 1)) :
    maerzjahr (jahresBasis j + r) = j := by
  have hs := maerzjahr_spec (jahresBasis j + r)
  generalize maerzjahr (jahresBasis j + r) = k at hs
  rcases Nat.lt_trichotomy k j with hlt | heq | hgt
  · have h3 : k + 1 ≤ j := hlt
    rcases Nat.eq_or_lt_of_le h3 with h3 | h3
    · subst h3; omega
    · have := basis_mono h3; omega
  · exact heq
  · have h3 : j + 1 ≤ k := hgt
    rcases Nat.eq_or_lt_of_le h3 with h3 | h3
    · subst h3; omega
    · have := basis_mono h3; omega

theorem vonTagen_basis {j r : Nat} (hr : jahresBasis j + r < jahresBasis (j + 1)) :
    vonTagen (jahresBasis j + r) =
      if (5 * r + 2) / 153 < 10 then
        ⟨j, (5 * r + 2) / 153 + 3, r - (153 * ((5 * r + 2) / 153) + 2) / 5 + 1⟩
      else ⟨j + 1, (5 * r + 2) / 153 - 9, r - (153 * ((5 * r + 2) / 153) + 2) / 5 + 1⟩ := by
  unfold vonTagen
  simp only [maerzjahr_von hr, Nat.add_sub_cancel_left]

/-- `vonTagen ∘ zuTagen = id` für **jedes** gültige Datum (inklusive 29. Februar). -/
theorem vonTagen_zuTagen (d : Datum) (h : d.gueltig = true) : vonTagen (zuTagen d) = d := by
  obtain ⟨y, m, t⟩ := d
  simp only [Datum.gueltig, Bool.and_eq_true, decide_eq_true_eq] at h
  obtain ⟨⟨⟨⟨hy, hm1⟩, hm2⟩, ht1⟩, ht2⟩ := h
  have hstep := basis_schritt y
  have hj := jahreslaenge (y - 1)
  have hy' : y - 1 + 1 = y := by omega
  rw [hy'] at hj
  have hm : m = 1 ∨ m = 2 ∨ m = 3 ∨ m = 4 ∨ m = 5 ∨ m = 6 ∨ m = 7 ∨ m = 8 ∨ m = 9 ∨
      m = 10 ∨ m = 11 ∨ m = 12 := by omega
  rcases hm with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · -- Januar: Märzjahr y - 1
    have hz : zuTagen ⟨y, 1, t⟩ = jahresBasis (y - 1) + (305 + t) := by
      simp only [zuTagen, tagImMaerzjahr, Nat.reduceAdd, Nat.reduceMod, Nat.reduceMul,
        Nat.reduceDiv, Nat.reduceLeDiff, ↓reduceIte]; omega
    simp only [tageImMonat] at ht2
    rw [hz, vonTagen_basis (by rw [hy']; split at hj <;> omega)]
    have e1 : (5 * (305 + t) + 2) / 153 = 10 := by omega
    simp only [e1, show ¬ (10 < 10) from by decide, ite_false, Datum.mk.injEq, true_and]
    omega
  · -- Februar: Märzjahr y - 1, der 29. nur im Schaltjahr
    have hz : zuTagen ⟨y, 2, t⟩ = jahresBasis (y - 1) + (336 + t) := by
      simp only [zuTagen, tagImMaerzjahr, Nat.reduceAdd, Nat.reduceMod, Nat.reduceMul,
        Nat.reduceDiv, Nat.reduceLeDiff, ↓reduceIte]; omega
    simp only [tageImMonat] at ht2
    have hb : jahresBasis (y - 1) + (336 + t) < jahresBasis (y - 1 + 1) := by
      rw [hy']; split at hj <;> split at ht2 <;> simp_all <;> omega
    rw [hz, vonTagen_basis hb]
    have e1 : (5 * (336 + t) + 2) / 153 = 11 := by split at ht2 <;> omega
    simp only [e1, show ¬ (11 < 10) from by decide, ite_false, Datum.mk.injEq, true_and]
    omega
  all_goals
    simp only [tageImMonat] at ht2
    unfold zuTagen tagImMaerzjahr
    simp only [Nat.reduceAdd, Nat.reduceMod, Nat.reduceMul, Nat.reduceDiv, Nat.reduceLeDiff,
      ite_false]
    rw [vonTagen_basis (by omega)]
    split
    · simp only [Datum.mk.injEq, true_and]; omega
    · omega

/-- Folgerung: verschiedene gültige Daten haben verschiedene Tageszahlen. -/
theorem zuTagen_injektiv {d e : Datum} (hd : d.gueltig = true) (he : e.gueltig = true)
    (h : zuTagen d = zuTagen e) : d = e := by
  rw [← vonTagen_zuTagen d hd, ← vonTagen_zuTagen e he, h]

/-! ## Ostersonntag: Sonntag zwischen 22. März und 25. April – für jedes Jahr -/

theorem osterH_lt (y : Nat) : osterH y < 30 := Nat.mod_lt _ (by decide)
theorem osterL_lt (y : Nat) : osterL y < 7 := Nat.mod_lt _ (by decide)

theorem osterM_fakt (y : Nat) : osterM y ≤ 1 ∧ (osterM y = 1 → osterH y + osterL y ≥ 34) := by
  have hH := osterH_lt y
  have hL := osterL_lt y
  have ha : y % 19 < 19 := Nat.mod_lt _ (by decide)
  unfold osterM
  omega

/-- Ostersonntag liegt höchstens 34 Tage nach dem 22. März, also spätestens am 25. April. -/
theorem osterVersatz_le (y : Nat) : osterVersatz y ≤ 34 := by
  have hH := osterH_lt y
  have hL := osterL_lt y
  have ha : y % 19 < 19 := Nat.mod_lt _ (by decide)
  unfold osterVersatz osterM
  omega

theorem osterTage_eq (y : Nat) : osterTage y = jahresBasis y + 21 + osterVersatz y := by
  simp [osterTage, zuTagen, tagImMaerzjahr]

theorem oster_kern (b c H : Nat) (hc : c < 100) (hH : H < 30) (M : Nat)
    (hM : 7 * M ≤ H + (32 + 2 * (b % 4) + 2 * (c / 4) - H - c % 4) % 7) :
    (365 * (100 * b + c) + (25 * b + c / 4) - b + b / 4 + 21 +
      (H + (32 + 2 * (b % 4) + 2 * (c / 4) - H - c % 4) % 7 - 7 * M) + 2) % 7 = 6 := by
  omega

/-- Wochentagsnummer des Ostersonntags ist in jedem Jahr 6 (Sonntag). -/
theorem osterTage_wochentagNr (y : Nat) : wochentagNr (osterTage y) = 6 := by
  have h1 : y / 4 = 25 * (y / 100) + y % 100 / 4 := by omega
  have h2 : y / 400 = y / 100 / 4 := by omega
  have h3 : y = 100 * (y / 100) + y % 100 := by omega
  have hm := osterM_fakt y
  have hH := osterH_lt y
  rw [wochentagNr, osterTage_eq]
  unfold jahresBasis osterVersatz
  rw [h1, h2]
  have hk := oster_kern (y / 100) (y % 100) (osterH y) (Nat.mod_lt _ (by decide)) hH (osterM y)
    (by simp only [osterL] at hm; omega)
  rw [← h3] at hk
  unfold osterL
  exact hk

/-- **Ostersonntag ist in jedem Jahr ein Sonntag.** -/
theorem ostersonntag_ist_sonntag (y : Nat) : wochentag (osterTage y) = .sonntag := by
  simp [wochentag, osterTage_wochentagNr, Wochentag.vonNr]

/-- Das Osterdatum der Formel ist ein gültiges Datum im März oder April. -/
theorem ostersonntag_gueltig (y : Nat) (hy : 1 ≤ y) : (ostersonntag y).gueltig = true := by
  have hv := osterVersatz_le y
  simp only [ostersonntag, Datum.gueltig, tageImMonat, Bool.and_eq_true]
  have hm : (osterVersatz y + 114) / 31 = 3 ∨ (osterVersatz y + 114) / 31 = 4 := by omega
  rcases hm with hm | hm <;> simp only [hm] <;> simp [hy] <;> omega

/-- Datum und Tageszahl des Ostersonntags stimmen für jedes Jahr überein. -/
theorem ostersonntag_zuTagen (y : Nat) : zuTagen (ostersonntag y) = osterTage y := by
  have hv := osterVersatz_le y
  rw [osterTage_eq]
  simp only [ostersonntag, zuTagen, tagImMaerzjahr]
  have hm : (osterVersatz y + 114) / 31 = 3 ∨ (osterVersatz y + 114) / 31 = 4 := by omega
  rcases hm with hm | hm <;> simp only [hm] <;> simp <;> omega

end LeanRecht.Fristen
