import LeanRecht.Fristen.Kalender

/-!
# LeanRecht.Fristen.Feiertage

Gesetzliche Feiertage aller 16 Länder (Rechtsstand 9. Dezember 2026) als Daten:
jeder Feiertag hat eine **Regel** (fester Tag, Abstand zu Ostern, Buß- und Bettag) und eine
**Geltung** (Land, Jahr, kommunaler Zusatz).

Kommunal abhängige Feiertage sind nicht landesweit und werden nur über `Ort` zugeschaltet:

* Mariä Himmelfahrt (15.8.) in Bayern nur in Gemeinden mit überwiegend katholischer
  Bevölkerung (`Ort.mariaeHimmelfahrt`); im Saarland landesweit.
* Augsburger Hohes Friedensfest (8.8.) nur im Stadtgebiet Augsburg (`Ort.friedensfest`).
* Fronleichnam in Sachsen und Thüringen nur in den durch Landesrecht bestimmten Gemeinden
  (`Ort.fronleichnam`); in BW, BY, HE, NW, RP und SL landesweit.

Ostersonntag und Pfingstsonntag sind in Brandenburg ausdrücklich gesetzliche Feiertage (§ 2 FTG BB)
und stehen deshalb in der Tabelle; für das Fristende ändern sie nichts, weil Sonntage ohnehin kein
Werktag sind (`sonntagsfeiertage_sind_sonntage`).

Zeitliche Änderungen seit 1995: Buß- und Bettag nur noch in Sachsen (bis 1994 überall),
Reformationstag 2017 einmalig bundesweit und ab 2018 auch in HB, HH, NI, SH, Frauentag in
Berlin ab 2019 und in Mecklenburg-Vorpommern ab 2023, Weltkindertag in Thüringen ab 2019,
Tag der Befreiung (8.5.) in Berlin einmalig 2020 und 2025, 75. Jahrestag des Volksaufstands vom
17. Juni 1953 in Berlin einmalig am 17.06.2028.

Hauptsatz: `werktag_binnen_neun_tagen` – von jedem Tag aus ist in jedem Land und für jede
kommunale Konstellation binnen neun Tagen ein Werktag erreicht. Der Beweis zeigt, dass
Dienstag, Mittwoch und Donnerstag einer Woche nie alle drei Feiertage sind.
-/

namespace LeanRecht.Fristen

/-! ## Länder und Orte -/

inductive Bundesland where
  | BW | BY | BE | BB | HB | HH | HE | MV | NI | NW | RP | SL | SN | ST | SH | TH
  deriving DecidableEq, Repr

def Bundesland.alle : List Bundesland :=
  [.BW, .BY, .BE, .BB, .HB, .HH, .HE, .MV, .NI, .NW, .RP, .SL, .SN, .ST, .SH, .TH]

def Bundesland.name : Bundesland → String
  | .BW => "Baden-Württemberg"
  | .BY => "Bayern"
  | .BE => "Berlin"
  | .BB => "Brandenburg"
  | .HB => "Bremen"
  | .HH => "Hamburg"
  | .HE => "Hessen"
  | .MV => "Mecklenburg-Vorpommern"
  | .NI => "Niedersachsen"
  | .NW => "Nordrhein-Westfalen"
  | .RP => "Rheinland-Pfalz"
  | .SL => "Saarland"
  | .SN => "Sachsen"
  | .ST => "Sachsen-Anhalt"
  | .SH => "Schleswig-Holstein"
  | .TH => "Thüringen"

/-- Erklärungs-, Leistungs- oder Behördenort: Land plus kommunale Zusätze. -/
structure Ort where
  land : Bundesland
  /-- BY: Gemeinde mit überwiegend katholischer Bevölkerung (Mariä Himmelfahrt). -/
  mariaeHimmelfahrt : Bool := false
  /-- BY: Stadtgebiet Augsburg (Augsburger Hohes Friedensfest, 8. August). -/
  friedensfest : Bool := false
  /-- SN/TH: durch Landesrecht bestimmte Gemeinde mit Feiertag Fronleichnam. -/
  fronleichnam : Bool := false
  deriving DecidableEq, Repr

/-- Nur landesweite Feiertage. -/
def Ort.nurLand (bl : Bundesland) : Ort := { land := bl }

/-! ## Feiertage und Regeln -/

inductive Regel where
  /-- Fester Kalendertag. -/
  | fest (monat tag : Nat)
  /-- Ostersonntag minus `vor` plus `nach` Tage. -/
  | ostern (vor nach : Nat)
  /-- Mittwoch vor dem 23. November. -/
  | bussUndBettag
  deriving DecidableEq, Repr

inductive Feiertag where
  | neujahr
  | heiligeDreiKoenige
  | frauentag
  | karfreitag
  | ostersonntag
  | ostermontag
  | tagDerArbeit
  | tagDerBefreiung
  | christiHimmelfahrt
  | pfingstsonntag
  | pfingstmontag
  | fronleichnam
  | jahrestag17Juni
  | friedensfest
  | mariaeHimmelfahrt
  | weltkindertag
  | tagDerDeutschenEinheit
  | reformationstag
  | allerheiligen
  | bussUndBettag
  | ersterWeihnachtstag
  | zweiterWeihnachtstag
  deriving DecidableEq, Repr

def Feiertag.alle : List Feiertag :=
  [.neujahr, .heiligeDreiKoenige, .frauentag, .karfreitag, .ostersonntag, .ostermontag,
   .tagDerArbeit, .tagDerBefreiung, .christiHimmelfahrt, .pfingstsonntag, .pfingstmontag,
   .fronleichnam, .jahrestag17Juni, .friedensfest, .mariaeHimmelfahrt, .weltkindertag, .tagDerDeutschenEinheit, .reformationstag,
   .allerheiligen, .bussUndBettag, .ersterWeihnachtstag, .zweiterWeihnachtstag]

def Feiertag.name : Feiertag → String
  | .neujahr => "Neujahr"
  | .heiligeDreiKoenige => "Heilige Drei Könige"
  | .frauentag => "Internationaler Frauentag"
  | .karfreitag => "Karfreitag"
  | .ostersonntag => "Ostersonntag"
  | .ostermontag => "Ostermontag"
  | .tagDerArbeit => "Tag der Arbeit"
  | .tagDerBefreiung => "Tag der Befreiung"
  | .christiHimmelfahrt => "Christi Himmelfahrt"
  | .pfingstsonntag => "Pfingstsonntag"
  | .pfingstmontag => "Pfingstmontag"
  | .fronleichnam => "Fronleichnam"
  | .jahrestag17Juni => "75. Jahrestag des Volksaufstands vom 17. Juni 1953"
  | .friedensfest => "Augsburger Hohes Friedensfest"
  | .mariaeHimmelfahrt => "Mariä Himmelfahrt"
  | .weltkindertag => "Weltkindertag"
  | .tagDerDeutschenEinheit => "Tag der Deutschen Einheit"
  | .reformationstag => "Reformationstag"
  | .allerheiligen => "Allerheiligen"
  | .bussUndBettag => "Buß- und Bettag"
  | .ersterWeihnachtstag => "1. Weihnachtstag"
  | .zweiterWeihnachtstag => "2. Weihnachtstag"

def Feiertag.regel : Feiertag → Regel
  | .neujahr => .fest 1 1
  | .heiligeDreiKoenige => .fest 1 6
  | .frauentag => .fest 3 8
  | .karfreitag => .ostern 2 0
  | .ostersonntag => .ostern 0 0
  | .ostermontag => .ostern 0 1
  | .tagDerArbeit => .fest 5 1
  | .tagDerBefreiung => .fest 5 8
  | .christiHimmelfahrt => .ostern 0 39
  | .pfingstsonntag => .ostern 0 49
  | .pfingstmontag => .ostern 0 50
  | .fronleichnam => .ostern 0 60
  | .jahrestag17Juni => .fest 6 17
  | .friedensfest => .fest 8 8
  | .mariaeHimmelfahrt => .fest 8 15
  | .weltkindertag => .fest 9 20
  | .tagDerDeutschenEinheit => .fest 10 3
  | .reformationstag => .fest 10 31
  | .allerheiligen => .fest 11 1
  | .bussUndBettag => .bussUndBettag
  | .ersterWeihnachtstag => .fest 12 25
  | .zweiterWeihnachtstag => .fest 12 26

/-- Buß- und Bettag: der Mittwoch im Zeitraum 16.–22. November. -/
def bussUndBettagTage (y : Nat) : Nat :=
  let z := zuTagen ⟨y, 11, 22⟩
  z - (wochentagNr z + 5) % 7

def Regel.tage : Regel → Nat → Nat
  | .fest m t, y => zuTagen ⟨y, m, t⟩
  | .ostern v n, y => osterTage y + n - v
  | .bussUndBettag, y => bussUndBettagTage y

/-- Tageszahl des Feiertags im Kalenderjahr `y`. -/
def Feiertag.tage (f : Feiertag) (y : Nat) : Nat := f.regel.tage y

/-- Geltung eines Feiertags am Ort `o` im Kalenderjahr `y`. -/
def Feiertag.gilt : Feiertag → Ort → Nat → Bool
  | .neujahr, _, _ => true
  | .heiligeDreiKoenige, o, _ => [Bundesland.BW, .BY, .ST].contains o.land
  | .frauentag, o, y => (o.land == .BE && 2019 ≤ y) || (o.land == .MV && 2023 ≤ y)
  | .karfreitag, _, _ => true
  | .ostersonntag, o, _ => o.land == .BB
  | .ostermontag, _, _ => true
  | .tagDerArbeit, _, _ => true
  | .tagDerBefreiung, o, y => o.land == .BE && (y == 2020 || y == 2025)
  | .christiHimmelfahrt, _, _ => true
  | .pfingstsonntag, o, _ => o.land == .BB
  | .pfingstmontag, _, _ => true
  | .fronleichnam, o, _ =>
      [Bundesland.BW, .BY, .HE, .NW, .RP, .SL].contains o.land ||
        (o.fronleichnam && [Bundesland.SN, .TH].contains o.land)
  | .jahrestag17Juni, o, y => o.land == .BE && y == 2028
  | .friedensfest, o, _ => o.land == .BY && o.friedensfest
  | .mariaeHimmelfahrt, o, _ => o.land == .SL || (o.land == .BY && o.mariaeHimmelfahrt)
  | .weltkindertag, o, y => o.land == .TH && 2019 ≤ y
  | .tagDerDeutschenEinheit, _, y => 1990 ≤ y
  | .reformationstag, o, y =>
      [Bundesland.BB, .MV, .SN, .ST, .TH].contains o.land ||
        ([Bundesland.HB, .HH, .NI, .SH].contains o.land && 2018 ≤ y) || y == 2017
  | .allerheiligen, o, _ => [Bundesland.BW, .BY, .NW, .RP, .SL].contains o.land
  | .bussUndBettag, o, y => o.land == .SN || y ≤ 1994
  | .ersterWeihnachtstag, _, _ => true
  | .zweiterWeihnachtstag, _, _ => true

/-- Gesetzlicher Feiertag am Ort `o` am Tag `z`. -/
def istFeiertag (o : Ort) (z : Nat) : Bool :=
  let y := (vonTagen z).jahr
  Feiertag.alle.any (fun f => f.gilt o y && f.tage y == z)

/-- Welcher Feiertag (falls einer) am Tag `z` am Ort `o` gilt. -/
def feiertagAm (o : Ort) (z : Nat) : Option Feiertag :=
  let y := (vonTagen z).jahr
  Feiertag.alle.find? (fun f => f.gilt o y && f.tage y == z)

/-- Sonnabend oder Sonntag. -/
def istWochenende (z : Nat) : Bool := 5 ≤ wochentagNr z

/-- Werktag im Sinne der §§ 193 BGB, 108 Abs. 3 AO, 222 Abs. 2 ZPO, 31 Abs. 3 VwVfG. -/
def istWerktag (o : Ort) (z : Nat) : Bool := !istWochenende z && !istFeiertag o z

/-- Alle am Ort geltenden Feiertage eines Kalenderjahres in Kalenderreihenfolge. -/
def feiertageImJahr (o : Ort) (y : Nat) : List (Feiertag × Datum) :=
  (Feiertag.alle.filter (fun f => f.gilt o y)).map (fun f => (f, vonTagen (f.tage y)))

/-! ## Feiertagstabellen 2026 (Kernauswertung) -/

theorem feiertage_2026_bayern :
    feiertageImJahr (.nurLand .BY) 2026 =
      [(.neujahr, ⟨2026, 1, 1⟩), (.heiligeDreiKoenige, ⟨2026, 1, 6⟩), (.karfreitag, ⟨2026, 4, 3⟩),
       (.ostermontag, ⟨2026, 4, 6⟩), (.tagDerArbeit, ⟨2026, 5, 1⟩),
       (.christiHimmelfahrt, ⟨2026, 5, 14⟩), (.pfingstmontag, ⟨2026, 5, 25⟩),
       (.fronleichnam, ⟨2026, 6, 4⟩), (.tagDerDeutschenEinheit, ⟨2026, 10, 3⟩),
       (.allerheiligen, ⟨2026, 11, 1⟩), (.ersterWeihnachtstag, ⟨2026, 12, 25⟩),
       (.zweiterWeihnachtstag, ⟨2026, 12, 26⟩)] := by decide

theorem feiertage_2026_berlin :
    feiertageImJahr (.nurLand .BE) 2026 =
      [(.neujahr, ⟨2026, 1, 1⟩), (.frauentag, ⟨2026, 3, 8⟩), (.karfreitag, ⟨2026, 4, 3⟩),
       (.ostermontag, ⟨2026, 4, 6⟩), (.tagDerArbeit, ⟨2026, 5, 1⟩),
       (.christiHimmelfahrt, ⟨2026, 5, 14⟩), (.pfingstmontag, ⟨2026, 5, 25⟩),
       (.tagDerDeutschenEinheit, ⟨2026, 10, 3⟩), (.ersterWeihnachtstag, ⟨2026, 12, 25⟩),
       (.zweiterWeihnachtstag, ⟨2026, 12, 26⟩)] := by decide

theorem feiertage_2026_sachsen :
    feiertageImJahr (.nurLand .SN) 2026 =
      [(.neujahr, ⟨2026, 1, 1⟩), (.karfreitag, ⟨2026, 4, 3⟩), (.ostermontag, ⟨2026, 4, 6⟩),
       (.tagDerArbeit, ⟨2026, 5, 1⟩), (.christiHimmelfahrt, ⟨2026, 5, 14⟩),
       (.pfingstmontag, ⟨2026, 5, 25⟩), (.tagDerDeutschenEinheit, ⟨2026, 10, 3⟩),
       (.reformationstag, ⟨2026, 10, 31⟩), (.bussUndBettag, ⟨2026, 11, 18⟩),
       (.ersterWeihnachtstag, ⟨2026, 12, 25⟩), (.zweiterWeihnachtstag, ⟨2026, 12, 26⟩)] := by
  decide

/-- **Brandenburg (§ 2 FTG BB):** zwölf gesetzliche Feiertage 2026 einschließlich Ostersonntag und
Pfingstsonntag. -/
theorem feiertage_2026_brandenburg :
    feiertageImJahr (.nurLand .BB) 2026 =
      [(.neujahr, ⟨2026, 1, 1⟩), (.karfreitag, ⟨2026, 4, 3⟩), (.ostersonntag, ⟨2026, 4, 5⟩),
       (.ostermontag, ⟨2026, 4, 6⟩), (.tagDerArbeit, ⟨2026, 5, 1⟩),
       (.christiHimmelfahrt, ⟨2026, 5, 14⟩), (.pfingstsonntag, ⟨2026, 5, 24⟩),
       (.pfingstmontag, ⟨2026, 5, 25⟩), (.tagDerDeutschenEinheit, ⟨2026, 10, 3⟩),
       (.reformationstag, ⟨2026, 10, 31⟩), (.ersterWeihnachtstag, ⟨2026, 12, 25⟩),
       (.zweiterWeihnachtstag, ⟨2026, 12, 26⟩)] ∧
    (feiertageImJahr (.nurLand .BB) 2026).length = 12 := by decide

/-- **Berlin, 17.06.2028:** einmaliger Feiertag zum 75. Jahrestag des Volksaufstands vom
17. Juni 1953 (ein Sonnabend); nicht 2027, nicht in Brandenburg. -/
theorem berlin_17_juni_2028 :
    istFeiertag (.nurLand .BE) (zuTagen { jahr := 2028, monat := 6, tag := 17 }) = true ∧
    feiertagAm (.nurLand .BE) (zuTagen ⟨2028, 6, 17⟩) = some .jahrestag17Juni ∧
    wochentag (zuTagen ⟨2028, 6, 17⟩) = .sonnabend ∧
    istFeiertag (.nurLand .BE) (zuTagen ⟨2027, 6, 17⟩) = false ∧
    istFeiertag (.nurLand .BE) (zuTagen ⟨2029, 6, 17⟩) = false ∧
    istFeiertag (.nurLand .BB) (zuTagen ⟨2028, 6, 17⟩) = false ∧
    (feiertageImJahr (.nurLand .BE) 2028).length = 11 := by decide

/-- Anzahl landesweiter Feiertage 2026 in BW, BY, BE, BB, HB, HH, HE, MV, NI, NW, RP, SL, SN,
ST, SH, TH. -/
theorem anzahl_feiertage_2026 :
    Bundesland.alle.map (fun bl => (feiertageImJahr (.nurLand bl) 2026).length) =
      [12, 12, 10, 12, 10, 10, 10, 11, 10, 11, 11, 12, 11, 11, 10, 11] := by decide

/-- Kommunale Zusätze: katholische Gemeinde in Bayern 13, Stadt Augsburg 14 Feiertage. -/
theorem kommunale_feiertage_2026 :
    (feiertageImJahr { land := .BY, mariaeHimmelfahrt := true } 2026).length = 13 ∧
    (feiertageImJahr { land := .BY, mariaeHimmelfahrt := true, friedensfest := true } 2026).length
      = 14 ∧
    istFeiertag { land := .SN, fronleichnam := true } (zuTagen ⟨2026, 6, 4⟩) = true ∧
    istFeiertag (.nurLand .SN) (zuTagen ⟨2026, 6, 4⟩) = false ∧
    istFeiertag { land := .TH, fronleichnam := true } (zuTagen ⟨2026, 6, 4⟩) = true ∧
    istFeiertag { land := .BE, fronleichnam := true } (zuTagen ⟨2026, 6, 4⟩) = false ∧
    istFeiertag (.nurLand .BY) (zuTagen ⟨2026, 8, 15⟩) = false ∧
    istFeiertag (.nurLand .SL) (zuTagen ⟨2026, 8, 15⟩) = true := by decide

/-- Zeitliche Geltung: Reformationstag 2017 in allen 16 Ländern, Frauentag BE ab 2019 und MV ab
2023, Tag der Befreiung in Berlin nur 2020 und 2025, Buß- und Bettag bis 1994 überall. -/
theorem feiertage_zeitlich :
    Bundesland.alle.all (fun bl => istFeiertag (.nurLand bl) (zuTagen ⟨2017, 10, 31⟩)) = true ∧
    istFeiertag (.nurLand .HH) (zuTagen ⟨2016, 10, 31⟩) = false ∧
    istFeiertag (.nurLand .HH) (zuTagen ⟨2018, 10, 31⟩) = true ∧
    istFeiertag (.nurLand .BE) (zuTagen ⟨2018, 3, 8⟩) = false ∧
    istFeiertag (.nurLand .BE) (zuTagen ⟨2019, 3, 8⟩) = true ∧
    istFeiertag (.nurLand .MV) (zuTagen ⟨2022, 3, 8⟩) = false ∧
    istFeiertag (.nurLand .MV) (zuTagen ⟨2023, 3, 8⟩) = true ∧
    istFeiertag (.nurLand .BE) (zuTagen ⟨2020, 5, 8⟩) = true ∧
    istFeiertag (.nurLand .BE) (zuTagen ⟨2025, 5, 8⟩) = true ∧
    istFeiertag (.nurLand .BE) (zuTagen ⟨2026, 5, 8⟩) = false ∧
    istFeiertag (.nurLand .BY) (zuTagen ⟨1994, 11, 16⟩) = true ∧
    istFeiertag (.nurLand .BY) (zuTagen ⟨1995, 11, 22⟩) = false ∧
    istFeiertag (.nurLand .SN) (zuTagen ⟨1995, 11, 22⟩) = true := by decide

/-! ## Wochentage der beweglichen Feiertage (für jedes Jahr) -/

theorem osterTage_ge (y : Nat) : 21 ≤ osterTage y := by
  rw [osterTage_eq]; omega

/-- Karfreitag ist ein Freitag, Ostermontag und Pfingstmontag sind Montage, Christi Himmelfahrt und
Fronleichnam sind Donnerstage – in jedem Jahr. -/
theorem bewegliche_feiertage_wochentage (y : Nat) :
    wochentag (Feiertag.karfreitag.tage y) = .freitag ∧
    wochentag (Feiertag.ostermontag.tage y) = .montag ∧
    wochentag (Feiertag.christiHimmelfahrt.tage y) = .donnerstag ∧
    wochentag (Feiertag.pfingstmontag.tage y) = .montag ∧
    wochentag (Feiertag.fronleichnam.tage y) = .donnerstag := by
  have hw := osterTage_wochentagNr y
  have hg := osterTage_ge y
  simp only [wochentagNr] at hw
  have e1 : wochentagNr (osterTage y + 0 - 2) = 4 := by simp only [wochentagNr]; omega
  have e2 : wochentagNr (osterTage y + 1 - 0) = 0 := by simp only [wochentagNr]; omega
  have e3 : wochentagNr (osterTage y + 39 - 0) = 3 := by simp only [wochentagNr]; omega
  have e4 : wochentagNr (osterTage y + 50 - 0) = 0 := by simp only [wochentagNr]; omega
  have e5 : wochentagNr (osterTage y + 60 - 0) = 3 := by simp only [wochentagNr]; omega
  simp only [Feiertag.tage, Feiertag.regel, Regel.tage, wochentag, e1, e2, e3, e4, e5,
    Wochentag.vonNr, and_self]

/-- Ostersonntag und Pfingstsonntag fallen in jedem Jahr auf einen Sonntag. -/
theorem sonntagsfeiertage_sind_sonntage (y : Nat) :
    wochentag (Feiertag.ostersonntag.tage y) = .sonntag ∧
    wochentag (Feiertag.pfingstsonntag.tage y) = .sonntag := by
  have hw := osterTage_wochentagNr y
  simp only [wochentagNr] at hw
  have e1 : wochentagNr (osterTage y + 0 - 0) = 6 := by simp only [wochentagNr]; omega
  have e2 : wochentagNr (osterTage y + 49 - 0) = 6 := by simp only [wochentagNr]; omega
  simp only [Feiertag.tage, Feiertag.regel, Regel.tage, wochentag, e1, e2, Wochentag.vonNr,
    and_self]

theorem bussUndBettag_eigenschaften (y : Nat) :
    wochentagNr (bussUndBettagTage y) = 2 ∧
    zuTagen ⟨y, 11, 22⟩ ≤ bussUndBettagTage y + 6 ∧ bussUndBettagTage y ≤ zuTagen ⟨y, 11, 22⟩ := by
  have : 266 ≤ zuTagen ⟨y, 11, 22⟩ := by simp [zuTagen, tagImMaerzjahr]
  unfold bussUndBettagTage
  dsimp only
  generalize zuTagen ⟨y, 11, 22⟩ = z at *
  simp only [wochentagNr]
  omega

/-- Der Buß- und Bettag ist in jedem Jahr ein Mittwoch zwischen dem 16. und 22. November. -/
theorem bussUndBettag_mittwoch (y : Nat) :
    wochentag (bussUndBettagTage y) = .mittwoch ∧
    zuTagen ⟨y, 11, 16⟩ ≤ bussUndBettagTage y ∧ bussUndBettagTage y ≤ zuTagen ⟨y, 11, 22⟩ := by
  have h := bussUndBettag_eigenschaften y
  have e : zuTagen ⟨y, 11, 22⟩ = zuTagen ⟨y, 11, 16⟩ + 6 := by simp [zuTagen, tagImMaerzjahr]
  refine ⟨?_, by omega, h.2.2⟩
  simp [wochentag, h.1, Wochentag.vonNr]

/-! ## Lage im Märzjahr und Existenz eines Werktags -/

/-- Notwendige Lagebedingung (Wochentagsnummer `w`, Tag `a` im Märzjahr) einer Regel. -/
def Regel.lageOk : Regel → Nat → Nat → Bool
  | .fest m t, _, a => a == tagImMaerzjahr m t
  | .ostern v n, w, a => w == (6 + n - v) % 7 && 21 + n - v ≤ a && a ≤ 55 + n - v
  | .bussUndBettag, w, a => w == 2 && 260 ≤ a && a ≤ 266

def lageMoeglich (w a : Nat) : Bool := Feiertag.alle.any (fun f => f.regel.lageOk w a)

theorem lage_fest (y m t w : Nat) :
    zuTagen ⟨y, m, t⟩ = jahresBasis (if m ≤ 2 then y - 1 else y) + tagImMaerzjahr m t ∧
    (Regel.fest m t).lageOk w (tagImMaerzjahr m t) = true := by
  simp [zuTagen, Regel.lageOk]

theorem lage_ostern (y v n : Nat) (hv : v ≤ 2) :
    osterTage y + n - v = jahresBasis y + (21 + osterVersatz y + n - v) ∧
    21 + osterVersatz y + n - v < 365 + n ∧
    (Regel.ostern v n).lageOk (wochentagNr (osterTage y + n - v)) (21 + osterVersatz y + n - v)
      = true := by
  have hw := osterTage_wochentagNr y
  have hv' := osterVersatz_le y
  have he := osterTage_eq y
  simp only [wochentagNr] at hw ⊢
  simp only [Regel.lageOk, Bool.and_eq_true, beq_iff_eq, decide_eq_true_eq]
  omega

theorem lage_bussUndBettag (y : Nat) :
    ∃ a, bussUndBettagTage y = jahresBasis y + a ∧ a < 365 ∧
      Regel.bussUndBettag.lageOk (wochentagNr (bussUndBettagTage y)) a = true := by
  have h := bussUndBettag_eigenschaften y
  have e : zuTagen ⟨y, 11, 22⟩ = jahresBasis y + 266 := by simp [zuTagen, tagImMaerzjahr]
  refine ⟨bussUndBettagTage y - jahresBasis y, by omega, by omega, ?_⟩
  simp only [Regel.lageOk, h.1, Bool.and_eq_true, beq_iff_eq, decide_eq_true_eq, true_and]
  omega

/-- Wohlgeformte Regel: fester Tag im Märzjahr, Osterabstand höchstens zwei Tage davor. -/
def Regel.wohlgeformt : Regel → Bool
  | .fest m t => tagImMaerzjahr m t < 365
  | .ostern v n => v ≤ 2 && n ≤ 300
  | .bussUndBettag => true

theorem regel_lage (r : Regel) (hr : r.wohlgeformt = true) (y : Nat) :
    ∃ j a, r.tage y = jahresBasis j + a ∧ a < 365 ∧ r.lageOk (wochentagNr (r.tage y)) a = true := by
  cases r with
  | fest m t =>
    simp only [Regel.wohlgeformt, decide_eq_true_eq] at hr
    obtain ⟨h1, h2⟩ := lage_fest y m t (wochentagNr (zuTagen ⟨y, m, t⟩))
    exact ⟨_, _, h1, hr, h2⟩
  | ostern v n =>
    simp only [Regel.wohlgeformt, Bool.and_eq_true, decide_eq_true_eq] at hr
    obtain ⟨h1, h2, h3⟩ := lage_ostern y v n hr.1
    exact ⟨_, _, h1, by have := osterVersatz_le y; omega, h3⟩
  | bussUndBettag =>
    obtain ⟨a, h1, h2, h3⟩ := lage_bussUndBettag y
    exact ⟨_, _, h1, h2, h3⟩

/-- Jeder Feiertagstermin liegt als `jahresBasis j + a` mit zulässiger Lage im Märzjahr. -/
theorem feiertag_lage_regel (f : Feiertag) (y : Nat) :
    ∃ j a, f.tage y = jahresBasis j + a ∧ a < 365 ∧
      f.regel.lageOk (wochentagNr (f.tage y)) a = true :=
  regel_lage f.regel (by cases f <;> decide) y

theorem feiertag_lage {o : Ort} {z : Nat} (h : istFeiertag o z = true) :
    ∃ j a, z = jahresBasis j + a ∧ a < 365 ∧ lageMoeglich (wochentagNr z) a = true := by
  unfold istFeiertag at h
  simp only [List.any_eq_true, Bool.and_eq_true, beq_iff_eq] at h
  obtain ⟨f, hf, _, hz⟩ := h
  obtain ⟨j, a, h1, h2, h3⟩ := feiertag_lage_regel f (vonTagen z).jahr
  rw [hz] at h1 h3
  refine ⟨j, a, h1, h2, ?_⟩
  unfold lageMoeglich
  exact List.any_eq_true.mpr ⟨f, hf, h3⟩

/-- Endliche Prüfung über alle 365 Märzjahrestage: ein Feiertag an einem Dienstag liegt vor dem
12. Januar (fester Termin), und auf ihn folgen nie zwei weitere Feiertage. -/
theorem keine_dreierkette :
    (List.range 365).all (fun a =>
      !lageMoeglich 1 a || (decide (a < 312) && (!lageMoeglich 2 (a + 1) || !lageMoeglich 3 (a + 2))))
      = true := by decide +kernel

theorem feiertag_wenn_kein_werktag {o : Ort} {z : Nat} (hw : wochentagNr z < 5)
    (h : istWerktag o z = false) : istFeiertag o z = true := by
  unfold istWerktag istWochenende at h
  have : decide (5 ≤ wochentagNr z) = false := by simp; omega
  simp only [this, Bool.not_false, Bool.true_and, Bool.not_eq_false'] at h
  exact h

/-- Dienstag, Mittwoch und Donnerstag derselben Woche sind nie alle drei Feiertage. -/
theorem dienstag_bis_donnerstag (o : Ort) (t : Nat) (ht : wochentagNr t = 1) :
    istWerktag o t = true ∨ istWerktag o (t + 1) = true ∨ istWerktag o (t + 2) = true := by
  by_cases h0 : istWerktag o t = true
  · exact Or.inl h0
  by_cases h1 : istWerktag o (t + 1) = true
  · exact Or.inr (Or.inl h1)
  by_cases h2 : istWerktag o (t + 2) = true
  · exact Or.inr (Or.inr h2)
  exfalso
  have w1 : wochentagNr (t + 1) = 2 := by simp only [wochentagNr] at ht ⊢; omega
  have w2 : wochentagNr (t + 2) = 3 := by simp only [wochentagNr] at ht ⊢; omega
  obtain ⟨j0, a0, e0, l0, m0⟩ :=
    feiertag_lage (feiertag_wenn_kein_werktag (by omega) (Bool.eq_false_iff.mpr h0))
  obtain ⟨j1, a1, e1, l1, m1⟩ :=
    feiertag_lage (feiertag_wenn_kein_werktag (by omega) (Bool.eq_false_iff.mpr h1))
  obtain ⟨j2, a2, e2, l2, m2⟩ :=
    feiertag_lage (feiertag_wenn_kein_werktag (by omega) (Bool.eq_false_iff.mpr h2))
  rw [ht] at m0
  rw [w1] at m1
  rw [w2] at m2
  have hk := keine_dreierkette
  rw [List.all_eq_true] at hk
  have hk0 := hk a0 (List.mem_range.mpr l0)
  simp only [m0, Bool.not_true, Bool.false_or, Bool.and_eq_true, decide_eq_true_eq,
    Bool.or_eq_true, Bool.not_eq_true'] at hk0
  obtain ⟨hlt, hk0⟩ := hk0
  have g1 := basis_eindeutig (y1 := j0) (y2 := j1) (a := a0 + 1) (b := a1) (by omega) l1 (by omega)
  have g2 := basis_eindeutig (y1 := j0) (y2 := j2) (a := a0 + 2) (b := a2) (by omega) l2 (by omega)
  rw [← g1.2] at m1
  rw [← g2.2] at m2
  rcases hk0 with hk0 | hk0
  · rw [m1] at hk0; exact Bool.false_ne_true hk0.symm
  · rw [m2] at hk0; exact Bool.false_ne_true hk0.symm

/-- **Existenz eines Werktags:** an jedem Ort ist von jedem Tag aus binnen neun Tagen
(der Tag selbst eingeschlossen) ein Werktag erreicht. -/
theorem werktag_binnen_neun_tagen (o : Ort) (z : Nat) :
    ∃ k, k < 9 ∧ istWerktag o (z + k) = true := by
  have hd : wochentagNr (z + (8 - wochentagNr z) % 7) = 1 := by
    simp only [wochentagNr]; omega
  have hk : (8 - wochentagNr z) % 7 < 7 := Nat.mod_lt _ (by decide)
  rcases dienstag_bis_donnerstag o _ hd with h | h | h
  · exact ⟨_, by omega, h⟩
  · exact ⟨(8 - wochentagNr z) % 7 + 1, by omega, by rw [← Nat.add_assoc]; exact h⟩
  · exact ⟨(8 - wochentagNr z) % 7 + 2, by omega, by rw [← Nat.add_assoc]; exact h⟩

end LeanRecht.Fristen
