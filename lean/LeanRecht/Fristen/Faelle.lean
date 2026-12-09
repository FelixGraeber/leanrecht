import LeanRecht.Fristen.Bgb187

/-!
# LeanRecht.Fristen.Faelle

Automatisch erzeugt aus `crates/leanrecht-fristen/src/faelle.rs`
(`fristen-verify --emit-lean`). Nicht von Hand bearbeiten.

95 Grenzfälle mit von Hand hergeleiteten Sollwerten. Jeder Satz wird vom Lean-Kern per
`decide +kernel` bewiesen; der Rust-Spiegel prüft dieselben Sollwerte in
`tests/differential.rs`. Damit stimmen Lean, Rust und Normanwendung fallweise überein.
-/

namespace LeanRecht.Fristen.Faelle

open LeanRecht.Fristen

/-- Einspruchsfrist § 355 Abs. 1 AO: ein Monat ab Bekanntgabe (Ereignisfrist). -/
def einspruchAO (o : Ort) (bekanntgabe : Datum) : Anfrage :=
  ⟨.AO, .ereignisfrist, bekanntgabe, .monate 1, o, true, false, false⟩

/-- A01 · Monatsende (§ 188 Abs. 2, 3 BGB): 31.01.2026 + 1 Monat: Kappung auf 28.02. (Sonnabend), § 193 → Montag (§ 188 Abs. 3, § 193 BGB) -/
def fallA01 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2026, 1, 31⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_A01 :
    vonTagen fallA01.roh = ⟨2026, 2, 28⟩ ∧ fristendeDatum fallA01 = ⟨2026, 3, 2⟩ := by
  decide +kernel

/-- A02 · Monatsende (§ 188 Abs. 2, 3 BGB): 31.01.2024 + 1 Monat: Schaltjahr, Kappung auf 29.02. (Donnerstag) (§ 188 Abs. 3 BGB) -/
def fallA02 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2024, 1, 31⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_A02 :
    vonTagen fallA02.roh = ⟨2024, 2, 29⟩ ∧ fristendeDatum fallA02 = ⟨2024, 2, 29⟩ := by
  decide +kernel

/-- A03 · Monatsende (§ 188 Abs. 2, 3 BGB): 30.01.2026 + 1 Monat: auch der 30. wird auf den 28.02. gekappt (§ 188 Abs. 3, § 193 BGB) -/
def fallA03 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2026, 1, 30⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_A03 :
    vonTagen fallA03.roh = ⟨2026, 2, 28⟩ ∧ fristendeDatum fallA03 = ⟨2026, 3, 2⟩ := by
  decide +kernel

/-- A04 · Monatsende (§ 188 Abs. 2, 3 BGB): 31.05.2026 + 1 Monat: Kappung auf 30.06. (Dienstag) (§ 188 Abs. 3 BGB) -/
def fallA04 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2026, 5, 31⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_A04 :
    vonTagen fallA04.roh = ⟨2026, 6, 30⟩ ∧ fristendeDatum fallA04 = ⟨2026, 6, 30⟩ := by
  decide +kernel

/-- A05 · Monatsende (§ 188 Abs. 2, 3 BGB): 31.10.2026 + 4 Monate: 28.02.2027 ist Sonntag → 01.03.2027 (§ 188 Abs. 3 BGB, § 108 Abs. 3 AO) -/
def fallA05 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2026, 10, 31⟩, (.monate 4), .nurLand .BE, true, false, false⟩

theorem fall_A05 :
    vonTagen fallA05.roh = ⟨2027, 2, 28⟩ ∧ fristendeDatum fallA05 = ⟨2027, 3, 1⟩ := by
  decide +kernel

/-- A06 · Monatsende (§ 188 Abs. 2, 3 BGB): 31.08.2026 + Vierteljahr: Kappung auf 30.11.2026 (§ 189 Abs. 1, § 188 Abs. 3 BGB) -/
def fallA06 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2026, 8, 31⟩, (.monate 3), .nurLand .BE, true, false, false⟩

theorem fall_A06 :
    vonTagen fallA06.roh = ⟨2026, 11, 30⟩ ∧ fristendeDatum fallA06 = ⟨2026, 11, 30⟩ := by
  decide +kernel

/-- A07 · Monatsende (§ 188 Abs. 2, 3 BGB): 31.08.2026 + halbes Jahr: 28.02.2027 (Sonntag) → 01.03.2027 (§ 189 Abs. 1, § 188 Abs. 3, § 193 BGB) -/
def fallA07 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2026, 8, 31⟩, (.monate 6), .nurLand .BE, true, false, false⟩

theorem fall_A07 :
    vonTagen fallA07.roh = ⟨2027, 2, 28⟩ ∧ fristendeDatum fallA07 = ⟨2027, 3, 1⟩ := by
  decide +kernel

/-- A08 · Monatsende (§ 188 Abs. 2, 3 BGB): 29.02.2024 + 1 Jahr: kein 29.02.2025 → 28.02.2025 (§ 188 Abs. 2, 3 BGB) -/
def fallA08 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2024, 2, 29⟩, (.jahre 1), .nurLand .BE, true, false, false⟩

theorem fall_A08 :
    vonTagen fallA08.roh = ⟨2025, 2, 28⟩ ∧ fristendeDatum fallA08 = ⟨2025, 2, 28⟩ := by
  decide +kernel

/-- A09 · Monatsende (§ 188 Abs. 2, 3 BGB): 30.11.2027 + 3 Monate: Schaltjahr 2028 → 29.02.2028 (§ 188 Abs. 3 BGB) -/
def fallA09 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2027, 11, 30⟩, (.monate 3), .nurLand .BE, true, false, false⟩

theorem fall_A09 :
    vonTagen fallA09.roh = ⟨2028, 2, 29⟩ ∧ fristendeDatum fallA09 = ⟨2028, 2, 29⟩ := by
  decide +kernel

/-- A10 · Monatsende (§ 188 Abs. 2, 3 BGB): 31.12.2026 + 2 Monate: Jahreswechsel und Kappung, 28.02.2027 Sonntag (§ 188 Abs. 3, § 193 BGB) -/
def fallA10 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2026, 12, 31⟩, (.monate 2), .nurLand .BE, true, false, false⟩

theorem fall_A10 :
    vonTagen fallA10.roh = ⟨2027, 2, 28⟩ ∧ fristendeDatum fallA10 = ⟨2027, 3, 1⟩ := by
  decide +kernel

/-- A11 · Monatsende (§ 188 Abs. 2, 3 BGB): 31.03.2026 + 1 Monat (ZPO): Kappung auf 30.04. (Donnerstag) (§ 222 Abs. 1 ZPO, § 188 Abs. 3 BGB) -/
def fallA11 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2026, 3, 31⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_A11 :
    vonTagen fallA11.roh = ⟨2026, 4, 30⟩ ∧ fristendeDatum fallA11 = ⟨2026, 4, 30⟩ := by
  decide +kernel

/-- B01 · Ereignis- vs. Beginnfrist (§ 187 BGB): Beginnfrist ab 01.02.2026, 1 Monat: endet 28.02. (Sonnabend) → 02.03. (§ 187 Abs. 2, § 188 Abs. 2 Alt. 2, § 193 BGB) -/
def fallB01 : Anfrage :=
  ⟨.BGB, .beginnfrist, ⟨2026, 2, 1⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_B01 :
    vonTagen fallB01.roh = ⟨2026, 2, 28⟩ ∧ fristendeDatum fallB01 = ⟨2026, 3, 2⟩ := by
  decide +kernel

/-- B02 · Ereignis- vs. Beginnfrist (§ 187 BGB): Ereignis am 28.02.2026, 1 Monat: 28.03. (Sonnabend) → 30.03. (§ 187 Abs. 1, § 188 Abs. 2 Alt. 1, § 193 BGB) -/
def fallB02 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2026, 2, 28⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_B02 :
    vonTagen fallB02.roh = ⟨2026, 3, 28⟩ ∧ fristendeDatum fallB02 = ⟨2026, 3, 30⟩ := by
  decide +kernel

/-- B03 · Ereignis- vs. Beginnfrist (§ 187 BGB): Beginnfrist ab 01.03.2026, 1 Monat: 31.03. – drei Tage später als B02 (§ 187 Abs. 2, § 188 Abs. 2 Alt. 2 BGB) -/
def fallB03 : Anfrage :=
  ⟨.BGB, .beginnfrist, ⟨2026, 3, 1⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_B03 :
    vonTagen fallB03.roh = ⟨2026, 3, 31⟩ ∧ fristendeDatum fallB03 = ⟨2026, 3, 31⟩ := by
  decide +kernel

/-- B04 · Ereignis- vs. Beginnfrist (§ 187 BGB): Beginnfrist ab 31.01.2026, 1 Monat: kein 31.02. → 28.02., wie Beginn 01.02. (§ 187 Abs. 2, § 188 Abs. 2, 3, § 193 BGB) -/
def fallB04 : Anfrage :=
  ⟨.BGB, .beginnfrist, ⟨2026, 1, 31⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_B04 :
    vonTagen fallB04.roh = ⟨2026, 2, 28⟩ ∧ fristendeDatum fallB04 = ⟨2026, 3, 2⟩ := by
  decide +kernel

/-- B05 · Ereignis- vs. Beginnfrist (§ 187 BGB): Beginnfrist ab 29.02.2024, 1 Jahr: 28.02.2025 (§ 187 Abs. 2, § 188 Abs. 2, 3 BGB) -/
def fallB05 : Anfrage :=
  ⟨.BGB, .beginnfrist, ⟨2024, 2, 29⟩, (.jahre 1), .nurLand .BE, true, false, false⟩

theorem fall_B05 :
    vonTagen fallB05.roh = ⟨2025, 2, 28⟩ ∧ fristendeDatum fallB05 = ⟨2025, 2, 28⟩ := by
  decide +kernel

/-- B06 · Ereignis- vs. Beginnfrist (§ 187 BGB): Beginnfrist ab 01.01.2026, 1 Jahr: 31.12.2026 (Silvester ist Werktag) (§ 187 Abs. 2, § 188 Abs. 2 Alt. 2 BGB) -/
def fallB06 : Anfrage :=
  ⟨.BGB, .beginnfrist, ⟨2026, 1, 1⟩, (.jahre 1), .nurLand .BE, true, false, false⟩

theorem fall_B06 :
    vonTagen fallB06.roh = ⟨2026, 12, 31⟩ ∧ fristendeDatum fallB06 = ⟨2026, 12, 31⟩ := by
  decide +kernel

/-- B07 · Ereignis- vs. Beginnfrist (§ 187 BGB): Beginnfrist ab 01.01.2026, 10 Tage: Anfangstag zählt → 10.01. (Sonnabend) → 12.01. (§ 187 Abs. 2, § 188 Abs. 1, § 193 BGB) -/
def fallB07 : Anfrage :=
  ⟨.BGB, .beginnfrist, ⟨2026, 1, 1⟩, (.tage 10), .nurLand .BE, true, false, false⟩

theorem fall_B07 :
    vonTagen fallB07.roh = ⟨2026, 1, 10⟩ ∧ fristendeDatum fallB07 = ⟨2026, 1, 12⟩ := by
  decide +kernel

/-- B08 · Ereignis- vs. Beginnfrist (§ 187 BGB): Ereignis am 01.01.2026, 10 Tage: Ereignistag zählt nicht → 11.01. (Sonntag) → 12.01. (§ 187 Abs. 1, § 188 Abs. 1, § 193 BGB) -/
def fallB08 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2026, 1, 1⟩, (.tage 10), .nurLand .BE, true, false, false⟩

theorem fall_B08 :
    vonTagen fallB08.roh = ⟨2026, 1, 11⟩ ∧ fristendeDatum fallB08 = ⟨2026, 1, 12⟩ := by
  decide +kernel

/-- C01 · Tages- und Wochenfristen: Zustellung 20.03.2026, 2 Wochen: Karfreitag 03.04. bis Ostermontag 06.04. → 07.04. (§ 222 Abs. 1, 2 ZPO, § 188 Abs. 2 BGB) -/
def fallC01 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2026, 3, 20⟩, (.wochen 2), .nurLand .BE, true, false, false⟩

theorem fall_C01 :
    vonTagen fallC01.roh = ⟨2026, 4, 3⟩ ∧ fristendeDatum fallC01 = ⟨2026, 4, 7⟩ := by
  decide +kernel

/-- C02 · Tages- und Wochenfristen: Zustellung 12.03.2027, 2 Wochen: Karfreitag 26.03.2027 → Dienstag 30.03. (§ 222 Abs. 2 ZPO) -/
def fallC02 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2027, 3, 12⟩, (.wochen 2), .nurLand .BE, true, false, false⟩

theorem fall_C02 :
    vonTagen fallC02.roh = ⟨2027, 3, 26⟩ ∧ fristendeDatum fallC02 = ⟨2027, 3, 30⟩ := by
  decide +kernel

/-- C03 · Tages- und Wochenfristen: 04.04.2025 + 14 Tage: Karfreitag 18.04.2025 → 22.04. (§ 188 Abs. 1, § 193 BGB) -/
def fallC03 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2025, 4, 4⟩, (.tage 14), .nurLand .BE, true, false, false⟩

theorem fall_C03 :
    vonTagen fallC03.roh = ⟨2025, 4, 18⟩ ∧ fristendeDatum fallC03 = ⟨2025, 4, 22⟩ := by
  decide +kernel

/-- C04 · Tages- und Wochenfristen: 09.05.2026 + 2 Wochen: 23.05. Sonnabend, Pfingstsonntag, Pfingstmontag → 26.05. (§ 188 Abs. 2, § 193 BGB) -/
def fallC04 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2026, 5, 9⟩, (.wochen 2), .nurLand .BE, true, false, false⟩

theorem fall_C04 :
    vonTagen fallC04.roh = ⟨2026, 5, 23⟩ ∧ fristendeDatum fallC04 = ⟨2026, 5, 26⟩ := by
  decide +kernel

/-- C05 · Tages- und Wochenfristen: 07.05.2026 + 7 Tage: Christi Himmelfahrt 14.05. → 15.05. (§ 188 Abs. 1, § 193 BGB) -/
def fallC05 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2026, 5, 7⟩, (.tage 7), .nurLand .BE, true, false, false⟩

theorem fall_C05 :
    vonTagen fallC05.roh = ⟨2026, 5, 14⟩ ∧ fristendeDatum fallC05 = ⟨2026, 5, 15⟩ := by
  decide +kernel

/-- C06 · Tages- und Wochenfristen: 23.04.2026 + 8 Tage: Tag der Arbeit (Freitag) und Wochenende → 04.05. (§ 108 Abs. 3 AO) -/
def fallC06 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2026, 4, 23⟩, (.tage 8), .nurLand .BE, true, false, false⟩

theorem fall_C06 :
    vonTagen fallC06.roh = ⟨2026, 5, 1⟩ ∧ fristendeDatum fallC06 = ⟨2026, 5, 4⟩ := by
  decide +kernel

/-- C07 · Tages- und Wochenfristen: 19.09.2026 + 2 Wochen: Tag der Deutschen Einheit fällt auf Sonnabend → 05.10. (§ 222 Abs. 2 ZPO) -/
def fallC07 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2026, 9, 19⟩, (.wochen 2), .nurLand .BE, true, false, false⟩

theorem fall_C07 :
    vonTagen fallC07.roh = ⟨2026, 10, 3⟩ ∧ fristendeDatum fallC07 = ⟨2026, 10, 5⟩ := by
  decide +kernel

/-- C08 · Tages- und Wochenfristen: 19.09.2028 + 2 Wochen: Tag der Deutschen Einheit (Dienstag) → 04.10.2028 (§ 222 Abs. 2 ZPO) -/
def fallC08 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2028, 9, 19⟩, (.wochen 2), .nurLand .BE, true, false, false⟩

theorem fall_C08 :
    vonTagen fallC08.roh = ⟨2028, 10, 3⟩ ∧ fristendeDatum fallC08 = ⟨2028, 10, 4⟩ := by
  decide +kernel

/-- C09 · Tages- und Wochenfristen: 10.12.2026 + halber Monat (15 Tage): beide Weihnachtstage und Sonntag → 28.12. (§ 189 Abs. 1, § 188 Abs. 1, § 193 BGB) -/
def fallC09 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2026, 12, 10⟩, (.tage 15), .nurLand .BE, true, false, false⟩

theorem fall_C09 :
    vonTagen fallC09.roh = ⟨2026, 12, 25⟩ ∧ fristendeDatum fallC09 = ⟨2026, 12, 28⟩ := by
  decide +kernel

/-- C10 · Tages- und Wochenfristen: 17.12.2026 + 2 Wochen: Silvester 31.12. ist Werktag (§ 222 Abs. 2 ZPO) -/
def fallC10 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2026, 12, 17⟩, (.wochen 2), .nurLand .BE, true, false, false⟩

theorem fall_C10 :
    vonTagen fallC10.roh = ⟨2026, 12, 31⟩ ∧ fristendeDatum fallC10 = ⟨2026, 12, 31⟩ := by
  decide +kernel

/-- C11 · Tages- und Wochenfristen: 18.12.2026 + 2 Wochen: Neujahr 2027 (Freitag) und Wochenende → 04.01.2027 (§ 222 Abs. 2 ZPO) -/
def fallC11 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2026, 12, 18⟩, (.wochen 2), .nurLand .BE, true, false, false⟩

theorem fall_C11 :
    vonTagen fallC11.roh = ⟨2027, 1, 1⟩ ∧ fristendeDatum fallC11 = ⟨2027, 1, 4⟩ := by
  decide +kernel

/-- C12 · Tages- und Wochenfristen: 25.11.2026 + 1 Monat: 1. und 2. Weihnachtstag, Sonntag → 28.12.2026 (§ 108 Abs. 3 AO) -/
def fallC12 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2026, 11, 25⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_C12 :
    vonTagen fallC12.roh = ⟨2026, 12, 25⟩ ∧ fristendeDatum fallC12 = ⟨2026, 12, 28⟩ := by
  decide +kernel

/-- C13 · Tages- und Wochenfristen: 01.12.2027 + 1 Monat: Neujahr 2028 fällt auf Sonnabend → 03.01.2028 (§ 108 Abs. 3 AO) -/
def fallC13 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2027, 12, 1⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_C13 :
    vonTagen fallC13.roh = ⟨2028, 1, 1⟩ ∧ fristendeDatum fallC13 = ⟨2028, 1, 3⟩ := by
  decide +kernel

/-- C14 · Tages- und Wochenfristen: 26.02.2027 + 1 Monat: Karfreitag 26.03.2027 → 30.03.2027 (§ 108 Abs. 3 AO) -/
def fallC14 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2027, 2, 26⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_C14 :
    vonTagen fallC14.roh = ⟨2027, 3, 26⟩ ∧ fristendeDatum fallC14 = ⟨2027, 3, 30⟩ := by
  decide +kernel

/-- D01 · Landesfeiertage: Heilige Drei Könige 06.01.2026 in Bayern → 07.01. (§ 108 Abs. 3 AO, BayFTG) -/
def fallD01 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2025, 12, 6⟩, (.monate 1), .nurLand .BY, true, false, false⟩

theorem fall_D01 :
    vonTagen fallD01.roh = ⟨2026, 1, 6⟩ ∧ fristendeDatum fallD01 = ⟨2026, 1, 7⟩ := by
  decide +kernel

/-- D02 · Landesfeiertage: Heilige Drei Könige 06.01.2026 in Berlin: kein Feiertag (§ 108 Abs. 3 AO) -/
def fallD02 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2025, 12, 6⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_D02 :
    vonTagen fallD02.roh = ⟨2026, 1, 6⟩ ∧ fristendeDatum fallD02 = ⟨2026, 1, 6⟩ := by
  decide +kernel

/-- D03 · Landesfeiertage: Heilige Drei Könige 06.01.2026 in Sachsen-Anhalt → 07.01. (§ 108 Abs. 3 AO, FeiertG LSA) -/
def fallD03 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2025, 12, 6⟩, (.monate 1), .nurLand .ST, true, false, false⟩

theorem fall_D03 :
    vonTagen fallD03.roh = ⟨2026, 1, 6⟩ ∧ fristendeDatum fallD03 = ⟨2026, 1, 7⟩ := by
  decide +kernel

/-- D04 · Landesfeiertage: Heilige Drei Könige 06.01.2027 (Mittwoch) in Baden-Württemberg → 07.01.2027 (§ 193 BGB, FTG BW) -/
def fallD04 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2026, 12, 6⟩, (.monate 1), .nurLand .BW, true, false, false⟩

theorem fall_D04 :
    vonTagen fallD04.roh = ⟨2027, 1, 6⟩ ∧ fristendeDatum fallD04 = ⟨2027, 1, 7⟩ := by
  decide +kernel

/-- D05 · Landesfeiertage: Frauentag 08.03.2027 in Berlin → 09.03. (§ 108 Abs. 3 AO, FeiertG BE) -/
def fallD05 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2027, 2, 8⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_D05 :
    vonTagen fallD05.roh = ⟨2027, 3, 8⟩ ∧ fristendeDatum fallD05 = ⟨2027, 3, 9⟩ := by
  decide +kernel

/-- D06 · Landesfeiertage: Frauentag 08.03.2027 in Mecklenburg-Vorpommern (seit 2023) → 09.03. (§ 108 Abs. 3 AO, FTG M-V) -/
def fallD06 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2027, 2, 8⟩, (.monate 1), .nurLand .MV, true, false, false⟩

theorem fall_D06 :
    vonTagen fallD06.roh = ⟨2027, 3, 8⟩ ∧ fristendeDatum fallD06 = ⟨2027, 3, 9⟩ := by
  decide +kernel

/-- D07 · Landesfeiertage: Frauentag 08.03.2027 in Brandenburg: kein Feiertag (§ 108 Abs. 3 AO) -/
def fallD07 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2027, 2, 8⟩, (.monate 1), .nurLand .BB, true, false, false⟩

theorem fall_D07 :
    vonTagen fallD07.roh = ⟨2027, 3, 8⟩ ∧ fristendeDatum fallD07 = ⟨2027, 3, 8⟩ := by
  decide +kernel

/-- D08 · Landesfeiertage: Fronleichnam 04.06.2026 in Nordrhein-Westfalen → 05.06. (§ 108 Abs. 3 AO, FTG NW) -/
def fallD08 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2026, 5, 4⟩, (.monate 1), .nurLand .NW, true, false, false⟩

theorem fall_D08 :
    vonTagen fallD08.roh = ⟨2026, 6, 4⟩ ∧ fristendeDatum fallD08 = ⟨2026, 6, 5⟩ := by
  decide +kernel

/-- D09 · Landesfeiertage: Fronleichnam 04.06.2026 in Hessen → 05.06. (§ 108 Abs. 3 AO, HFeiertagsG) -/
def fallD09 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2026, 5, 4⟩, (.monate 1), .nurLand .HE, true, false, false⟩

theorem fall_D09 :
    vonTagen fallD09.roh = ⟨2026, 6, 4⟩ ∧ fristendeDatum fallD09 = ⟨2026, 6, 5⟩ := by
  decide +kernel

/-- D10 · Landesfeiertage: Fronleichnam 04.06.2026 in Bayern → 05.06. (§ 108 Abs. 3 AO, BayFTG) -/
def fallD10 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2026, 5, 4⟩, (.monate 1), .nurLand .BY, true, false, false⟩

theorem fall_D10 :
    vonTagen fallD10.roh = ⟨2026, 6, 4⟩ ∧ fristendeDatum fallD10 = ⟨2026, 6, 5⟩ := by
  decide +kernel

/-- D11 · Landesfeiertage: Fronleichnam 04.06.2026 in Sachsen ohne Gemeindebezug: kein Feiertag (§ 108 Abs. 3 AO, SächsSFG) -/
def fallD11 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2026, 5, 4⟩, (.monate 1), .nurLand .SN, true, false, false⟩

theorem fall_D11 :
    vonTagen fallD11.roh = ⟨2026, 6, 4⟩ ∧ fristendeDatum fallD11 = ⟨2026, 6, 4⟩ := by
  decide +kernel

/-- D12 · Landesfeiertage: Reformationstag 31.10.2028 in Sachsen → 01.11. (§ 222 Abs. 2 ZPO, SächsSFG) -/
def fallD12 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2028, 10, 17⟩, (.wochen 2), .nurLand .SN, true, false, false⟩

theorem fall_D12 :
    vonTagen fallD12.roh = ⟨2028, 10, 31⟩ ∧ fristendeDatum fallD12 = ⟨2028, 11, 1⟩ := by
  decide +kernel

/-- D13 · Landesfeiertage: Reformationstag 31.10.2028 in Niedersachsen (seit 2018) → 01.11. (§ 222 Abs. 2 ZPO, NFeiertagsG) -/
def fallD13 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2028, 10, 17⟩, (.wochen 2), .nurLand .NI, true, false, false⟩

theorem fall_D13 :
    vonTagen fallD13.roh = ⟨2028, 10, 31⟩ ∧ fristendeDatum fallD13 = ⟨2028, 11, 1⟩ := by
  decide +kernel

/-- D14 · Landesfeiertage: Reformationstag 31.10.2028 in Hamburg (seit 2018) → 01.11. (§ 222 Abs. 2 ZPO, FeiertagsG HH) -/
def fallD14 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2028, 10, 17⟩, (.wochen 2), .nurLand .HH, true, false, false⟩

theorem fall_D14 :
    vonTagen fallD14.roh = ⟨2028, 10, 31⟩ ∧ fristendeDatum fallD14 = ⟨2028, 11, 1⟩ := by
  decide +kernel

/-- D15 · Landesfeiertage: Reformationstag 31.10.2028 in Bayern: kein Feiertag (Allerheiligen erst am 01.11.) (§ 222 Abs. 2 ZPO) -/
def fallD15 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2028, 10, 17⟩, (.wochen 2), .nurLand .BY, true, false, false⟩

theorem fall_D15 :
    vonTagen fallD15.roh = ⟨2028, 10, 31⟩ ∧ fristendeDatum fallD15 = ⟨2028, 10, 31⟩ := by
  decide +kernel

/-- D16 · Landesfeiertage: Allerheiligen 01.11.2027 (Montag) in Bayern → 02.11. (§ 108 Abs. 3 AO, BayFTG) -/
def fallD16 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2027, 10, 1⟩, (.monate 1), .nurLand .BY, true, false, false⟩

theorem fall_D16 :
    vonTagen fallD16.roh = ⟨2027, 11, 1⟩ ∧ fristendeDatum fallD16 = ⟨2027, 11, 2⟩ := by
  decide +kernel

/-- D17 · Landesfeiertage: Allerheiligen 01.11.2027 in Rheinland-Pfalz → 02.11. (§ 108 Abs. 3 AO, LFtG RP) -/
def fallD17 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2027, 10, 1⟩, (.monate 1), .nurLand .RP, true, false, false⟩

theorem fall_D17 :
    vonTagen fallD17.roh = ⟨2027, 11, 1⟩ ∧ fristendeDatum fallD17 = ⟨2027, 11, 2⟩ := by
  decide +kernel

/-- D18 · Landesfeiertage: Allerheiligen 01.11.2027 in Berlin: kein Feiertag (§ 108 Abs. 3 AO) -/
def fallD18 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2027, 10, 1⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_D18 :
    vonTagen fallD18.roh = ⟨2027, 11, 1⟩ ∧ fristendeDatum fallD18 = ⟨2027, 11, 1⟩ := by
  decide +kernel

/-- D19 · Landesfeiertage: Buß- und Bettag 18.11.2026 in Sachsen → 19.11. (§ 108 Abs. 3 AO, SächsSFG) -/
def fallD19 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2026, 10, 18⟩, (.monate 1), .nurLand .SN, true, false, false⟩

theorem fall_D19 :
    vonTagen fallD19.roh = ⟨2026, 11, 18⟩ ∧ fristendeDatum fallD19 = ⟨2026, 11, 19⟩ := by
  decide +kernel

/-- D20 · Landesfeiertage: Buß- und Bettag 18.11.2026 in Bayern: kein gesetzlicher Feiertag (§ 108 Abs. 3 AO) -/
def fallD20 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2026, 10, 18⟩, (.monate 1), .nurLand .BY, true, false, false⟩

theorem fall_D20 :
    vonTagen fallD20.roh = ⟨2026, 11, 18⟩ ∧ fristendeDatum fallD20 = ⟨2026, 11, 18⟩ := by
  decide +kernel

/-- D21 · Landesfeiertage: Weltkindertag 20.09.2027 (Montag) in Thüringen → 21.09. (§ 108 Abs. 3 AO, ThürFtG) -/
def fallD21 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2027, 8, 20⟩, (.monate 1), .nurLand .TH, true, false, false⟩

theorem fall_D21 :
    vonTagen fallD21.roh = ⟨2027, 9, 20⟩ ∧ fristendeDatum fallD21 = ⟨2027, 9, 21⟩ := by
  decide +kernel

/-- D22 · Landesfeiertage: Weltkindertag 20.09.2027 in Sachsen: kein Feiertag (§ 108 Abs. 3 AO) -/
def fallD22 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2027, 8, 20⟩, (.monate 1), .nurLand .SN, true, false, false⟩

theorem fall_D22 :
    vonTagen fallD22.roh = ⟨2027, 9, 20⟩ ∧ fristendeDatum fallD22 = ⟨2027, 9, 20⟩ := by
  decide +kernel

/-- D23 · Landesfeiertage: Mariä Himmelfahrt 15.08.2028 (Dienstag) im Saarland → 16.08. (§ 222 Abs. 2 ZPO, FTG SL) -/
def fallD23 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2028, 8, 1⟩, (.wochen 2), .nurLand .SL, true, false, false⟩

theorem fall_D23 :
    vonTagen fallD23.roh = ⟨2028, 8, 15⟩ ∧ fristendeDatum fallD23 = ⟨2028, 8, 16⟩ := by
  decide +kernel

/-- E01 · Kommunale Feiertage: Mariä Himmelfahrt 15.08.2028 in Bayern ohne Gemeindebezug: kein Feiertag (§ 222 Abs. 2 ZPO, Art. 1 Abs. 1 Nr. 2 BayFTG) -/
def fallE01 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2028, 8, 1⟩, (.wochen 2), .nurLand .BY, true, false, false⟩

theorem fall_E01 :
    vonTagen fallE01.roh = ⟨2028, 8, 15⟩ ∧ fristendeDatum fallE01 = ⟨2028, 8, 15⟩ := by
  decide +kernel

/-- E02 · Kommunale Feiertage: Mariä Himmelfahrt 15.08.2028 in bayerischer Gemeinde mit überwiegend katholischer Bevölkerung → 16.08. (§ 222 Abs. 2 ZPO, Art. 1 Abs. 1 Nr. 2 BayFTG) -/
def fallE02 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2028, 8, 1⟩, (.wochen 2), { land := .BY, mariaeHimmelfahrt := true }, true, false, false⟩

theorem fall_E02 :
    vonTagen fallE02.roh = ⟨2028, 8, 15⟩ ∧ fristendeDatum fallE02 = ⟨2028, 8, 16⟩ := by
  decide +kernel

/-- E03 · Kommunale Feiertage: Augsburger Hohes Friedensfest 08.08.2028 (Dienstag) in Augsburg → 09.08. (§ 222 Abs. 2 ZPO, Art. 1 Abs. 2 BayFTG) -/
def fallE03 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2028, 7, 25⟩, (.wochen 2), { land := .BY, mariaeHimmelfahrt := true, friedensfest := true }, true, false, false⟩

theorem fall_E03 :
    vonTagen fallE03.roh = ⟨2028, 8, 8⟩ ∧ fristendeDatum fallE03 = ⟨2028, 8, 9⟩ := by
  decide +kernel

/-- E04 · Kommunale Feiertage: 08.08.2028 im übrigen Bayern: kein Feiertag (§ 222 Abs. 2 ZPO) -/
def fallE04 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2028, 7, 25⟩, (.wochen 2), { land := .BY, mariaeHimmelfahrt := true }, true, false, false⟩

theorem fall_E04 :
    vonTagen fallE04.roh = ⟨2028, 8, 8⟩ ∧ fristendeDatum fallE04 = ⟨2028, 8, 8⟩ := by
  decide +kernel

/-- E05 · Kommunale Feiertage: Fronleichnam 04.06.2026 in sächsischer Gemeinde nach § 1 Abs. 2 SächsSFG → 05.06. (§ 108 Abs. 3 AO, SächsSFG) -/
def fallE05 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2026, 5, 4⟩, (.monate 1), { land := .SN, fronleichnam := true }, true, false, false⟩

theorem fall_E05 :
    vonTagen fallE05.roh = ⟨2026, 6, 4⟩ ∧ fristendeDatum fallE05 = ⟨2026, 6, 5⟩ := by
  decide +kernel

/-- E06 · Kommunale Feiertage: Fronleichnam 04.06.2026 in thüringischer Gemeinde nach § 2 Abs. 2 ThürFtG → 05.06. (§ 108 Abs. 3 AO, ThürFtG) -/
def fallE06 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2026, 5, 4⟩, (.monate 1), { land := .TH, fronleichnam := true }, true, false, false⟩

theorem fall_E06 :
    vonTagen fallE06.roh = ⟨2026, 6, 4⟩ ∧ fristendeDatum fallE06 = ⟨2026, 6, 5⟩ := by
  decide +kernel

/-- H01 · Historische Feiertagsstände: Reformationstag 31.10.2017 (500 Jahre) bundesweit, in Bayern zusätzlich Allerheiligen → 02.11. (§ 222 Abs. 2 ZPO) -/
def fallH01 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2017, 10, 17⟩, (.wochen 2), .nurLand .BY, true, false, false⟩

theorem fall_H01 :
    vonTagen fallH01.roh = ⟨2017, 10, 31⟩ ∧ fristendeDatum fallH01 = ⟨2017, 11, 2⟩ := by
  decide +kernel

/-- H02 · Historische Feiertagsstände: Reformationstag 31.10.2017 in Berlin (einmalig) → 01.11. (§ 222 Abs. 2 ZPO) -/
def fallH02 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2017, 10, 17⟩, (.wochen 2), .nurLand .BE, true, false, false⟩

theorem fall_H02 :
    vonTagen fallH02.roh = ⟨2017, 10, 31⟩ ∧ fristendeDatum fallH02 = ⟨2017, 11, 1⟩ := by
  decide +kernel

/-- H03 · Historische Feiertagsstände: Reformationstag 31.10.2016 in Berlin: kein Feiertag (§ 222 Abs. 2 ZPO) -/
def fallH03 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2016, 10, 17⟩, (.wochen 2), .nurLand .BE, true, false, false⟩

theorem fall_H03 :
    vonTagen fallH03.roh = ⟨2016, 10, 31⟩ ∧ fristendeDatum fallH03 = ⟨2016, 10, 31⟩ := by
  decide +kernel

/-- H04 · Historische Feiertagsstände: Frauentag 08.03.2018 in Berlin: erst ab 2019 Feiertag (§ 108 Abs. 3 AO) -/
def fallH04 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2018, 2, 8⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_H04 :
    vonTagen fallH04.roh = ⟨2018, 3, 8⟩ ∧ fristendeDatum fallH04 = ⟨2018, 3, 8⟩ := by
  decide +kernel

/-- H05 · Historische Feiertagsstände: Frauentag 08.03.2022 in Mecklenburg-Vorpommern: erst ab 2023 Feiertag (§ 108 Abs. 3 AO) -/
def fallH05 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2022, 2, 8⟩, (.monate 1), .nurLand .MV, true, false, false⟩

theorem fall_H05 :
    vonTagen fallH05.roh = ⟨2022, 3, 8⟩ ∧ fristendeDatum fallH05 = ⟨2022, 3, 8⟩ := by
  decide +kernel

/-- H06 · Historische Feiertagsstände: Buß- und Bettag 16.11.1994 in Bayern: bis 1994 bundesweit → 17.11. (§ 193 BGB) -/
def fallH06 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨1994, 10, 16⟩, (.monate 1), .nurLand .BY, true, false, false⟩

theorem fall_H06 :
    vonTagen fallH06.roh = ⟨1994, 11, 16⟩ ∧ fristendeDatum fallH06 = ⟨1994, 11, 17⟩ := by
  decide +kernel

/-- H07 · Historische Feiertagsstände: Buß- und Bettag 22.11.1995 in Bayern: seit 1995 nur Sachsen (§ 193 BGB) -/
def fallH07 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨1995, 10, 22⟩, (.monate 1), .nurLand .BY, true, false, false⟩

theorem fall_H07 :
    vonTagen fallH07.roh = ⟨1995, 11, 22⟩ ∧ fristendeDatum fallH07 = ⟨1995, 11, 22⟩ := by
  decide +kernel

/-- H08 · Historische Feiertagsstände: Tag der Befreiung 08.05.2025 in Berlin (einmalig) → 09.05. (§ 108 Abs. 3 AO, FeiertG BE) -/
def fallH08 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2025, 4, 8⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_H08 :
    vonTagen fallH08.roh = ⟨2025, 5, 8⟩ ∧ fristendeDatum fallH08 = ⟨2025, 5, 9⟩ := by
  decide +kernel

/-- H09 · Historische Feiertagsstände: 08.05.2026 in Berlin: kein Feiertag (§ 108 Abs. 3 AO) -/
def fallH09 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2026, 4, 8⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_H09 :
    vonTagen fallH09.roh = ⟨2026, 5, 8⟩ ∧ fristendeDatum fallH09 = ⟨2026, 5, 8⟩ := by
  decide +kernel

/-- H10 · Historische Feiertagsstände: Tag der Befreiung 08.05.2025 in Brandenburg: kein Feiertag (§ 108 Abs. 3 AO) -/
def fallH10 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2025, 4, 8⟩, (.monate 1), .nurLand .BB, true, false, false⟩

theorem fall_H10 :
    vonTagen fallH10.roh = ⟨2025, 5, 8⟩ ∧ fristendeDatum fallH10 = ⟨2025, 5, 8⟩ := by
  decide +kernel

/-- H11 · Historische Feiertagsstände: Reformationstag 31.10.2018 in Niedersachsen (erstmals) → 01.11. (§ 222 Abs. 2 ZPO, NFeiertagsG) -/
def fallH11 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2018, 10, 17⟩, (.wochen 2), .nurLand .NI, true, false, false⟩

theorem fall_H11 :
    vonTagen fallH11.roh = ⟨2018, 10, 31⟩ ∧ fristendeDatum fallH11 = ⟨2018, 11, 1⟩ := by
  decide +kernel

/-- H12 · Historische Feiertagsstände: Weltkindertag 20.09.2018 in Thüringen: erst ab 2019 Feiertag (§ 108 Abs. 3 AO) -/
def fallH12 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2018, 8, 20⟩, (.monate 1), .nurLand .TH, true, false, false⟩

theorem fall_H12 :
    vonTagen fallH12.roh = ⟨2018, 9, 20⟩ ∧ fristendeDatum fallH12 = ⟨2018, 9, 20⟩ := by
  decide +kernel

/-- H13 · Historische Feiertagsstände: Frauentag 08.03.2019 (Freitag) in Berlin (erstmals) → 11.03. (§ 108 Abs. 3 AO, FeiertG BE) -/
def fallH13 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2019, 2, 8⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_H13 :
    vonTagen fallH13.roh = ⟨2019, 3, 8⟩ ∧ fristendeDatum fallH13 = ⟨2019, 3, 11⟩ := by
  decide +kernel

/-- H14 · Historische Feiertagsstände: Frauentag 08.03.2023 in Mecklenburg-Vorpommern (erstmals) → 09.03. (§ 108 Abs. 3 AO, FTG M-V) -/
def fallH14 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2023, 2, 8⟩, (.monate 1), .nurLand .MV, true, false, false⟩

theorem fall_H14 :
    vonTagen fallH14.roh = ⟨2023, 3, 8⟩ ∧ fristendeDatum fallH14 = ⟨2023, 3, 9⟩ := by
  decide +kernel

/-- H15 · Historische Feiertagsstände: Tag der Befreiung 08.05.2020 (Freitag) in Berlin (einmalig) → 11.05. (§ 108 Abs. 3 AO, FeiertG BE) -/
def fallH15 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2020, 4, 8⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_H15 :
    vonTagen fallH15.roh = ⟨2020, 5, 8⟩ ∧ fristendeDatum fallH15 = ⟨2020, 5, 11⟩ := by
  decide +kernel

/-- R01 · Reichweite der Werktagsregel: BGB ohne Willenserklärung/Leistung (z. B. Kündigungsfrist): keine Verschiebung (§ 193 BGB (Tatbestand)) -/
def fallR01 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2026, 1, 31⟩, (.monate 1), .nurLand .BE, false, false, false⟩

theorem fall_R01 :
    vonTagen fallR01.roh = ⟨2026, 2, 28⟩ ∧ fristendeDatum fallR01 = ⟨2026, 2, 28⟩ := by
  decide +kernel

/-- R02 · Reichweite der Werktagsregel: VwVfG mit Hinweis auf bestimmten Tag: keine Verschiebung (§ 31 Abs. 3 Satz 2 VwVfG) -/
def fallR02 : Anfrage :=
  ⟨.VwVfG, .ereignisfrist, ⟨2026, 1, 31⟩, (.monate 1), .nurLand .BE, true, true, false⟩

theorem fall_R02 :
    vonTagen fallR02.roh = ⟨2026, 2, 28⟩ ∧ fristendeDatum fallR02 = ⟨2026, 2, 28⟩ := by
  decide +kernel

/-- R03 · Reichweite der Werktagsregel: VwVfG ohne Hinweis: Verschiebung auf Montag (§ 31 Abs. 3 Satz 1 VwVfG) -/
def fallR03 : Anfrage :=
  ⟨.VwVfG, .ereignisfrist, ⟨2026, 1, 31⟩, (.monate 1), .nurLand .BE, true, false, false⟩

theorem fall_R03 :
    vonTagen fallR03.roh = ⟨2026, 2, 28⟩ ∧ fristendeDatum fallR03 = ⟨2026, 3, 2⟩ := by
  decide +kernel

/-- R04 · Reichweite der Werktagsregel: AO mit Hinweis auf bestimmten Tag: § 108 Abs. 3 AO kennt keinen Satz 2 → Verschiebung (§ 108 Abs. 3 AO) -/
def fallR04 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2026, 1, 31⟩, (.monate 1), .nurLand .BE, true, true, false⟩

theorem fall_R04 :
    vonTagen fallR04.roh = ⟨2026, 2, 28⟩ ∧ fristendeDatum fallR04 = ⟨2026, 3, 2⟩ := by
  decide +kernel

/-- R05 · Reichweite der Werktagsregel: AO, behördlicher Leistungszeitraum: endet auch am Sonnabend (§ 108 Abs. 4 AO) -/
def fallR05 : Anfrage :=
  ⟨.AO, .ereignisfrist, ⟨2026, 1, 31⟩, (.monate 1), .nurLand .BE, true, false, true⟩

theorem fall_R05 :
    vonTagen fallR05.roh = ⟨2026, 2, 28⟩ ∧ fristendeDatum fallR05 = ⟨2026, 2, 28⟩ := by
  decide +kernel

/-- R06 · Reichweite der Werktagsregel: VwVfG, behördlicher Leistungszeitraum: endet auch am Sonnabend (§ 31 Abs. 4 VwVfG) -/
def fallR06 : Anfrage :=
  ⟨.VwVfG, .ereignisfrist, ⟨2026, 1, 31⟩, (.monate 1), .nurLand .BE, true, false, true⟩

theorem fall_R06 :
    vonTagen fallR06.roh = ⟨2026, 2, 28⟩ ∧ fristendeDatum fallR06 = ⟨2026, 2, 28⟩ := by
  decide +kernel

/-- R07 · Reichweite der Werktagsregel: ZPO: Werktagsregel unbedingt, auch ohne Willenserklärung/Leistung (§ 222 Abs. 2 ZPO) -/
def fallR07 : Anfrage :=
  ⟨.ZPO, .ereignisfrist, ⟨2026, 1, 31⟩, (.monate 1), .nurLand .BE, false, false, false⟩

theorem fall_R07 :
    vonTagen fallR07.roh = ⟨2026, 2, 28⟩ ∧ fristendeDatum fallR07 = ⟨2026, 3, 2⟩ := by
  decide +kernel

/-- R08 · Reichweite der Werktagsregel: BGB-Kündigung an Weihnachten: auch Feiertage verschieben nicht (§ 193 BGB (Tatbestand)) -/
def fallR08 : Anfrage :=
  ⟨.BGB, .ereignisfrist, ⟨2026, 11, 25⟩, (.monate 1), .nurLand .BE, false, false, false⟩

theorem fall_R08 :
    vonTagen fallR08.roh = ⟨2026, 12, 25⟩ ∧ fristendeDatum fallR08 = ⟨2026, 12, 25⟩ := by
  decide +kernel

/-- F01 · Bekanntgabefiktion: Aufgabe 02.12.2026: vierter Tag Sonntag → Bekanntgabe 07.12., Einspruchsende 07.01.2027 (§ 122 Abs. 2 Nr. 1 AO, § 108 Abs. 3 AO, § 355 Abs. 1 AO) -/
theorem fall_F01 :
    bekanntgabeAO (.nurLand .BE) ⟨2026, 12, 2⟩ = ⟨2026, 12, 7⟩ ∧
      fristendeDatum (einspruchAO (.nurLand .BE) (bekanntgabeAO (.nurLand .BE) ⟨2026, 12, 2⟩)) = ⟨2027, 1, 7⟩ := by
  decide +kernel

/-- F02 · Bekanntgabefiktion: Aufgabe 27.10.2025 in Sachsen: vierter Tag Reformationstag → 03.11., Einspruchsende 03.12. (§ 122 Abs. 2 Nr. 1 AO, § 108 Abs. 3 AO, § 355 Abs. 1 AO) -/
theorem fall_F02 :
    bekanntgabeAO (.nurLand .SN) ⟨2025, 10, 27⟩ = ⟨2025, 11, 3⟩ ∧
      fristendeDatum (einspruchAO (.nurLand .SN) (bekanntgabeAO (.nurLand .SN) ⟨2025, 10, 27⟩)) = ⟨2025, 12, 3⟩ := by
  decide +kernel

/-- F03 · Bekanntgabefiktion: Aufgabe 27.10.2025 in Berlin: Bekanntgabe 31.10., Einspruchsende 30.11. (Sonntag) → 01.12. (§ 122 Abs. 2 Nr. 1 AO, § 108 Abs. 3 AO, § 355 Abs. 1 AO) -/
theorem fall_F03 :
    bekanntgabeAO (.nurLand .BE) ⟨2025, 10, 27⟩ = ⟨2025, 10, 31⟩ ∧
      fristendeDatum (einspruchAO (.nurLand .BE) (bekanntgabeAO (.nurLand .BE) ⟨2025, 10, 27⟩)) = ⟨2025, 12, 1⟩ := by
  decide +kernel

/-- F04 · Bekanntgabefiktion: Aufgabe 31.05.2026 in Bayern: vierter Tag Fronleichnam → 05.06., Einspruchsende 05.07. (Sonntag) → 06.07. (§ 122 Abs. 2 Nr. 1 AO, § 108 Abs. 3 AO, § 355 Abs. 1 AO) -/
theorem fall_F04 :
    bekanntgabeAO (.nurLand .BY) ⟨2026, 5, 31⟩ = ⟨2026, 6, 5⟩ ∧
      fristendeDatum (einspruchAO (.nurLand .BY) (bekanntgabeAO (.nurLand .BY) ⟨2026, 5, 31⟩)) = ⟨2026, 7, 6⟩ := by
  decide +kernel

/-- F05 · Bekanntgabefiktion: Aufgabe 21.12.2026: vierter Tag 1. Weihnachtstag → 28.12., Einspruchsende 28.01.2027 (§ 122 Abs. 2 Nr. 1 AO, § 108 Abs. 3 AO, § 355 Abs. 1 AO) -/
theorem fall_F05 :
    bekanntgabeAO (.nurLand .BE) ⟨2026, 12, 21⟩ = ⟨2026, 12, 28⟩ ∧
      fristendeDatum (einspruchAO (.nurLand .BE) (bekanntgabeAO (.nurLand .BE) ⟨2026, 12, 21⟩)) = ⟨2027, 1, 28⟩ := by
  decide +kernel

/-- F06 · Bekanntgabefiktion: Aufgabe 03.03.2027 in Berlin: Sonntag und Frauentag → 09.03., Einspruchsende 09.04.2027 (§ 122 Abs. 2 Nr. 1 AO, § 108 Abs. 3 AO, § 355 Abs. 1 AO) -/
theorem fall_F06 :
    bekanntgabeAO (.nurLand .BE) ⟨2027, 3, 3⟩ = ⟨2027, 3, 9⟩ ∧
      fristendeDatum (einspruchAO (.nurLand .BE) (bekanntgabeAO (.nurLand .BE) ⟨2027, 3, 3⟩)) = ⟨2027, 4, 9⟩ := by
  decide +kernel

/-- F07 · Bekanntgabefiktion: Aufgabe 03.03.2027 in Bayern: Sonntag → 08.03., Einspruchsende 08.04.2027 (§ 122 Abs. 2 Nr. 1 AO, § 108 Abs. 3 AO, § 355 Abs. 1 AO) -/
theorem fall_F07 :
    bekanntgabeAO (.nurLand .BY) ⟨2027, 3, 3⟩ = ⟨2027, 3, 8⟩ ∧
      fristendeDatum (einspruchAO (.nurLand .BY) (bekanntgabeAO (.nurLand .BY) ⟨2027, 3, 3⟩)) = ⟨2027, 4, 8⟩ := by
  decide +kernel

/-- F08 · Bekanntgabefiktion: Aufgabe 31.12.2024 in Berlin: Dreitagesfiktion (vor PostModG) → Freitag 03.01.2025, Einspruchsende 03.02.2025 (§ 122 Abs. 2 Nr. 1 AO, § 108 Abs. 3 AO, § 355 Abs. 1 AO) -/
theorem fall_F08 :
    bekanntgabeAO (.nurLand .BE) ⟨2024, 12, 31⟩ = ⟨2025, 1, 3⟩ ∧
      fristendeDatum (einspruchAO (.nurLand .BE) (bekanntgabeAO (.nurLand .BE) ⟨2024, 12, 31⟩)) = ⟨2025, 2, 3⟩ := by
  decide +kernel

/-- F09 · Bekanntgabefiktion: Aufgabe 02.01.2025 in Berlin: Viertagesfiktion (PostModG) → Montag 06.01., Einspruchsende 06.02.2025 (§ 122 Abs. 2 Nr. 1 AO, § 108 Abs. 3 AO, § 355 Abs. 1 AO) -/
theorem fall_F09 :
    bekanntgabeAO (.nurLand .BE) ⟨2025, 1, 2⟩ = ⟨2025, 1, 6⟩ ∧
      fristendeDatum (einspruchAO (.nurLand .BE) (bekanntgabeAO (.nurLand .BE) ⟨2025, 1, 2⟩)) = ⟨2025, 2, 6⟩ := by
  decide +kernel

/-- F10 · Bekanntgabefiktion: Aufgabe 02.01.2025 in Bayern: vierter Tag Heilige Drei Könige → 07.01., Einspruchsende 07.02.2025 (§ 122 Abs. 2 Nr. 1 AO, § 108 Abs. 3 AO, § 355 Abs. 1 AO) -/
theorem fall_F10 :
    bekanntgabeAO (.nurLand .BY) ⟨2025, 1, 2⟩ = ⟨2025, 1, 7⟩ ∧
      fristendeDatum (einspruchAO (.nurLand .BY) (bekanntgabeAO (.nurLand .BY) ⟨2025, 1, 2⟩)) = ⟨2025, 2, 7⟩ := by
  decide +kernel

end LeanRecht.Fristen.Faelle
