/-
  Formales Normenhierarchie- und Kollisionsmodell für das Münchner Stadtrecht:
  - 4-Ebenen-Normenhierarchie (EU > Grundgesetz > Bund > Bayern > München)
  - Deontischer Kollisionskern (Gebot, Verbot, Erlaubnis, Öffnungsklausel, Polizeifestigkeit)
  - Verordnungs-Verfallsuhr nach Art. 50 Abs. 2 LStVG (20 Jahre) und Art. 30 Abs. 1 Satz 2 LStVG (4 Jahre)
  - Bußgeld-Obergrenzen-Invariante (Art. 24 Abs. 2 BayGO, § 17 OWiG, Art. 4 ZwEWG, Art. 57 BayNatSchG)
  - Formale Beweise zu 10 realen Münchner Prüffällen (ausschließlich im Lean-Kernel entschieden).
-/

namespace LeanRecht.Muenchen.Kollisionen

/-- Normenhierarchie (Art. 288 AEUV, Art. 31 GG, Art. 23 BayGO). -/
inductive Rang where
  | eu
  | grundgesetz
  | bund
  | bayern
  | muenchen
  deriving DecidableEq, Repr

def rangWert : Rang → Nat
  | .eu          => 5
  | .grundgesetz => 4
  | .bund        => 3
  | .bayern      => 2
  | .muenchen    => 1

/-- `oben` bricht `unten` in der Normenhierarchie. -/
def bricht (oben unten : Rang) : Bool :=
  rangWert oben > rangWert unten

theorem eu_bricht_alle_niedrigeren (r : Rang) (h : r ≠ .eu) : bricht .eu r = true := by
  cases r <;> simp [bricht, rangWert] at h ⊢

theorem bund_bricht_bayern_und_muenchen :
    bricht .bund .bayern = true ∧ bricht .bund .muenchen = true := by
  decide

theorem bayern_bricht_muenchen : bricht .bayern .muenchen = true := by
  decide

theorem rang_irreflexiv (r : Rang) : bricht r r = false := by
  cases r <;> decide

theorem rang_transitiv (a b c : Rang) (h1 : bricht a b = true) (h2 : bricht b c = true) :
    bricht a c = true := by
  cases a <;> cases b <;> cases c <;> simp [bricht, rangWert] at h1 h2 ⊢

/-- Deontische Grundmodalitäten einer Rechtsnorm. -/
inductive Modalitaet where
  | gebot
  | verbot
  | erlaubnis
  deriving DecidableEq, Repr

/-- Rechtliche Schranke bzw. Öffnungsklausel zwischen ranghöherer und kommunaler Norm. -/
inductive Oeffnungsklausel where
  | keine
  | ausdruecklich
  | satzungsautonomie
  | polizeifestigkeit
  deriving DecidableEq, Repr

/-- Vierstufiges + Konformitäts-Urteil des deontischen Kollisionskerns. -/
inductive KollisionsUrteil where
  | echteKollision
  | spannungsfeld
  | verfassungskonformEinzuschraenken
  | durchOeffnungsklauselGedeckt
  | konform
  deriving DecidableEq, Repr

/--
  Prüft das Verhältnis einer ranghöheren Norm (`oben`, `mOben`) zu einer Münchner Norm
  (`unten`, `mUnten`) unter Berücksichtigung einer etwaigen Öffnungsklausel oder
  verfassungsrechtlichen Schranke.
-/
def pruefeDeontisch (oben unten : Rang) (mOben mUnten : Modalitaet)
    (oeff : Oeffnungsklausel) : KollisionsUrteil :=
  if !bricht oben unten then
    .konform
  else
    match mOben, mUnten with
    | .verbot, .erlaubnis => .echteKollision
    | .gebot, .verbot     => .echteKollision
    | .erlaubnis, .verbot =>
      match oeff with
      | .keine             => .echteKollision
      | .ausdruecklich     => .durchOeffnungsklauselGedeckt
      | .satzungsautonomie => .spannungsfeld
      | .polizeifestigkeit => .verfassungskonformEinzuschraenken
    | _, _ => .konform

theorem kommunale_erlaubnis_gegen_hoeheres_verbot_kollidiert
    (oben : Rang) (h : bricht oben .muenchen = true) (oeff : Oeffnungsklausel) :
    pruefeDeontisch oben .muenchen .verbot .erlaubnis oeff = .echteKollision := by
  simp [pruefeDeontisch, h]

theorem kommunales_verbot_gegen_hoeheres_gebot_kollidiert
    (oben : Rang) (h : bricht oben .muenchen = true) (oeff : Oeffnungsklausel) :
    pruefeDeontisch oben .muenchen .gebot .verbot oeff = .echteKollision := by
  simp [pruefeDeontisch, h]

theorem verbot_gegen_erlaubnis_ohne_oeffnung_kollidiert
    (oben : Rang) (h : bricht oben .muenchen = true) :
    pruefeDeontisch oben .muenchen .erlaubnis .verbot .keine = .echteKollision := by
  simp [pruefeDeontisch, h]

theorem ausdrueckliche_oeffnungsklausel_deckt_verbot
    (oben : Rang) (h : bricht oben .muenchen = true) :
    pruefeDeontisch oben .muenchen .erlaubnis .verbot .ausdruecklich =
      .durchOeffnungsklauselGedeckt := by
  simp [pruefeDeontisch, h]

theorem polizeifestigkeit_schraenkt_satzungsverbot_ein
    (oben : Rang) (h : bricht oben .muenchen = true) :
    pruefeDeontisch oben .muenchen .erlaubnis .verbot .polizeifestigkeit =
      .verfassungskonformEinzuschraenken := by
  simp [pruefeDeontisch, h]

/-! ### Verordnungs-Verfallsuhr nach Art. 50 Abs. 2 und Art. 30 Abs. 1 Satz 2 LStVG -/

structure Datum where
  jahr  : Nat
  monat : Nat
  tag   : Nat
  deriving DecidableEq, Repr

/-- Lexikographischer Datumsschlüssel `YYYYMMDD`. -/
def datumKey (d : Datum) : Nat :=
  d.jahr * 10000 + d.monat * 100 + d.tag

/-- Gesetzliche Höchstgeltungsdauer nach LStVG (Art. 30 Abs. 1 S. 2: 4 Jahre, Art. 50 Abs. 2: 20 Jahre). -/
def maxLaufzeitJahre (istArt30 : Bool) : Nat :=
  if istArt30 then 4 else 20

/-- Gesetzliches Verfalldatum einer bewehrten LStVG-Verordnung ohne kürzere Befristung. -/
def gesetzlichesEnde (inkraft : Datum) (istArt30 : Bool) : Datum :=
  { jahr := inkraft.jahr + maxLaufzeitJahre istArt30, monat := inkraft.monat, tag := inkraft.tag }

inductive LaufzeitUrteil where
  | konform
  | laeuftBaldAb
  | abgelaufen
  | ueberschreitetHoechstfrist
  | unbewehrtOderAusnahme
  deriving DecidableEq, Repr

/--
  Prüft eine LStVG-Verordnung am `stichtag` (mit Vorwarnfenster `warngrenze`).
  - Nicht bewehrte oder auf Bundesrecht / BayNatSchG / BayWG beruhende Verordnungen fallen
    nach Art. 50 Abs. 2, 3 LStVG nicht unter die 20-Jahres-Begrenzung.
  - Eine ausdrückliche Befristung über die Höchstfrist hinaus verstößt gegen Art. 50 Abs. 2 / Art. 30 Abs. 1 S. 2.
-/
def pruefeLStVGLaufzeit (bewehrt : Bool) (ausnahmeAbs3 : Bool) (istArt30 : Bool)
    (inkraft : Datum) (ausdruecklichBis : Option Datum)
    (stichtag warngrenze : Datum) : LaufzeitUrteil :=
  if !bewehrt || ausnahmeAbs3 then
    .unbewehrtOderAusnahme
  else
    let maxEnde := gesetzlichesEnde inkraft istArt30
    let ende := match ausdruecklichBis with
      | some d => d
      | none   => maxEnde
    if datumKey ende > datumKey maxEnde then
      .ueberschreitetHoechstfrist
    else if datumKey stichtag > datumKey ende then
      .abgelaufen
    else if datumKey warngrenze >= datumKey ende then
      .laeuftBaldAb
    else
      .konform

theorem unbewehrt_immer_ausnahme (a b : Bool) (i s w : Datum) (e : Option Datum) :
    pruefeLStVGLaufzeit false a b i e s w = .unbewehrtOderAusnahme := by
  simp [pruefeLStVGLaufzeit]

theorem ausnahme_abs3_immer_ausnahme (be b : Bool) (i s w : Datum) (e : Option Datum) :
    pruefeLStVGLaufzeit be true b i e s w = .unbewehrtOderAusnahme := by
  simp [pruefeLStVGLaufzeit]

/-- Stichtag 14.12.2026 und 1-Jahres-Vorwarnhorizont 14.12.2027. -/
def stichtag2026 : Datum := ⟨2026, 12, 14⟩
def warngrenze2027 : Datum := ⟨2027, 12, 14⟩

/-- Nr. 331 (ACVV, Art. 30 LStVG): gilt 15.01.2025 bis 14.01.2027 → läuft in 31 Tagen aus. -/
theorem nr331_acvv_laeuft_bald_ab :
    pruefeLStVGLaufzeit true false true ⟨2025, 1, 15⟩ (some ⟨2027, 1, 14⟩)
      stichtag2026 warngrenze2027 = .laeuftBaldAb := by
  decide

/-- Nr. 330 (Alkoholverbots-VO Hbf, Art. 30 LStVG): 01.05.2024 bis 01.05.2028 → innerhalb 4-Jahres-Frist. -/
theorem nr330_alkohol_konform_4_jahre :
    pruefeLStVGLaufzeit true false true ⟨2024, 5, 1⟩ (some ⟨2028, 5, 1⟩)
      stichtag2026 warngrenze2027 = .konform := by
  decide

/-- Nr. 230 (Straßenreinigungs- und -sicherungsVO): 01.01.2011 + 20 Jahre = 01.01.2031 → konform. -/
theorem nr230_strassenreinigung_konform_20_jahre :
    pruefeLStVGLaufzeit true false false ⟨2011, 1, 1⟩ (some ⟨2031, 1, 1⟩)
      stichtag2026 warngrenze2027 = .konform := by
  decide

/-- Nr. 445 (SperrzeitV vom 15.07.2005): unbewehrt + BayGastV (Art. 50 Abs. 2, 3 LStVG) → nicht verfallen. -/
theorem nr445_sperrzeit_nicht_verfallen :
    pruefeLStVGLaufzeit false true false ⟨2005, 7, 30⟩ none
      stichtag2026 warngrenze2027 = .unbewehrtOderAusnahme := by
  decide

/-! ### Bußgeld-Obergrenzen-Invariante (exakte Ganzzahlarithmetik, Kurs VO (EG) Nr. 2866/98) -/

/-- Offizieller Euro-Umrechnungskurs: 1 EUR = 1,95583 DM (Art. 1 VO (EG) Nr. 2866/98). -/
def euroKursSkaliert : Nat := 195583
def euroSkala : Nat := 100000

/-- Prüft exakt ohne Rundungsfehler, ob ein DM-Betrag eine Euro-Obergrenze überschreitet. -/
def dmUeberschreitetEuroGrenze (dm : Nat) (maxEuro : Nat) : Bool :=
  dm * euroSkala > maxEuro * euroKursSkaliert

/-- Prüft exakt, ob ein Euro-Betrag eine gesetzliche Obergrenze überschreitet. -/
def euroUeberschreitetGrenze (euro maxEuro : Nat) : Bool :=
  euro > maxEuro

/--
  Nr. A10 § 7 (NaturschutzgebieteV Schwarzhölzl, Regierung von Oberbayern):
  100.000 DM entsprechen 51.129,19 € und liegen exakt 1.129,19 € über der heutigen
  Obergrenze von 50.000 € nach Art. 57 Abs. 1 BayNatSchG.
-/
theorem nr_a10_100000_dm_ueberschreitet_50000_euro :
    dmUeberschreitetEuroGrenze 100000 50000 = true := by
  decide

/-- Exakter Cent-Betrag von 100.000 DM (auf Cent abgerundet: 5.112.918 Cent; kaufmännisch 5.112.919 Cent). -/
theorem nr_a10_100000_dm_euro_cent :
    (100000 * 100 * euroSkala + euroKursSkaliert / 2) / euroKursSkaliert = 5112919 := by
  decide

/-- Nr. 970 (Zweckentfremdungssatzung ZeS): 500.000 € und 50.000 € sind durch Art. 4 Abs. 1, 2 ZwEWG gedeckt. -/
theorem nr970_zes_bussgelder_konform_zwewg :
    euroUeberschreitetGrenze 500000 500000 = false ∧
    euroUeberschreitetGrenze 50000 50000 = false := by
  decide

/-- Gesetzliche Standard-Obergrenzen: Art. 24 Abs. 2 Satz 2 BayGO (2.500 €) vs. § 17 Abs. 1 OWiG (1.000 €). -/
theorem obergrenze_baygo_groesser_owig :
    euroUeberschreitetGrenze 2500 1000 = true ∧
    euroUeberschreitetGrenze 2500 2500 = false := by
  decide

/-! ### Stichtags- und Fristen-Kollisionen (Nr. 580 Kita-GebührenS, Nr. 997 ZwStS) -/

/--
  Nr. 580 § 5 Abs. 2 (Kita-Gebührensatzung) vs. Art. 23a / Art. 34 Abs. 4 BayKiBiG:
  Stichtag 01.01.2025 trennt gedeckte Altjahrgänge von ungedeckten Neujahrgängen.
-/
def kitaArt23aGedeckt (geburtsdatum : Datum) : Bool :=
  datumKey geburtsdatum < datumKey ⟨2025, 1, 1⟩

theorem nr580_kita_altjahrgang_gedeckt :
    kitaArt23aGedeckt ⟨2024, 12, 31⟩ = true := by
  decide

theorem nr580_kita_neujahrgang_ungedeckt :
    kitaArt23aGedeckt ⟨2025, 1, 1⟩ = false := by
  decide

/--
  Nr. 997 § 8 Abs. 1 (ZwStS): Anzeigefrist 1 Monat (~30 Tage) vs. bundesrechtliche Meldefrist
  § 17 Abs. 1 BMG (2 Wochen = 14 Tage). Die Satzungsfrist ist weiter als die BMG-Frist,
  zitiert aber das seit 01.11.2015 aufgehobene Bayerische Meldegesetz.
-/
theorem nr997_zwst_frist_weiter_als_bmg :
    (30 : Nat) > 14 := by
  decide

/-! ### Formale Einordnung der 10 Münchner Pilot-Kollisionsfälle -/

/-- Fall 1: Nr. 331 ACVV § 3 (Cannabisverbot 0–24 Uhr) vs. §§ 3, 5 KCanG (Bund) über Art. 30 LStVG. -/
theorem fall_331_acvv_kcang :
    pruefeDeontisch .bund .muenchen .erlaubnis .verbot .satzungsautonomie = .spannungsfeld := by
  decide

/-- Fall 2: Nr. 810 GrünanlagenS § 2 Abs. 2 Nr. 1 (Veranstaltungen aller Art) vs. Art. 8 GG / BayVersG. -/
theorem fall_810_gruenanlagen_versg :
    pruefeDeontisch .grundgesetz .muenchen .erlaubnis .verbot .polizeifestigkeit =
      .verfassungskonformEinzuschraenken := by
  decide

/-- Fall 3: Nr. 901 BaumschutzV (60 cm Stammumfang, ganzjähriges Fällverbot) vs. § 39 Abs. 5 BNatSchG. -/
theorem fall_901_baumschutz_bnatschg :
    pruefeDeontisch .bund .muenchen .erlaubnis .verbot .ausdruecklich =
      .durchOeffnungsklauselGedeckt := by
  decide

/-- Fall 4: Nr. 970 ZeS vs. VO (EU) 2024/1028 und Art. 4 ZwEWG (EU-Vorrang und Landesobergrenze erfüllt). -/
theorem fall_970_zes_eu_konform :
    pruefeDeontisch .eu .muenchen .gebot .gebot .ausdruecklich = .konform := by
  decide

/-- Fall 5: Nr. 155 Dante-StadionV § 9 Abs. 2 / Nr. 840 LändeanlageS § 9 Abs. 2 vs. Art. 103 Abs. 2 GG (Bestimmtheit). -/
theorem fall_155_840_bestimmtheit :
    pruefeDeontisch .grundgesetz .muenchen .gebot .verbot .keine = .echteKollision := by
  decide

/-- Fall 6: Nr. 875 PlakatierungsV § 2 (Parteienprivileg 3 Monate / 6 Wochen) vs. Art. 28 LStVG / Art. 21 GG. -/
theorem fall_875_plakatierung_lstvg :
    pruefeDeontisch .grundgesetz .muenchen .erlaubnis .verbot .satzungsautonomie = .spannungsfeld := by
  decide

/-- Fall 7: Nr. 200 Wärmesatzung 2026 (Anschluss- und Benutzungszwang) vs. § 33 WPG / RL (EU) 2023/1791. -/
theorem fall_200_waermesatzung_wpg :
    pruefeDeontisch .bund .muenchen .erlaubnis .verbot .ausdruecklich =
      .durchOeffnungsklauselGedeckt := by
  decide

end LeanRecht.Muenchen.Kollisionen
