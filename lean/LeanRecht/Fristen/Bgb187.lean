import LeanRecht.Fristen.Feiertage

/-!
# LeanRecht.Fristen.Bgb187

Fristberechnung nach §§ 187–193 BGB mit den Sonderregeln der Prozess- und Verfahrensordnungen.
Wortlaut geprüft gegen `data/gii/xml/{bgb,ao_1977,zpo,vwvfg}` (SHA-256 in
`results/fristen_verify.json`).

* § 187 Abs. 1 BGB (`ereignisfrist`): der Ereignistag wird nicht mitgerechnet.
* § 187 Abs. 2 BGB (`beginnfrist`): der Anfangstag wird mitgerechnet.
* § 188 Abs. 1 BGB: Tagesfrist endet mit dem letzten Tag.
* § 188 Abs. 2 BGB: Wochen-, Monats- und Jahresfrist endet am gleichbenannten bzw. gleichbezifferten
  Tag (Abs. 1) oder an dessen Vortag (Abs. 2).
* § 188 Abs. 3 BGB: fehlt dieser Tag im letzten Monat, endet die Frist am Monatsletzten.
* § 189 Abs. 1 BGB: halbes Jahr = 6 Monate, Vierteljahr = 3 Monate, halber Monat = 15 Tage.
* Werktagsregel (Sonnabend, Sonntag, Feiertag ⇒ nächster Werktag):
  - BGB § 193 nur, wenn eine Willenserklärung abzugeben oder eine Leistung zu bewirken ist;
  - AO § 108 Abs. 3 für jedes Fristende, außer behördliche Leistungszeiträume (Abs. 4);
  - ZPO § 222 Abs. 2 für jedes Fristende („allgemeiner Feiertag“);
  - VwVfG § 31 Abs. 3 Satz 1, außer bei Mitteilung eines bestimmten Tages unter Hinweis auf
    die Vorschrift (Satz 2) und bei behördlichen Leistungszeiträumen (Abs. 4).
  § 108 Abs. 3 AO kennt keinen Satz 2; der Hinweis-Vorbehalt gilt nur im VwVfG.
* § 122 Abs. 2 Nr. 1 AO: Bekanntgabe „am vierten Tage nach der Aufgabe zur Post“ (Fassung des
  Postrechtsmodernisierungsgesetzes, anzuwenden bei Aufgabe zur Post ab dem 01.01.2025); bei
  Aufgabe bis zum 31.12.2024 gilt die frühere Fiktion „am dritten Tage“. Nach BFH, Urteil vom
  14.10.2003 – IX R 68/98, verschiebt § 108 Abs. 3 AO auch diesen Tag.
-/

namespace LeanRecht.Fristen

/-! ## Nächster Werktag -/

/-- Suche ab `z` mit Brennstoff `n`: erster Werktag in `z, …, z + n - 1`. -/
def sucheWerktag (o : Ort) : Nat → Nat → Nat
  | 0, z => z
  | n + 1, z => if istWerktag o z then z else sucheWerktag o n (z + 1)

/-- Der Tag selbst, falls Werktag, sonst der nächste Werktag (neun Kandidaten genügen). -/
def naechsterWerktag (o : Ort) (z : Nat) : Nat := sucheWerktag o 9 z

theorem suche_schranken (o : Ort) (n z : Nat) :
    z ≤ sucheWerktag o n z ∧ sucheWerktag o n z ≤ z + n := by
  induction n generalizing z with
  | zero => simp [sucheWerktag]
  | succ n ih =>
    simp only [sucheWerktag]
    split
    · omega
    · have := ih (z + 1); omega

theorem suche_minimal (o : Ort) (n z k : Nat) (h1 : z ≤ k) (h2 : k < sucheWerktag o n z) :
    istWerktag o k = false := by
  induction n generalizing z with
  | zero => simp [sucheWerktag] at h2; omega
  | succ n ih =>
    simp only [sucheWerktag] at h2
    split at h2
    · omega
    · rename_i hz
      rcases Nat.eq_or_lt_of_le h1 with h | h
      · subst h; simpa using hz
      · exact ih (z + 1) (by omega) h2

theorem suche_treffer (o : Ort) (n z : Nat) (h : ∃ k, k < n ∧ istWerktag o (z + k) = true) :
    istWerktag o (sucheWerktag o n z) = true := by
  induction n generalizing z with
  | zero => obtain ⟨k, hk, _⟩ := h; omega
  | succ n ih =>
    simp only [sucheWerktag]
    split
    · assumption
    · rename_i hz
      obtain ⟨k, hk, hw⟩ := h
      rcases k with _ | k
      · simp at hw; exact absurd hw hz
      · exact ih (z + 1) ⟨k, by omega, by rw [Nat.add_right_comm, Nat.add_assoc]; simpa [Nat.add_comm 1 k] using hw⟩

/-- Das Ergebnis ist immer ein Werktag. -/
theorem naechsterWerktag_ist_werktag (o : Ort) (z : Nat) :
    istWerktag o (naechsterWerktag o z) = true :=
  suche_treffer o 9 z (werktag_binnen_neun_tagen o z)

/-- Das Ergebnis liegt nie vor `z` und höchstens acht Tage danach. -/
theorem naechsterWerktag_schranken (o : Ort) (z : Nat) :
    z ≤ naechsterWerktag o z ∧ naechsterWerktag o z ≤ z + 8 := by
  have h1 := suche_schranken o 9 z
  have h2 := naechsterWerktag_ist_werktag o z
  refine ⟨h1.1, ?_⟩
  rcases Nat.lt_or_ge (naechsterWerktag o z) (z + 9) with h | h
  · omega
  · exfalso
    obtain ⟨k, hk, hw⟩ := werktag_binnen_neun_tagen o z
    have := suche_minimal o 9 z (z + k) (by omega) (by unfold naechsterWerktag at h; omega)
    rw [this] at hw; exact Bool.false_ne_true hw

/-- Kein Werktag wird übersprungen: alle Tage dazwischen sind Sonnabend, Sonntag oder Feiertag. -/
theorem naechsterWerktag_minimal (o : Ort) (z k : Nat) (h1 : z ≤ k)
    (h2 : k < naechsterWerktag o z) : istWerktag o k = false :=
  suche_minimal o 9 z k h1 h2

/-- Fällt der Tag selbst auf einen Werktag, bleibt er unverändert. -/
theorem naechsterWerktag_fix (o : Ort) (z : Nat) (h : istWerktag o z = true) :
    naechsterWerktag o z = z := by
  simp [naechsterWerktag, sucheWerktag, h]

/-! ## Fristart, Dauer, Rechtsgebiet -/

inductive FristArt where
  /-- § 187 Abs. 1 BGB: Ereignis oder Zeitpunkt im Lauf eines Tages; Ereignistag zählt nicht. -/
  | ereignisfrist
  /-- § 187 Abs. 2 BGB: Beginn eines Tages; der Anfangstag zählt mit. -/
  | beginnfrist
  deriving DecidableEq, Repr

inductive Dauer where
  | tage (n : Nat)
  | wochen (n : Nat)
  | monate (n : Nat)
  | jahre (n : Nat)
  deriving DecidableEq, Repr

/-- § 189 Abs. 1 BGB. -/
def Dauer.halbesJahr : Dauer := .monate 6
/-- § 189 Abs. 1 BGB. -/
def Dauer.vierteljahr : Dauer := .monate 3
/-- § 189 Abs. 1 BGB. -/
def Dauer.halberMonat : Dauer := .tage 15

inductive Rechtsgebiet where
  /-- §§ 187–193 BGB. -/
  | BGB
  /-- § 108 Abs. 1, 3 AO. -/
  | AO
  /-- § 222 Abs. 1, 2 ZPO. -/
  | ZPO
  /-- § 31 Abs. 1, 3 VwVfG. -/
  | VwVfG
  deriving DecidableEq, Repr

structure Anfrage where
  gebiet : Rechtsgebiet
  art : FristArt
  /-- Ereignistag (§ 187 Abs. 1) bzw. Anfangstag (§ 187 Abs. 2). -/
  anker : Datum
  dauer : Dauer
  /-- Erklärungs- oder Leistungsort (BGB), Gerichtsort (ZPO), Behördensitz (AO, VwVfG). -/
  ort : Ort
  /-- § 193 BGB: Willenserklärung abzugeben oder Leistung zu bewirken. -/
  erklaerungOderLeistung : Bool := true
  /-- § 31 Abs. 3 Satz 2 VwVfG: bestimmter Tag unter Hinweis auf die Vorschrift mitgeteilt. -/
  hinweisAufBestimmtenTag : Bool := false
  /-- § 108 Abs. 4 AO, § 31 Abs. 4 VwVfG: behördlicher Leistungszeitraum. -/
  behoerdlicherLeistungszeitraum : Bool := false
  deriving DecidableEq, Repr

/-! ## Rohes Fristende (§§ 187, 188 BGB) -/

/-- Jahr und Monat, die `n` Monate nach dem Monat von `d` liegen. -/
def zielmonat (d : Datum) (n : Nat) : Nat × Nat :=
  let idx := d.monat - 1 + n
  (d.jahr + idx / 12, idx % 12 + 1)

/-- § 188 Abs. 1 und Abs. 2 (Wochen) BGB für den Ankertag `a`. -/
def tagesfristEnde : FristArt → Nat → Nat → Nat
  | .ereignisfrist, a, n => a + n
  | .beginnfrist, a, n => a + n - 1

/-- § 188 Abs. 2 und 3 BGB für Monats- und Jahresfristen. -/
def monatsfristEnde (art : FristArt) (anker : Datum) (n : Nat) : Nat :=
  let j := (zielmonat anker n).1
  let m := (zielmonat anker n).2
  let letzter := tageImMonat j m
  match art with
  | .ereignisfrist => zuTagen ⟨j, m, min anker.tag letzter⟩
  | .beginnfrist =>
    if anker.tag ≤ letzter then zuTagen ⟨j, m, anker.tag⟩ - 1 else zuTagen ⟨j, m, letzter⟩

def rohesFristende (art : FristArt) (anker : Datum) : Dauer → Nat
  | .tage n => tagesfristEnde art (zuTagen anker) n
  | .wochen n => tagesfristEnde art (zuTagen anker) (7 * n)
  | .monate n => monatsfristEnde art anker n
  | .jahre n => monatsfristEnde art anker (12 * n)

/-! ## Werktagsregel und Fristende -/

def werktagsregelGilt (a : Anfrage) : Bool :=
  match a.gebiet with
  | .BGB => a.erklaerungOderLeistung
  | .AO => !a.behoerdlicherLeistungszeitraum
  | .ZPO => true
  | .VwVfG => !a.behoerdlicherLeistungszeitraum && !a.hinweisAufBestimmtenTag

def Anfrage.roh (a : Anfrage) : Nat := rohesFristende a.art a.anker a.dauer

/-- Fristende als Tageszahl. -/
def fristende (a : Anfrage) : Nat :=
  if werktagsregelGilt a then naechsterWerktag a.ort a.roh else a.roh

def fristendeDatum (a : Anfrage) : Datum := vonTagen (fristende a)

/-- Stichtag des Postrechtsmodernisierungsgesetzes für § 122 Abs. 2 Nr. 1 AO: Aufgabe zur Post
ab dem 01.01.2025. -/
def postModGStichtag : Datum := ⟨2025, 1, 1⟩

/-- § 122 Abs. 2 Nr. 1 AO: „am vierten Tage nach der Aufgabe zur Post“ bei Aufgabe ab dem
01.01.2025, „am dritten Tage“ bei Aufgabe bis zum 31.12.2024 (Fassung vor dem PostModG). -/
def bekanntgabeTageAO (aufgabe : Datum) : Nat :=
  if zuTagen aufgabe < zuTagen postModGStichtag then 3 else 4

/-- Bekanntgabefiktion nach § 122 Abs. 2 Nr. 1 AO mit Verschiebung nach § 108 Abs. 3 AO. -/
def bekanntgabeAO (o : Ort) (aufgabe : Datum) : Datum :=
  vonTagen (naechsterWerktag o (zuTagen aufgabe + bekanntgabeTageAO aufgabe))

/-! ## Allgemeine Sätze -/

/-- **Hauptsatz.** Greift die Werktagsregel (§ 193 BGB, § 108 Abs. 3 AO, § 222 Abs. 2 ZPO,
§ 31 Abs. 3 VwVfG), ist das berechnete Fristende für **jede** Anfrage – jedes Datum, jede Dauer,
jedes Land, jeden kommunalen Zusatz – nie ein Sonnabend, Sonntag oder Feiertag am Ort. -/
theorem fristende_nie_wochenende_oder_feiertag (a : Anfrage) (h : werktagsregelGilt a = true) :
    wochentag (fristende a) ≠ .sonnabend ∧ wochentag (fristende a) ≠ .sonntag ∧
    istFeiertag a.ort (fristende a) = false := by
  have hw := naechsterWerktag_ist_werktag a.ort a.roh
  simp only [fristende, h, ite_true]
  generalize naechsterWerktag a.ort a.roh = z at hw
  simp only [istWerktag, istWochenende, Bool.and_eq_true, Bool.not_eq_true',
    decide_eq_false_iff_not, Nat.not_le] at hw
  obtain ⟨hlt, hf⟩ := hw
  refine ⟨?_, ?_, hf⟩ <;> simp only [wochentag] <;> generalize wochentagNr z = w at hlt <;>
    (rcases w with _ | _ | _ | _ | _ | w <;> simp [Wochentag.vonNr] <;> omega)

/-- Das Fristende ist ein Werktag am Ort und liegt nie vor dem rohen Ende; kein Werktag dazwischen
wird übersprungen. -/
theorem fristende_naechster_werktag (a : Anfrage) (h : werktagsregelGilt a = true) :
    istWerktag a.ort (fristende a) = true ∧ a.roh ≤ fristende a ∧ fristende a ≤ a.roh + 8 ∧
    ∀ k, a.roh ≤ k → k < fristende a → istWerktag a.ort k = false := by
  simp only [fristende, h, ite_true]
  exact ⟨naechsterWerktag_ist_werktag _ _, (naechsterWerktag_schranken _ _).1,
    (naechsterWerktag_schranken _ _).2, fun k h1 h2 => naechsterWerktag_minimal _ _ k h1 h2⟩

/-- Ohne Werktagsregel bleibt das rohe Fristende stehen. -/
theorem fristende_ohne_werktagsregel (a : Anfrage) (h : werktagsregelGilt a = false) :
    fristende a = a.roh := by
  simp [fristende, h]

/-- **§ 187 Abs. 1 vs. Abs. 2 BGB:** bei gleichem Ankertag endet die Ereignisfrist nach Tagen oder
Wochen genau einen Tag später als die Beginnfrist (für jede Dauer ≥ 1). -/
theorem ereignis_vs_beginn_unterschied (anker : Datum) (n : Nat) (hn : 1 ≤ n) :
    rohesFristende .ereignisfrist anker (.tage n) = rohesFristende .beginnfrist anker (.tage n) + 1 ∧
    rohesFristende .ereignisfrist anker (.wochen n) =
      rohesFristende .beginnfrist anker (.wochen n) + 1 := by
  simp only [rohesFristende, tagesfristEnde]
  omega

/-- Eine Ereignisfrist (Ereignis am Tag `x`) und eine Beginnfrist mit Anfangstag `x + 1` enden bei
Tages- und Wochenfristen am selben Tag – für jedes Datum. -/
theorem ereignis_gleich_beginn_folgetag (anker : Datum) (n : Nat) (hn : 1 ≤ n) :
    rohesFristende .ereignisfrist anker (.tage n) =
      rohesFristende .beginnfrist (vonTagen (zuTagen anker + 1)) (.tage n) ∧
    rohesFristende .ereignisfrist anker (.wochen n) =
      rohesFristende .beginnfrist (vonTagen (zuTagen anker + 1)) (.wochen n) := by
  simp only [rohesFristende, tagesfristEnde, zuTagen_vonTagen]
  omega

/-- Gleiches Fristende in BGB (Erklärung/Leistung), AO, ZPO und VwVfG ohne Sonderlage. -/
theorem rechtsgebiete_paritaet (art : FristArt) (anker : Datum) (dauer : Dauer) (ort : Ort) :
    fristende ⟨.BGB, art, anker, dauer, ort, true, false, false⟩ =
      fristende ⟨.AO, art, anker, dauer, ort, true, false, false⟩ ∧
    fristende ⟨.AO, art, anker, dauer, ort, true, false, false⟩ =
      fristende ⟨.ZPO, art, anker, dauer, ort, true, false, false⟩ ∧
    fristende ⟨.ZPO, art, anker, dauer, ort, true, false, false⟩ =
      fristende ⟨.VwVfG, art, anker, dauer, ort, true, false, false⟩ := by
  simp [fristende, werktagsregelGilt, Anfrage.roh]

/-- § 193 BGB greift nur bei Willenserklärung oder Leistung (z. B. nicht für Kündigungsfristen). -/
theorem bgb_193_tatbestand (art : FristArt) (anker : Datum) (dauer : Dauer) (ort : Ort) (h v : Bool) :
    fristende ⟨.BGB, art, anker, dauer, ort, false, h, v⟩ = rohesFristende art anker dauer := by
  simp [fristende, werktagsregelGilt, Anfrage.roh]

/-- § 108 Abs. 3 AO gilt unabhängig vom Tatbestand des § 193 BGB und kennt keinen Hinweis-Vorbehalt. -/
theorem ao_108_abs3_unbedingt (art : FristArt) (anker : Datum) (dauer : Dauer) (ort : Ort)
    (e h : Bool) :
    fristende ⟨.AO, art, anker, dauer, ort, e, h, false⟩ =
      naechsterWerktag ort (rohesFristende art anker dauer) := by
  simp [fristende, werktagsregelGilt, Anfrage.roh]

/-- § 222 Abs. 2 ZPO verschiebt jedes Fristende. -/
theorem zpo_222_abs2_unbedingt (art : FristArt) (anker : Datum) (dauer : Dauer) (ort : Ort)
    (e h v : Bool) :
    fristende ⟨.ZPO, art, anker, dauer, ort, e, h, v⟩ =
      naechsterWerktag ort (rohesFristende art anker dauer) := by
  simp [fristende, werktagsregelGilt, Anfrage.roh]

/-- § 31 Abs. 3 Satz 2 VwVfG: mit Hinweis mitgeteilter bestimmter Tag wird nicht verschoben. -/
theorem vwvfg_31_abs3_satz2 (art : FristArt) (anker : Datum) (dauer : Dauer) (ort : Ort)
    (e v : Bool) :
    fristende ⟨.VwVfG, art, anker, dauer, ort, e, true, v⟩ = rohesFristende art anker dauer := by
  simp [fristende, werktagsregelGilt, Anfrage.roh]

/-- § 108 Abs. 4 AO, § 31 Abs. 4 VwVfG: behördliche Leistungszeiträume enden am letzten Tag. -/
theorem leistungszeitraum_ohne_verschiebung (art : FristArt) (anker : Datum) (dauer : Dauer)
    (ort : Ort) (e h : Bool) :
    fristende ⟨.AO, art, anker, dauer, ort, e, h, true⟩ = rohesFristende art anker dauer ∧
    fristende ⟨.VwVfG, art, anker, dauer, ort, e, h, true⟩ = rohesFristende art anker dauer := by
  simp [fristende, werktagsregelGilt, Anfrage.roh]

/-- Die Bekanntgabe nach § 122 Abs. 2 Nr. 1, § 108 Abs. 3 AO fällt immer auf einen Werktag. -/
theorem bekanntgabe_ist_werktag (o : Ort) (aufgabe : Datum) :
    istWerktag o (zuTagen (bekanntgabeAO o aufgabe)) = true := by
  simp only [bekanntgabeAO, zuTagen_vonTagen]
  exact naechsterWerktag_ist_werktag _ _

/-- Die Fiktion zählt drei Tage bei Aufgabe vor dem 01.01.2025 und vier Tage ab dann – für jedes
Datum. -/
theorem bekanntgabe_tage_stichtag (aufgabe : Datum) :
    (zuTagen aufgabe < zuTagen postModGStichtag → bekanntgabeTageAO aufgabe = 3) ∧
    (zuTagen postModGStichtag ≤ zuTagen aufgabe → bekanntgabeTageAO aufgabe = 4) := by
  unfold bekanntgabeTageAO
  constructor
  · intro h; simp [h]
  · intro h; simp [Nat.not_lt.mpr h]

/-- **PostModG-Stichtag (§ 122 Abs. 2 Nr. 1 AO), Berlin.** Aufgabe zur Post am Dienstag
31.12.2024: Dreitagesfiktion ⇒ Bekanntgabe Freitag 03.01.2025 (die Viertagesfiktion ergäbe
Sonnabend 04.01. ⇒ Montag 06.01.2025). Aufgabe am Donnerstag 02.01.2025: Viertagesfiktion ⇒
Montag 06.01.2025; in Bayern ist das Heilige Drei Könige ⇒ Dienstag 07.01.2025. -/
theorem bekanntgabe_postmodg_stichtag :
    bekanntgabeTageAO ⟨2024, 12, 31⟩ = 3 ∧
    bekanntgabeAO (.nurLand .BE) ⟨2024, 12, 31⟩ = ⟨2025, 1, 3⟩ ∧
    wochentag (zuTagen ⟨2025, 1, 3⟩) = .freitag ∧
    vonTagen (naechsterWerktag (.nurLand .BE) (zuTagen ⟨2024, 12, 31⟩ + 4)) = ⟨2025, 1, 6⟩ ∧
    bekanntgabeTageAO ⟨2025, 1, 2⟩ = 4 ∧
    bekanntgabeAO (.nurLand .BE) ⟨2025, 1, 2⟩ = ⟨2025, 1, 6⟩ ∧
    bekanntgabeAO (.nurLand .BY) ⟨2025, 1, 2⟩ = ⟨2025, 1, 7⟩ := by decide +kernel

/-! ## Monatsende, Schaltjahr, Feiertagsketten (Kernauswertung) -/

/-- **§ 188 Abs. 3 BGB:** 31.01.2026 + 1 Monat = 28.02.2026 (Sonnabend) ⇒ § 193 BGB: Montag
02.03.2026; im Schaltjahr 31.01.2024 + 1 Monat = 29.02.2024 (Donnerstag), keine Verschiebung. -/
theorem monatsende_kappung_2026_und_2024 :
    vonTagen (rohesFristende .ereignisfrist ⟨2026, 1, 31⟩ (.monate 1)) = ⟨2026, 2, 28⟩ ∧
    wochentag (rohesFristende .ereignisfrist ⟨2026, 1, 31⟩ (.monate 1)) = .sonnabend ∧
    fristendeDatum ⟨.BGB, .ereignisfrist, ⟨2026, 1, 31⟩, .monate 1, .nurLand .BE, true, false, false⟩
      = ⟨2026, 3, 2⟩ ∧
    vonTagen (rohesFristende .ereignisfrist ⟨2024, 1, 31⟩ (.monate 1)) = ⟨2024, 2, 29⟩ ∧
    wochentag (rohesFristende .ereignisfrist ⟨2024, 1, 31⟩ (.monate 1)) = .donnerstag ∧
    fristendeDatum ⟨.BGB, .ereignisfrist, ⟨2024, 1, 31⟩, .monate 1, .nurLand .BE, true, false, false⟩
      = ⟨2024, 2, 29⟩ := by decide +kernel

/-- Ereignisfrist ab 31.01. und Beginnfrist ab 01.02. enden gleich (28.02.2026 ⇒ 02.03.2026). -/
theorem ereignis_31jan_gleich_beginn_1feb_2026 :
    rohesFristende .ereignisfrist ⟨2026, 1, 31⟩ (.monate 1) =
      rohesFristende .beginnfrist ⟨2026, 2, 1⟩ (.monate 1) ∧
    fristendeDatum ⟨.BGB, .beginnfrist, ⟨2026, 2, 1⟩, .monate 1, .nurLand .BY, true, false, false⟩
      = ⟨2026, 3, 2⟩ := by decide +kernel

/-- Bei Monatsfristen gilt die Tagesregel nicht: Ereignis 28.02.2026 + 1 Monat = 28.03.2026,
Beginn 01.03.2026 + 1 Monat = 31.03.2026. -/
theorem monatsfrist_ereignis_beginn_asymmetrie :
    vonTagen (rohesFristende .ereignisfrist ⟨2026, 2, 28⟩ (.monate 1)) = ⟨2026, 3, 28⟩ ∧
    vonTagen (rohesFristende .beginnfrist ⟨2026, 3, 1⟩ (.monate 1)) = ⟨2026, 3, 31⟩ := by decide +kernel

/-- Jahresfristen über den Schalttag: 29.02.2024 + 1 Jahr = 28.02.2025 (§ 188 Abs. 3 BGB). -/
theorem jahresfrist_schalttag :
    vonTagen (rohesFristende .ereignisfrist ⟨2024, 2, 29⟩ (.jahre 1)) = ⟨2025, 2, 28⟩ ∧
    vonTagen (rohesFristende .beginnfrist ⟨2024, 2, 29⟩ (.jahre 1)) = ⟨2025, 2, 28⟩ ∧
    vonTagen (rohesFristende .beginnfrist ⟨2024, 3, 1⟩ (.jahre 1)) = ⟨2025, 2, 28⟩ ∧
    vonTagen (rohesFristende .ereignisfrist ⟨2023, 2, 28⟩ (.jahre 1)) = ⟨2024, 2, 28⟩ := by decide +kernel

/-- Karfreitag bis Ostermontag: Fristende Karfreitag 03.04.2026 ⇒ Dienstag 07.04.2026 (vier Tage). -/
theorem karfreitag_vier_tage_2026 :
    fristendeDatum ⟨.ZPO, .ereignisfrist, ⟨2026, 3, 20⟩, .wochen 2, .nurLand .NW, true, false, false⟩
      = ⟨2026, 4, 7⟩ := by decide +kernel

/-- Weihnachten und Neujahr: 25.12.2026 (Freitag) ⇒ Montag 28.12.2026; 01.01.2028 (Sonnabend)
⇒ Montag 03.01.2028; Silvester 31.12.2026 ist kein Feiertag. -/
theorem weihnachten_und_neujahr :
    fristendeDatum ⟨.AO, .ereignisfrist, ⟨2026, 11, 25⟩, .monate 1, .nurLand .HH, true, false, false⟩
      = ⟨2026, 12, 28⟩ ∧
    fristendeDatum ⟨.AO, .ereignisfrist, ⟨2027, 12, 1⟩, .monate 1, .nurLand .HH, true, false, false⟩
      = ⟨2028, 1, 3⟩ ∧
    fristendeDatum ⟨.AO, .ereignisfrist, ⟨2026, 12, 17⟩, .wochen 2, .nurLand .HH, true, false, false⟩
      = ⟨2026, 12, 31⟩ := by decide +kernel

/-! ## Länderdivergenz: derselbe Bescheid, verschiedene Fristenden -/

/-- Einspruchsfrist nach § 355 Abs. 1 AO (ein Monat ab Bekanntgabe) am Behördensitz `bl`. -/
def einspruchsfrist (bekanntgabe : Datum) (bl : Bundesland) : Datum :=
  fristendeDatum ⟨.AO, .ereignisfrist, bekanntgabe, .monate 1, .nurLand bl, true, false, false⟩

/-- Sofortige Beschwerde, § 569 Abs. 1 ZPO (zwei Wochen ab Zustellung) am Gerichtsort `bl`. -/
def beschwerdefrist (zustellung : Datum) (bl : Bundesland) : Datum :=
  fristendeDatum ⟨.ZPO, .ereignisfrist, zustellung, .wochen 2, .nurLand bl, true, false, false⟩

/-- **Länderdivergenz.** Gleicher Bescheid, verschiedene gesetzliche Fristenden in Berlin, Bayern
und Sachsen:
1. Frauentag (BE): Bekanntgabe 08.02.2027 ⇒ BE 09.03.2027, BY und SN 08.03.2027.
2. Fronleichnam (BY): Bekanntgabe 04.05.2026 ⇒ BY 05.06.2026, BE und SN 04.06.2026.
3. Reformationstag (SN): Zustellung 17.10.2028 ⇒ SN 01.11.2028, BE und BY 31.10.2028.
4. Allerheiligen (BY): Bekanntgabe 01.10.2027 ⇒ BY 02.11.2027, BE und SN 01.11.2027.
5. Buß- und Bettag (SN): Bekanntgabe 18.10.2026 ⇒ SN 19.11.2026, BE und BY 18.11.2026.
6. Heilige Drei Könige (BY): Bekanntgabe 06.12.2025 ⇒ BY 07.01.2026, BE und SN 06.01.2026.
7. Bekanntgabefiktion (§ 122 Abs. 2 Nr. 1, § 108 Abs. 3 AO): Aufgabe zur Post 27.10.2025, vierter
   Tag 31.10.2025 (Reformationstag in SN) ⇒ Bekanntgabe SN 03.11.2025, BE und BY 31.10.2025 ⇒
   Einspruchsfrist SN 03.12.2025, BE und BY 01.12.2025. -/
theorem bundesland_divergenz_beweis :
    (einspruchsfrist ⟨2027, 2, 8⟩ .BE = ⟨2027, 3, 9⟩ ∧ einspruchsfrist ⟨2027, 2, 8⟩ .BY = ⟨2027, 3, 8⟩ ∧
      einspruchsfrist ⟨2027, 2, 8⟩ .SN = ⟨2027, 3, 8⟩) ∧
    (einspruchsfrist ⟨2026, 5, 4⟩ .BY = ⟨2026, 6, 5⟩ ∧ einspruchsfrist ⟨2026, 5, 4⟩ .BE = ⟨2026, 6, 4⟩ ∧
      einspruchsfrist ⟨2026, 5, 4⟩ .SN = ⟨2026, 6, 4⟩) ∧
    (beschwerdefrist ⟨2028, 10, 17⟩ .SN = ⟨2028, 11, 1⟩ ∧
      beschwerdefrist ⟨2028, 10, 17⟩ .BE = ⟨2028, 10, 31⟩ ∧
      beschwerdefrist ⟨2028, 10, 17⟩ .BY = ⟨2028, 10, 31⟩) ∧
    (einspruchsfrist ⟨2027, 10, 1⟩ .BY = ⟨2027, 11, 2⟩ ∧
      einspruchsfrist ⟨2027, 10, 1⟩ .BE = ⟨2027, 11, 1⟩ ∧
      einspruchsfrist ⟨2027, 10, 1⟩ .SN = ⟨2027, 11, 1⟩) ∧
    (einspruchsfrist ⟨2026, 10, 18⟩ .SN = ⟨2026, 11, 19⟩ ∧
      einspruchsfrist ⟨2026, 10, 18⟩ .BE = ⟨2026, 11, 18⟩ ∧
      einspruchsfrist ⟨2026, 10, 18⟩ .BY = ⟨2026, 11, 18⟩) ∧
    (einspruchsfrist ⟨2025, 12, 6⟩ .BY = ⟨2026, 1, 7⟩ ∧
      einspruchsfrist ⟨2025, 12, 6⟩ .BE = ⟨2026, 1, 6⟩ ∧
      einspruchsfrist ⟨2025, 12, 6⟩ .SN = ⟨2026, 1, 6⟩) ∧
    (bekanntgabeAO (.nurLand .SN) ⟨2025, 10, 27⟩ = ⟨2025, 11, 3⟩ ∧
      bekanntgabeAO (.nurLand .BE) ⟨2025, 10, 27⟩ = ⟨2025, 10, 31⟩ ∧
      bekanntgabeAO (.nurLand .BY) ⟨2025, 10, 27⟩ = ⟨2025, 10, 31⟩ ∧
      einspruchsfrist (bekanntgabeAO (.nurLand .SN) ⟨2025, 10, 27⟩) .SN = ⟨2025, 12, 3⟩ ∧
      einspruchsfrist (bekanntgabeAO (.nurLand .BE) ⟨2025, 10, 27⟩) .BE = ⟨2025, 12, 1⟩ ∧
      einspruchsfrist (bekanntgabeAO (.nurLand .BY) ⟨2025, 10, 27⟩) .BY = ⟨2025, 12, 1⟩) := by
  decide +kernel

/-- Kommunale Divergenz innerhalb Bayerns: Mariä Himmelfahrt 15.08.2028 (Dienstag) nur in
katholisch geprägten Gemeinden; Augsburger Friedensfest 08.08.2028 nur in Augsburg. -/
theorem kommunale_divergenz_bayern :
    fristendeDatum ⟨.ZPO, .ereignisfrist, ⟨2028, 8, 1⟩, .wochen 2, { land := .BY }, true, false, false⟩
      = ⟨2028, 8, 15⟩ ∧
    fristendeDatum ⟨.ZPO, .ereignisfrist, ⟨2028, 8, 1⟩, .wochen 2,
      { land := .BY, mariaeHimmelfahrt := true }, true, false, false⟩ = ⟨2028, 8, 16⟩ ∧
    fristendeDatum ⟨.ZPO, .ereignisfrist, ⟨2028, 7, 25⟩, .wochen 2,
      { land := .BY, friedensfest := true }, true, false, false⟩ = ⟨2028, 8, 9⟩ ∧
    fristendeDatum ⟨.ZPO, .ereignisfrist, ⟨2028, 7, 25⟩, .wochen 2, { land := .BY }, true, false, false⟩
      = ⟨2028, 8, 8⟩ := by decide +kernel

end LeanRecht.Fristen
