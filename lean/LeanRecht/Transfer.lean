/-!
# LeanRecht.Transfer — Transferentzugsraten 2026

Formalisierung des Zusammenwirkens von Einkommensteuer, Solidaritätszuschlag, Sozialversicherung,
Grundsicherungsgeld (SGB II), Wohngeld (WoGG), Kinderzuschlag (§ 6a BKGG) und Kindergeld im
Rechtsstand 2026 — in exakter Ganzzahlarithmetik (Cent bzw. skalierte Festkommazahlen, kein
Gleitkomma, abschneidende Subtraktion von `Nat`).

Das Modul ist bewusst eigenständig (keine Importe), damit
`lake env lean LeanRecht/Transfer.lean` es ohne vorgebaute Abhängigkeiten vollständig prüft.
Die Gliederung entspricht den geplanten Teilmodulen:

* **Gesetz2026** — `Rechtsstand` / `rechtsstand2026`: alle Rechtsparameter, wörtlich aus der
  GII-XML (Textstellen, SHA-256 und Byte-Spannen prüft `transfer-export`, siehe
  `results/transfer_2026.json`). `AnnahmeParameter` / `annahmen2026`: Größen außerhalb des
  GII-Korpus mit Quelle. `HaushaltsAnnahme` / `haushaltA`, `haushaltB`, `haushaltC`.
* **System2026** — `rechne`: Haushaltsrechnung (SV mit Übergangsbereich nach § 20 Abs. 2a SGB IV
  und § 2 Abs. 2 BVV, Steuer, § 11b SGB II, Wohngeld, Kinderzuschlag mit DA-KiZ-Wohnkostenanteil
  und Euro-Rundung nach § 11 Abs. 2 BKGG, Vorrangprüfung nach § 12a SGB II). Dazu
  `kinderzuschlag_volle_euro`, `kiz_rundung_50_cent`, `kizWohnanteil_tabelle_emb12`,
  `uebergangsbereich_2026` (Faktor F, BE nach Satz 1 und 6) und `pv_uebergangsbereich_1500`
  (Kinderlosenzuschlag auf die BE nach Satz 1).
* **Tarif2026** (Theoremgruppe A) — § 32a EStG: `estTarif_schritt` (je Euro zvE steigt die Steuer
  um 0 oder 1 Euro), `estTarif_monoton`, `estTarif_lipschitz`, `estTarif_an_den_grenzen`,
  `estTarif_anschluss` (Anschluss der Zonenformeln an allen vier Grenzen).
* **Fallen** (Theoremgruppe B) — `IstFalle`, `MonotonAuf`, `Befund`, `FallenVollstaendig` und je
  Falle `falle_X`, `falle_X_ursache`, `falle_X_gegenprobe`; dazu der allgemeine Satz
  `regimewechsel_ohne_sofortzuschlag`.

Bit-für-Bit-Gleichheit mit Rust: `gitter_pruefsumme_A/B/C` hier, vollständige Tabellen mit
Kernel-Beweis in `LeanRecht.Transfer.Gitter2026`, Vergleich in `crates/leanrecht-transfer`.

Alle Beweise laufen mit `decide +kernel`, `omega` und `simp`; die Axiomprüfung am Dateiende
schlägt fehl, sobald ein Theorem von etwas anderem als `propext`, `Classical.choice` oder
`Quot.sound` abhängt.
-/

namespace LeanRecht.Transfer

/-! ## Hilfsfunktionen -/

/-- Kaufmännische Rundung von `a / d` (ab ,5 aufrunden), z. B. § 121 Abs. 2 SGB VI,
Anlage 3 Nr. 3 WoGG. -/
def rdiv (a d : Nat) : Nat := (2 * a + d) / (2 * d)

/-- Tabellenzugriff (0-basiert). -/
def nth (l : List Nat) (i : Nat) : Nat := l.getD i 0

def b2n (b : Bool) : Nat := if b then 1 else 0

/-! ## Rechtsstand 2026 -/

/-- Rechtsparameter. Beträge in Cent, Sätze in Basispunkten (1/100 %), soweit nicht anders
vermerkt; die Tarifkoeffizienten sind ganzzahlig skaliert. -/
structure Rechtsstand where
  /-- § 32a Abs. 1 S. 2 Nr. 1 EStG: Grundfreibetrag (Euro). -/
  gfb : Nat
  zone2Bis : Nat
  zone3Bis : Nat
  zone4Bis : Nat
  /-- 914,51 · 100 -/
  z2Quad : Nat
  /-- 1 400 · 10⁶ -/
  z2Lin : Nat
  /-- 173,10 · 100 -/
  z3Quad : Nat
  /-- 2 397 · 10⁶ -/
  z3Lin : Nat
  /-- 1 034,87 · 10¹⁰ -/
  z3Konst : Nat
  z4Satz : Nat
  /-- 11 135,63 · 100 -/
  z4Abzug : Nat
  z5Satz : Nat
  /-- 19 470,38 · 100 -/
  z5Abzug : Nat
  /-- § 9a S. 1 Nr. 1 Buchst. a EStG (Euro). -/
  anPauschbetrag : Nat
  /-- § 10c EStG (Euro). -/
  sonderausgabenPausch : Nat
  /-- § 10 Abs. 4 S. 2 EStG (Euro). -/
  vorsorgeHoechstAn : Nat
  /-- § 10 Abs. 1 Nr. 3 Buchst. a S. 4 EStG (Prozent). -/
  kvKrankengeldAbschlagProzent : Nat
  /-- § 24b Abs. 2 EStG (Euro). -/
  entlastungsbetragAe : Nat
  entlastungsbetragWeiteresKind : Nat
  /-- § 32 Abs. 6 S. 1 EStG (Euro). -/
  kinderfreibetrag : Nat
  beaFreibetrag : Nat
  /-- § 66 Abs. 1 EStG, § 6 Abs. 1 BKGG (Euro). -/
  kindergeld : Nat
  /-- § 3 Abs. 3 SolZG (Euro). -/
  soliFreigrenzeEinzel : Nat
  soliFreigrenzeZusammen : Nat
  /-- § 4 SolZG (Promille). -/
  soliSatzPromille : Nat
  soliMilderungPromille : Nat
  /-- § 1 Nr. 1 MiLoV5 (Cent je Zeitstunde). -/
  mindestlohnCent : Nat
  /-- § 20 Abs. 2 SGB IV. -/
  uebergangObergrenze : Nat
  /-- Beitragssätze (Basispunkte): RVBeitrSBek 2026, § 341 SGB III, § 241 SGB V, § 1 PBAV 2025. -/
  rvSatz : Nat
  avSatz : Nat
  kvSatz : Nat
  pvSatz : Nat
  /-- § 55 Abs. 3 SGB XI. -/
  pvZuschlagKinderlos : Nat
  pvAbschlagJeKind : Nat
  /-- § 168 Abs. 1 Nr. 1b SGB VI. -/
  minijobAgRvSatz : Nat
  /-- § 163 Abs. 8 SGB VI. -/
  minijobRvMindest : Nat
  /-- § 2 Abs. 2 SVBezGrV 2026 i. V. m. § 55 Abs. 2 SGB XI; § 4 Abs. 1 SVBezGrV 2026. -/
  bbgKvMonat : Nat
  bbgRvMonat : Nat
  /-- § 2 RBSFV 2026: Regelbedarfsstufen 1 bis 6. -/
  regelbedarfsstufe : List Nat
  /-- § 21 Abs. 3 SGB II (Prozent). -/
  mehrbedarfAe36 : Nat
  mehrbedarfAeJeKind : Nat
  mehrbedarfAeMax : Nat
  /-- § 11b Abs. 2 und 3 SGB II. -/
  grundabsetzbetrag : Nat
  fbStufe1Bis : Nat
  fbStufe2Bis : Nat
  fbStufe3Bis : Nat
  fbStufe3BisMitKind : Nat
  /-- § 72 Abs. 1 SGB II. -/
  sofortzuschlag : Nat
  /-- § 6a Abs. 1 Nr. 2, Abs. 6 S. 3 BKGG. -/
  kizMindestAe : Nat
  kizMindestPaar : Nat
  kizMinderungProzent : Nat
  /-- Anlage 1 WoGG (Zeilen: 1 bis 5 Haushaltsmitglieder, Spalten: Mietenstufe I bis VII). -/
  woggHoechst : List (List Nat)
  woggHoechstMehr : List Nat
  /-- § 12 Abs. 6 WoGG. -/
  woggHeiz : List Nat
  woggHeizMehr : Nat
  /-- § 12 Abs. 7 WoGG. -/
  woggKlima : List Nat
  woggKlimaMehr : Nat
  /-- Anlage 2 WoGG, Werte · 10¹⁰. -/
  woggA : List Nat
  woggB : List Nat
  woggC : List Nat
  /-- Anlage 3 Nr. 1 WoGG (Euro). -/
  woggMMin : List Nat
  woggYMin : List Nat
  /-- § 16 WoGG (Prozent je Abzugsgrund). -/
  woggAbzugProzent : Nat
  /-- § 17 Nr. 3 WoGG (Cent/Jahr). -/
  woggFbAlleinerziehend : Nat
  /-- § 21 Nr. 1 WoGG. -/
  woggMindestbetrag : Nat

/-- Rechtsstand 2026, Wert für Wert aus der GII-XML (estg, sgb_2, sgb_4, sgb_5, sgb_6, sgb_11,
sgb_3, wogg, bkgg_1996, solzg_1995, milov5, rbsfv_2026, svbezgrv_2026, rvbeitrsbek_2026,
pbav_2025). -/
def rechtsstand2026 : Rechtsstand where
  gfb := 12348
  zone2Bis := 17799
  zone3Bis := 69878
  zone4Bis := 277825
  z2Quad := 91451
  z2Lin := 1400000000
  z3Quad := 17310
  z3Lin := 2397000000
  z3Konst := 10348700000000
  z4Satz := 42
  z4Abzug := 1113563
  z5Satz := 45
  z5Abzug := 1947038
  anPauschbetrag := 1230
  sonderausgabenPausch := 36
  vorsorgeHoechstAn := 1900
  kvKrankengeldAbschlagProzent := 4
  entlastungsbetragAe := 4260
  entlastungsbetragWeiteresKind := 240
  kinderfreibetrag := 3414
  beaFreibetrag := 1464
  kindergeld := 259
  soliFreigrenzeEinzel := 20350
  soliFreigrenzeZusammen := 40700
  soliSatzPromille := 55
  soliMilderungPromille := 119
  mindestlohnCent := 1390
  uebergangObergrenze := 200000
  rvSatz := 1860
  avSatz := 260
  kvSatz := 1460
  pvSatz := 360
  pvZuschlagKinderlos := 60
  pvAbschlagJeKind := 25
  minijobAgRvSatz := 1500
  minijobRvMindest := 17500
  bbgKvMonat := 581250
  bbgRvMonat := 845000
  regelbedarfsstufe := [56300, 50600, 45100, 47100, 39000, 35700]
  mehrbedarfAe36 := 36
  mehrbedarfAeJeKind := 12
  mehrbedarfAeMax := 60
  grundabsetzbetrag := 10000
  fbStufe1Bis := 52000
  fbStufe2Bis := 100000
  fbStufe3Bis := 120000
  fbStufe3BisMitKind := 150000
  sofortzuschlag := 2500
  kizMindestAe := 60000
  kizMindestPaar := 90000
  kizMinderungProzent := 45
  woggHoechst :=
    [[36100, 40800, 45600, 51100, 56200, 61500, 67700],
     [43700, 49300, 55100, 61900, 68000, 74500, 82000],
     [52100, 58700, 65700, 73700, 80900, 88700, 97500],
     [60800, 68600, 76600, 85800, 94600, 103500, 113900],
     [69400, 78200, 87500, 98200, 108000, 118300, 130200]]
  woggHoechstMehr := [8200, 9400, 10600, 11900, 12900, 14900, 16300]
  woggHeiz := [11040, 14260, 17020, 19780, 22540]
  woggHeizMehr := 2760
  woggKlima := [1920, 2480, 2960, 3440, 3920]
  woggKlimaMehr := 480
  woggA := [400000000, 300000000, 200000000, 100000000, 0]
  woggB := [4797000, 3571000, 2917000, 2163000, 1907000]
  woggC := [408000, 304000, 245000, 176000, 172000]
  woggMMin := [5400, 6700, 7900, 9200, 10300]
  woggYMin := [39600, 67900, 90600, 113200, 135800]
  woggAbzugProzent := 10
  woggFbAlleinerziehend := 132000
  woggMindestbetrag := 1000

/-- Größen außerhalb des GII-Korpus — ausdrücklich keine Gesetzeszitate aus der XML. -/
structure AnnahmeParameter where
  /-- Durchschnittlicher Zusatzbeitragssatz 2026 nach § 242a Abs. 2 SGB V (BAnz AT 10.11.2025 B7),
  Basispunkte; Annahme: die Kasse erhebt genau diesen Satz. -/
  zusatzbeitrag : Nat
  /-- Höchstbetrag Kinderzuschlag 2026 je Kind nach § 6a Abs. 2 BKGG (Cent), Familienkasse. -/
  kizHoechstbetrag : Nat
  /-- Wohnkosten 2020 (Bruttokaltmiete + Heizkosten, Euro/Jahr), 12. Existenzminimumbericht,
  BT-Drs. 19/5400, Übersicht 4 — von § 6a Abs. 5 S. 4 BKGG ausdrücklich in Bezug genommen. -/
  emb12Alleinstehend : Nat
  emb12Ehepaar : Nat
  emb12Kind : Nat
  /-- Wohnkostenanteil der Eltern in ganzen Prozent bei 1 bis 5 Kindern: Tabelle der Familienkasse
  (DA-KiZ / § 6a Abs. 5 S. 4 BKGG), Alleinstehende/Alleinerziehende und Elternpaare. Die Tabelle ist
  das auf ganze Prozent gerundete Verhältnis des 12. Berichts (`kizWohnanteil_tabelle_emb12`). -/
  kizWohnanteilProzentAllein : List Nat
  kizWohnanteilProzentPaar : List Nat

def annahmen2026 : AnnahmeParameter where
  zusatzbeitrag := 290
  kizHoechstbetrag := 29700
  emb12Alleinstehend := 3552 + 660
  emb12Ehepaar := 5328 + 852
  emb12Kind := 1068 + 180
  kizWohnanteilProzentAllein := [77, 63, 53, 46, 40]
  kizWohnanteilProzentPaar := [83, 71, 62, 55, 50]

/-- Haushaltsszenario: tatsächliche Verhältnisse, keine Rechtsparameter. -/
structure HaushaltsAnnahme where
  /-- 1 = alleinstehend/alleinerziehend, 2 = Ehepaar (ein Verdiener, Zusammenveranlagung,
  Partner familienversichert). -/
  erwachsene : Nat
  /-- Alter der Kinder (vollendete Jahre; unter 18, ohne eigenes Einkommen, kein Unterhalt/UVG). -/
  kinderAlter : List Nat
  /-- Bruttokaltmiete und Heizkosten (Cent/Monat), nach § 22 SGB II angemessen. -/
  bruttokaltmiete : Nat
  heizkosten : Nat
  /-- Mietenstufe I bis VII als 1 bis 7 (§ 12 WoGG). -/
  mietenstufe : Nat
  /-- Verdoppelte Freibeträge nach § 32 Abs. 6 S. 3 Nr. 1 EStG (anderer Elternteil nicht
  unbeschränkt steuerpflichtig). -/
  freibetraegeVerdoppelt : Bool

def HaushaltsAnnahme.kinder (h : HaushaltsAnnahme) : Nat := h.kinderAlter.length
def HaushaltsAnnahme.alleinerziehend (h : HaushaltsAnnahme) : Bool :=
  h.erwachsene == 1 && 0 < h.kinder
def HaushaltsAnnahme.mitglieder (h : HaushaltsAnnahme) : Nat := h.erwachsene + h.kinder

/-- Haushalt A: alleinerziehend, ein Kind (4 Jahre), Mietenstufe IV, 650 € + 90 €.
Wohnkostenanteil der Mutter/des Vaters beim Kinderzuschlag: 77 % von 740 € = 569,80 €
(DA-KiZ / § 6a Abs. 5 S. 4 BKGG, `annahmen2026.kizWohnanteilProzentAllein`). -/
def haushaltA : HaushaltsAnnahme where
  erwachsene := 1
  kinderAlter := [4]
  bruttokaltmiete := 65000
  heizkosten := 9000
  mietenstufe := 4
  freibetraegeVerdoppelt := true

/-- Haushalt B: Ehepaar, Alleinverdiener, zwei Kinder (4 und 8 Jahre), Mietenstufe IV,
850 € + 130 €. Wohnkostenanteil der Eltern beim Kinderzuschlag: 71 % von 980 € = 695,80 €
(DA-KiZ / § 6a Abs. 5 S. 4 BKGG). -/
def haushaltB : HaushaltsAnnahme where
  erwachsene := 2
  kinderAlter := [4, 8]
  bruttokaltmiete := 85000
  heizkosten := 13000
  mietenstufe := 4
  freibetraegeVerdoppelt := false

/-- Haushalt C: alleinstehend, kinderlos (30 Jahre), Mietenstufe IV, 480 € + 70 €. -/
def haushaltC : HaushaltsAnnahme where
  erwachsene := 1
  kinderAlter := []
  bruttokaltmiete := 48000
  heizkosten := 7000
  mietenstufe := 4
  freibetraegeVerdoppelt := false

/-! ## Einkommensteuer (§ 32a EStG) -/

/-- Tarifliche Einkommensteuer (Euro) für ein auf volle Euro abgerundetes zvE `x`;
Ergebnis auf volle Euro abgerundet (§ 32a Abs. 1 S. 6 EStG). -/
def estTarif (R : Rechtsstand) (x : Nat) : Nat :=
  if x ≤ R.gfb then 0
  else if x ≤ R.zone2Bis then
    (R.z2Quad * (x - R.gfb) + R.z2Lin) * (x - R.gfb) / 10000000000
  else if x ≤ R.zone3Bis then
    ((R.z3Quad * (x - R.zone2Bis) + R.z3Lin) * (x - R.zone2Bis) + R.z3Konst) / 10000000000
  else if x ≤ R.zone4Bis then (R.z4Satz * x - R.z4Abzug) / 100
  else (R.z5Satz * x - R.z5Abzug) / 100

/-- Splitting-Verfahren (§ 32a Abs. 5 EStG). -/
def estSplitting (R : Rechtsstand) (x : Nat) : Nat := 2 * estTarif R (x / 2)

/-! ## Sozialversicherung (Arbeitnehmeranteile) -/

structure Sv where
  kv : Nat
  pv : Nat
  rv : Nat
  av : Nat
  deriving Repr, DecidableEq

def Sv.summe (s : Sv) : Nat := s.kv + s.pv + s.rv + s.av

/-- § 8 Abs. 1a SGB IV: Mindestlohn · 130 / 3, auf volle Euro aufgerundet (Cent). -/
def geringfuegigkeitsgrenze (R : Rechtsstand) : Nat := (R.mindestlohnCent * 130 + 299) / 300 * 100

/-- Beitragszuschlag für Kinderlose (Basispunkte), § 55 Abs. 3 S. 1 SGB XI. -/
def pvZuschlag (R : Rechtsstand) (h : HaushaltsAnnahme) : Nat :=
  if h.kinder = 0 then R.pvZuschlagKinderlos else 0

/-- Beitragsabschläge vom zweiten bis zum fünften Kind (Basispunkte), § 55 Abs. 3 S. 4 SGB XI. -/
def pvAbschlag (R : Rechtsstand) (h : HaushaltsAnnahme) : Nat :=
  R.pvAbschlagJeKind * (min h.kinder 5 - 1)

/-- PV-Arbeitnehmersatz (Basispunkte), § 55 Abs. 3, § 58 Abs. 1 SGB XI. -/
def pvSatzAn (R : Rechtsstand) (h : HaushaltsAnnahme) : Nat :=
  R.pvSatz / 2 + pvZuschlag R h - pvAbschlag R h

/-- Gesamtsozialversicherungsbeitragssatz (§ 20 Abs. 2a S. 3 SGB IV), Basispunkte. -/
def gesamtSvSatz (R : Rechtsstand) (P : AnnahmeParameter) : Nat :=
  R.rvSatz + R.pvSatz + R.avSatz + R.kvSatz + P.zusatzbeitrag

/-- Faktor F (§ 20 Abs. 2a S. 2 SGB IV) in 1/10 000: 28 % durch den
Gesamtsozialversicherungsbeitragssatz, auf vier Stellen gerundet. -/
def faktorF (R : Rechtsstand) (P : AnnahmeParameter) : Nat := rdiv (2800 * 10000) (gesamtSvSatz R P)

/-- § 20 Abs. 2a S. 6 SGB IV: BE = 2000/(2000 − G) · (AE − G), Cent. -/
def beSatz6 (R : Rechtsstand) (ae : Nat) : Nat :=
  rdiv (R.uebergangObergrenze * (ae - geringfuegigkeitsgrenze R))
    (R.uebergangObergrenze - geringfuegigkeitsgrenze R)

/-- § 20 Abs. 2a S. 1 SGB IV: BE = F·G + (2000/(2000 − G) − G/(2000 − G)·F)·(AE − G), Cent;
exakt als ein Bruch, erst am Ende auf Cent gerundet. -/
def beSatz1 (R : Rechtsstand) (P : AnnahmeParameter) (ae : Nat) : Nat :=
  let gg := geringfuegigkeitsgrenze R
  let o := R.uebergangObergrenze
  let f := faktorF R P
  rdiv (f * gg * (o - gg) + (o * 10000 - gg * f) * (ae - gg)) (10000 * (o - gg))

/-- KV-Arbeitnehmersatz: halber allgemeiner Satz und halber Zusatzbeitrag (§ 249 Abs. 1 SGB V). -/
def kvSatzAn (R : Rechtsstand) (P : AnnahmeParameter) : Nat := (R.kvSatz + P.zusatzbeitrag) / 2

def beitrag (basis satz : Nat) : Nat := rdiv (basis * satz) 10000

/-- Arbeitnehmeranteile zur Sozialversicherung für das Monatsentgelt `ae` (Cent). -/
def svBeitraege (R : Rechtsstand) (P : AnnahmeParameter) (h : HaushaltsAnnahme) (ae : Nat) : Sv :=
  let gg := geringfuegigkeitsgrenze R
  if ae = 0 then ⟨0, 0, 0, 0⟩
  else if ae ≤ gg then
    ⟨0, 0, beitrag (max ae R.minijobRvMindest) R.rvSatz - beitrag ae R.minijobAgRvSatz, 0⟩
  else if ae ≤ R.uebergangObergrenze then
    -- § 2 Abs. 2 BVV: halbe Sätze auf BE nach § 20 Abs. 2a S. 6 SGB IV (S. 3), Kinderlosenzuschlag
    -- auf die höhere BE nach S. 1 (S. 6), Kinderabschläge auf BE nach S. 6 (S. 7), je gerundet.
    let be6 := beSatz6 R ae
    let be1 := beSatz1 R P ae
    ⟨beitrag be6 (kvSatzAn R P),
      beitrag be6 (R.pvSatz / 2) + beitrag be1 (pvZuschlag R h) - beitrag be6 (pvAbschlag R h),
      beitrag be6 (R.rvSatz / 2), beitrag be6 (R.avSatz / 2)⟩
  else
    let kvb := min ae R.bbgKvMonat
    let rvb := min ae R.bbgRvMonat
    ⟨beitrag kvb (kvSatzAn R P), beitrag kvb (pvSatzAn R h), beitrag rvb (R.rvSatz / 2),
      beitrag rvb (R.avSatz / 2)⟩

/-! ## Steuern (Jahresbetrachtung) -/

structure Steuer where
  zveOhneKfb : Nat
  estOhneKfb : Nat
  estMitKfb : Nat
  freibetraegeGuenstiger : Bool
  /-- festzusetzende Einkommensteuer (Euro/Jahr) -/
  est : Nat
  /-- Solidaritätszuschlag (Cent/Jahr) -/
  soli : Nat
  /-- monatliche Steuerlast (Cent): ein Zwölftel, abgerundet -/
  monat : Nat
  deriving Repr, DecidableEq

/-- Einkommensteuer und Solidaritätszuschlag; Rechnung in 1/10 000 Euro bis zum zvE. -/
def steuer (R : Rechtsstand) (h : HaushaltsAnnahme) (ae : Nat) (sv : Sv) : Steuer :=
  let zus := h.erwachsene == 2
  let einnahmen := 12 * ae * 100
  let einkuenfte := einnahmen - min (R.anPauschbetrag * 10000) einnahmen
  let vorsorgeRv := 12 * sv.rv * 100
  let basis := 12 * (sv.kv * (100 - R.kvKrankengeldAbschlagProzent) + sv.pv * 100)
  let sonstige := 12 * sv.av * 100
  let hoechst := R.vorsorgeHoechstAn * 10000 * h.erwachsene
  let vorsorgeKvpv := if hoechst ≤ basis then basis else min (basis + sonstige) hoechst
  let pausch := R.sonderausgabenPausch * 10000 * h.erwachsene
  let entlastung :=
    if h.alleinerziehend then
      (R.entlastungsbetragAe + R.entlastungsbetragWeiteresKind * (h.kinder - 1)) * 10000
    else 0
  let zveOhne := (einkuenfte - vorsorgeRv - vorsorgeKvpv - pausch - entlastung) / 10000
  let fbJeKind :=
    if zus || h.freibetraegeVerdoppelt then 2 * (R.kinderfreibetrag + R.beaFreibetrag)
    else R.kinderfreibetrag + R.beaFreibetrag
  let zveMit := zveOhne - fbJeKind * h.kinder
  let tarif := fun x => if zus then estSplitting R x else estTarif R x
  let estOhne := tarif zveOhne
  let estMit := tarif zveMit
  let kgJahr := 12 * R.kindergeld * h.kinder
  let guenstiger := decide (kgJahr < estOhne - estMit)
  let est := if guenstiger then estMit + kgJahr else estOhne
  let freigrenze := if zus then R.soliFreigrenzeZusammen else R.soliFreigrenzeEinzel
  let soli :=
    if estMit ≤ freigrenze then 0
    else min (estMit * R.soliSatzPromille * 100 / 1000)
      ((estMit - freigrenze) * R.soliMilderungPromille * 100 / 1000)
  { zveOhneKfb := zveOhne, estOhneKfb := estOhne, estMitKfb := estMit,
    freibetraegeGuenstiger := guenstiger, est := est, soli := soli,
    monat := (est * 100 + soli) / 12 }

/-! ## Grundsicherungsgeld (SGB II) -/

/-- § 23 Nr. 1 SGB II: Regelbedarfsstufen 6, 5, 4 nach Alter. -/
def regelbedarfKind (R : Rechtsstand) (alter : Nat) : Nat :=
  if alter < 6 then nth R.regelbedarfsstufe 5
  else if alter < 14 then nth R.regelbedarfsstufe 4
  else nth R.regelbedarfsstufe 3

/-- § 21 Abs. 3 SGB II: Mehrbedarf für Alleinerziehende in Prozent der Regelbedarfsstufe 1. -/
def mehrbedarfProzent (R : Rechtsstand) (h : HaushaltsAnnahme) : Nat :=
  if h.alleinerziehend then
    let unter7 := (h.kinderAlter.filter (· < 7)).length
    let unter16 := (h.kinderAlter.filter (· < 16)).length
    let nr1 := if 1 ≤ unter7 || unter16 == 2 || unter16 == 3 then R.mehrbedarfAe36 else 0
    let nr2 := min (R.mehrbedarfAeJeKind * h.kinder) R.mehrbedarfAeMax
    max nr1 nr2
  else 0

/-- § 20 Abs. 2, 4 SGB II. -/
def regelbedarfEltern (R : Rechtsstand) (h : HaushaltsAnnahme) : Nat :=
  if h.erwachsene = 2 then 2 * nth R.regelbedarfsstufe 1 else nth R.regelbedarfsstufe 0

def mehrbedarf (R : Rechtsstand) (h : HaushaltsAnnahme) : Nat :=
  nth R.regelbedarfsstufe 0 * mehrbedarfProzent R h / 100

/-- § 22 Abs. 1 SGB II: tatsächliche (angemessene) Aufwendungen. -/
def kdu (h : HaushaltsAnnahme) : Nat := h.bruttokaltmiete + h.heizkosten

/-- Gesamtbedarf der Bedarfsgemeinschaft nach § 19 Abs. 1 S. 3 SGB II (ohne § 28). -/
def bedarf (R : Rechtsstand) (h : HaushaltsAnnahme) : Nat :=
  regelbedarfEltern R h + mehrbedarf R h + (h.kinderAlter.map (regelbedarfKind R)).foldl (· + ·) 0
    + kdu h

/-- § 11b Abs. 2 und 3 SGB II: Grundabsetzbetrag und Erwerbstätigenfreibetrag (Cent). -/
def absetzbetraege (R : Rechtsstand) (h : HaushaltsAnnahme) (ae : Nat) : Nat :=
  let obergrenze := if 0 < h.kinder then R.fbStufe3BisMitKind else R.fbStufe3Bis
  let abs2 := min ae R.grundabsetzbetrag
  let s1 := min ae R.fbStufe1Bis - R.grundabsetzbetrag
  let s2 := min ae R.fbStufe2Bis - R.fbStufe1Bis
  let s3 := min ae obergrenze - R.fbStufe2Bis
  abs2 + rdiv (20 * s1 + 30 * s2 + 10 * s3) 100

/-! ## Wohngeld (WoGG) -/

def woggTabelle (tab : List Nat) (mehr n : Nat) : Nat :=
  if n ≤ 5 then nth tab (n - 1) else nth tab 4 + mehr * (n - 5)

/-- Zu berücksichtigende Miete M (§ 11 Abs. 1, § 12 Abs. 1, 6, 7 WoGG), Cent. -/
def woggMiete (R : Rechtsstand) (h : HaushaltsAnnahme) : Nat :=
  let n := h.mitglieder
  let s := h.mietenstufe - 1
  let hoechst :=
    if n ≤ 5 then nth (R.woggHoechst.getD (n - 1) []) s
    else nth (R.woggHoechst.getD 4 []) s + nth R.woggHoechstMehr s * (n - 5)
  min h.bruttokaltmiete (hoechst + woggTabelle R.woggKlima R.woggKlimaMehr n)
    + woggTabelle R.woggHeiz R.woggHeizMehr n

structure Wohngeld where
  abzugProzent : Nat
  /-- monatliches Gesamteinkommen Y · 10¹⁰ -/
  y : Nat
  /-- ungerundetes Wohngeld z4 · 10¹⁰ -/
  z4 : Nat
  /-- auf volle Euro gerundet, vor § 21 Nr. 1 WoGG -/
  gerundet : Nat
  /-- Anspruch (Cent) -/
  betrag : Nat
  deriving Repr, DecidableEq

/-- § 13 bis § 19, § 21 Nr. 1 WoGG mit den Rechenschritten der Anlage 3 (Festkomma 10⁻¹⁰). -/
def wohngeld (R : Rechtsstand) (h : HaushaltsAnnahme) (ae : Nat) (sv : Sv) (st : Steuer) :
    Wohngeld :=
  let i := min h.mitglieder 5 - 1
  let jahr := 12 * ae - R.anPauschbetrag * 100
  let abzug := R.woggAbzugProzent *
    (b2n (decide (0 < st.est)) + b2n (decide (0 < sv.kv + sv.pv)) + b2n (decide (0 < sv.rv)))
  let fb := if h.alleinerziehend then R.woggFbAlleinerziehend else 0
  let netto := jahr * (100 - abzug) - 100 * fb
  let y := max (rdiv (netto * 1000000) 12) (nth R.woggYMin i * 100000000)
  let m := max (woggMiete R h * 100000000) (nth R.woggMMin i * 100000000)
  let z1 := rdiv (nth R.woggA i * 10000000000 + nth R.woggB i * m + nth R.woggC i * y) 10000000000
  let z2 := rdiv (z1 * y) 10000000000
  let z3 := m - z2
  let z4 := rdiv (115 * z3) 100
  let gerundet := rdiv z4 10000000000
  { abzugProzent := abzug, y := y, z4 := z4, gerundet := gerundet,
    betrag := if gerundet < R.woggMindestbetrag / 100 then 0 else gerundet * 100 }

/-! ## Kinderzuschlag (§ 6a BKGG) -/

/-- Wohnkostenanteil der Eltern in Prozent (DA-KiZ-Tabelle zu § 6a Abs. 5 S. 4 BKGG). -/
def kizWohnanteilProzent (P : AnnahmeParameter) (h : HaushaltsAnnahme) : Nat :=
  if h.kinder = 0 then 100
  else nth (if h.erwachsene = 2 then P.kizWohnanteilProzentPaar else P.kizWohnanteilProzentAllein)
    (min h.kinder 5 - 1)

/-- § 6a Abs. 5 S. 4 BKGG: Wohnkostenanteil der Eltern (Cent) nach dem Prozentsatz der DA-KiZ. -/
def kizWohnanteilEltern (P : AnnahmeParameter) (h : HaushaltsAnnahme) : Nat :=
  rdiv (kdu h * kizWohnanteilProzent P h) 100

/-- Verhältnis des 12. Existenzminimumberichts in ganzen Prozent (Herleitung der DA-KiZ-Tabelle). -/
def emb12WohnanteilProzent (P : AnnahmeParameter) (erwachsene kinder : Nat) : Nat :=
  let e := if erwachsene = 2 then P.emb12Ehepaar else P.emb12Alleinstehend
  rdiv (100 * e) (e + P.emb12Kind * kinder)

def kizElternbedarf (R : Rechtsstand) (P : AnnahmeParameter) (h : HaushaltsAnnahme) : Nat :=
  regelbedarfEltern R h + mehrbedarf R h + kizWohnanteilEltern P h

/-- Auszuzahlender Gesamtkinderzuschlag (Cent) aus Bruttoentgelt (Mindesteinkommen, Abs. 1 Nr. 2)
und bereinigtem Elterneinkommen (Abs. 5, 6), auf volle Euro gerundet: unter 50 Cent ab, sonst auf
(§ 11 Abs. 2 BKGG). -/
def kinderzuschlag (R : Rechtsstand) (P : AnnahmeParameter) (h : HaushaltsAnnahme)
    (ae elterneinkommen : Nat) : Nat :=
  let mindest := if h.alleinerziehend then R.kizMindestAe else R.kizMindestPaar
  if h.kinder = 0 || decide (ae < mindest) then 0
  else rdiv (h.kinder * P.kizHoechstbetrag
    - rdiv (R.kizMinderungProzent * (elterneinkommen - kizElternbedarf R P h)) 100) 100 * 100

/-! ## Gesamtrechnung -/

structure Ergebnis where
  brutto : Nat
  sv : Sv
  steuer : Steuer
  absetzbetraege : Nat
  /-- bereinigtes Einkommen der Bedarfsgemeinschaft nach §§ 11–11b SGB II, mit Kindergeld -/
  einkommenSgb2 : Nat
  bedarf : Nat
  kindergeld : Nat
  wohngeldBerechnet : Wohngeld
  kizBerechnet : Nat
  /-- `true`: Grundsicherungsgeld; `false`: vorrangige Leistungen nach § 12a SGB II -/
  grundsicherung : Bool
  grundsicherungsgeld : Nat
  sofortzuschlag : Nat
  wohngeld : Nat
  kinderzuschlag : Nat
  netto : Nat
  deriving Repr, DecidableEq

/-- Monatliches Haushaltsnetto beim Bruttoentgelt `ae` (Cent).

Vorrangprüfung: Beseitigen Kinderzuschlag und Wohngeld die Hilfebedürftigkeit
(§ 12a SGB II, § 6a Abs. 1 Nr. 3 BKGG, § 7 Abs. 1 WoGG), gibt es kein Grundsicherungsgeld;
sonst Grundsicherungsgeld (§ 19 Abs. 3 SGB II) plus Sofortzuschlag (§ 72 SGB II), ohne Wohngeld
und Kinderzuschlag. Das Netto wird ohne Zwischenabschneiden gebildet: Übersteigt im Minijob der
RV-Mindestbeitrag (§ 163 Abs. 8 SGB VI) das Entgelt, mindert der Überhang das Haushaltsnetto,
während das anzurechnende Einkommen nach §§ 11–11b SGB II bei 0 endet. -/
def rechne (R : Rechtsstand) (P : AnnahmeParameter) (h : HaushaltsAnnahme) (ae : Nat) : Ergebnis :=
  let sv := svBeitraege R P h ae
  let st := steuer R h ae sv
  let erwerbsnetto := ae - sv.summe - st.monat
  let abs := absetzbetraege R h ae
  let ee := erwerbsnetto - abs
  let kg := R.kindergeld * 100 * h.kinder
  let ek := ee + kg
  let bed := bedarf R h
  let wg := wohngeld R h ae sv st
  let kiz := kinderzuschlag R P h ae ee
  let vorrang := decide (bed ≤ ek + kiz + wg.betrag)
  let gsg := if vorrang then 0 else bed - ek
  let sofort := if vorrang then 0 else R.sofortzuschlag * h.kinder
  let wgB := if vorrang then wg.betrag else 0
  let kizB := if vorrang then kiz else 0
  { brutto := ae, sv := sv, steuer := st, absetzbetraege := abs, einkommenSgb2 := ek,
    bedarf := bed, kindergeld := kg, wohngeldBerechnet := wg, kizBerechnet := kiz,
    grundsicherung := !vorrang, grundsicherungsgeld := gsg, sofortzuschlag := sofort,
    wohngeld := wgB, kinderzuschlag := kizB,
    netto := ae + kg + gsg + sofort + wgB + kizB - sv.summe - st.monat }

def netto (R : Rechtsstand) (P : AnnahmeParameter) (h : HaushaltsAnnahme) (ae : Nat) : Nat :=
  (rechne R P h ae).netto

/-- Komponenten für das Gitter: Steuern, SV, Grundsicherungsgeld, Sofortzuschlag, Wohngeld,
Kinderzuschlag, Kindergeld, Netto (alle Cent/Monat). -/
def komponenten (R : Rechtsstand) (P : AnnahmeParameter) (h : HaushaltsAnnahme) (ae : Nat) :
    List Nat :=
  let e := rechne R P h ae
  [e.steuer.monat, e.sv.summe, e.grundsicherungsgeld, e.sofortzuschlag, e.wohngeld,
    e.kinderzuschlag, e.kindergeld, e.netto]

/-! ## Gegenproben: eine Vorschrift abschalten -/

/-- § 72 SGB II abgeschaltet (kein Sofortzuschlag). -/
def ohneSofortzuschlag (R : Rechtsstand) : Rechtsstand := { R with sofortzuschlag := 0 }

/-- § 21 Nr. 1 WoGG abgeschaltet (kein Mindestbetrag von 10 Euro). -/
def ohneWoggMindestbetrag (R : Rechtsstand) : Rechtsstand := { R with woggMindestbetrag := 0 }

/-- § 6a Abs. 6 BKGG abgeschaltet (keine Minderung des Kinderzuschlags durch Elterneinkommen). -/
def ohneKizMinderung (R : Rechtsstand) : Rechtsstand := { R with kizMinderungProzent := 0 }

/-- § 163 Abs. 8 SGB VI abgeschaltet (keine Mindestbemessungsgrundlage von 175 Euro im Minijob). -/
def ohneMinijobMindestbemessung (R : Rechtsstand) : Rechtsstand := { R with minijobRvMindest := 0 }

/-! ## Gitter und Fallen -/

/-- Haushaltsnetto am Gitterpunkt `i`, d. h. bei einem Bruttomonatsentgelt von `10 € · i`. -/
def nettoG (R : Rechtsstand) (P : AnnahmeParameter) (h : HaushaltsAnnahme) (i : Nat) : Nat :=
  netto R P h (i * 1000)

/-- Das 10-€-Gitter 0 bis 6 000 € (601 Punkte): Brutto und `komponenten` je Punkt. -/
def gitter (R : Rechtsstand) (P : AnnahmeParameter) (h : HaushaltsAnnahme) : List (List Nat) :=
  (List.range 601).map fun i => (i * 1000) :: komponenten R P h (i * 1000)

/-- Polynom-Prüfsumme modulo 2⁶¹ − 1 über alle Gitterwerte (gleiche Rechnung in Rust). -/
def pruefsumme (l : List (List Nat)) : Nat :=
  l.foldl (fun acc z => z.foldl (fun a v => (a * 1000003 + v) % 2305843009213693951) acc) 0

/-- Transferentzugsraten-Falle auf dem Gitter (Drawdown-Episode der Nettokurve):
* `von` ist laufendes Maximum: kein früherer Gitterpunkt hat mehr Netto;
* auf `(von, ende)` liegt das Netto durchgehend unter `netto(von)`, das Minimum liegt bei `bis`;
* `netto(von) − netto(bis) = verlust > 0`, also Grenzbelastung über 100 % zwischen `von` und `bis`;
* bei `ende` ist das Ausgangsnetto wieder erreicht (Erholung). -/
abbrev IstFalle (R : Rechtsstand) (P : AnnahmeParameter) (h : HaushaltsAnnahme)
    (von bis ende verlust : Nat) : Prop :=
  von < bis ∧ bis < ende ∧ ende ≤ 600 ∧ 0 < verlust ∧
  nettoG R P h bis + verlust = nettoG R P h von ∧
  (∀ i, i < von → nettoG R P h i ≤ nettoG R P h von) ∧
  (∀ i, i < ende → von < i → nettoG R P h bis ≤ nettoG R P h i ∧ nettoG R P h i < nettoG R P h von) ∧
  nettoG R P h von ≤ nettoG R P h ende

/-- Die Nettokurve fällt auf den Gitterpunkten `von … ende` nirgends. -/
abbrev MonotonAuf (R : Rechtsstand) (P : AnnahmeParameter) (h : HaushaltsAnnahme) (von ende : Nat) :
    Prop :=
  ∀ i, i < ende → von ≤ i → nettoG R P h i ≤ nettoG R P h (i + 1)

/-- Auf `von … ende` gilt durchgehend der Vorrang von Wohngeld/Kinderzuschlag (§ 12a SGB II). -/
abbrev VorrangAuf (R : Rechtsstand) (P : AnnahmeParameter) (h : HaushaltsAnnahme) (von ende : Nat) :
    Prop :=
  ∀ i, i ≤ ende → von ≤ i → (rechne R P h (i * 1000)).grundsicherung = false

/-- Befund am Gitterpunkt `i`: Regime (`true` = Grundsicherungsgeld), `komponenten`
(Steuern, SV, Grundsicherungsgeld, Sofortzuschlag, Wohngeld, Kinderzuschlag, Kindergeld, Netto)
und das gerundete Wohngeld vor der Mindestbetragsregel des § 21 Nr. 1 WoGG. -/
abbrev Befund (R : Rechtsstand) (P : AnnahmeParameter) (h : HaushaltsAnnahme) (i : Nat) (gs : Bool)
    (k : List Nat) (wgRoh : Nat) : Prop :=
  (rechne R P h (i * 1000)).grundsicherung = gs ∧ komponenten R P h (i * 1000) = k ∧
    (rechne R P h (i * 1000)).wohngeldBerechnet.gerundet = wgRoh

/-- Jeder Gitterschritt mit sinkendem Netto liegt in einer der Episoden `[von, ende)`. -/
abbrev FallenVollstaendig (R : Rechtsstand) (P : AnnahmeParameter) (h : HaushaltsAnnahme)
    (eps : List (Nat × Nat)) : Prop :=
  ∀ i, i < 600 → nettoG R P h (i + 1) < nettoG R P h i →
    eps.any (fun e => decide (e.1 ≤ i ∧ i < e.2)) = true

/-- Eine Falle bedeutet: mehr Brutto, weniger Netto. -/
theorem IstFalle.netto_sinkt {R P h von bis ende verlust} (f : IstFalle R P h von bis ende verlust) :
    von * 1000 < bis * 1000 ∧ netto R P h (bis * 1000) < netto R P h (von * 1000) := by
  obtain ⟨h1, -, -, h4, h5, -⟩ := f
  unfold nettoG at h5
  omega


/-! ## Theoremgruppe A: § 32a EStG 2026 -/

section Tarif2026

/-- Zonenformeln ohne Abrundung, skaliert in 10⁻¹⁰ Euro (y, z wie in § 32a Abs. 1 S. 3, 4 EStG). -/
def zone2Roh (R : Rechtsstand) (x : Nat) : Nat := (R.z2Quad * (x - R.gfb) + R.z2Lin) * (x - R.gfb)
def zone3Roh (R : Rechtsstand) (x : Nat) : Nat :=
  (R.z3Quad * (x - R.zone2Bis) + R.z3Lin) * (x - R.zone2Bis) + R.z3Konst
def zone4Roh (R : Rechtsstand) (x : Nat) : Nat := (R.z4Satz * x - R.z4Abzug) * 100000000
def zone5Roh (R : Rechtsstand) (x : Nat) : Nat := (R.z5Satz * x - R.z5Abzug) * 100000000

/-- `estTarif` ist zonenweise die abgerundete Zonenformel (§ 32a Abs. 1 S. 2 Nr. 1–5 EStG). -/
theorem estTarif_zonen (x : Nat) :
    (x ≤ 12348 → estTarif rechtsstand2026 x = 0) ∧
    (12348 < x → x ≤ 17799 → estTarif rechtsstand2026 x =
      (91451 * (x - 12348) + 1400000000) * (x - 12348) / 10000000000) ∧
    (17799 < x → x ≤ 69878 → estTarif rechtsstand2026 x =
      ((17310 * (x - 17799) + 2397000000) * (x - 17799) + 10348700000000) / 10000000000) ∧
    (69878 < x → x ≤ 277825 → estTarif rechtsstand2026 x = (42 * x - 1113563) / 100) ∧
    (277825 < x → estTarif rechtsstand2026 x = (45 * x - 1947038) / 100) := by
  simp only [estTarif, rechtsstand2026]
  refine ⟨fun h => by simp [h], fun h1 h2 => ?_, fun h1 h2 => ?_, fun h1 h2 => ?_, fun h1 => ?_⟩
  · simp [show ¬ x ≤ 12348 by omega, h2]
  · simp [show ¬ x ≤ 12348 by omega, show ¬ x ≤ 17799 by omega, h2]
  · simp [show ¬ x ≤ 12348 by omega, show ¬ x ≤ 17799 by omega, show ¬ x ≤ 69878 by omega, h2]
  · simp [show ¬ x ≤ 12348 by omega, show ¬ x ≤ 17799 by omega, show ¬ x ≤ 69878 by omega,
      show ¬ x ≤ 277825 by omega]

theorem quad_succ (a b y : Nat) :
    (a * (y + 1) + b) * (y + 1) = (a * y + b) * y + (a * (2 * y + 1) + b) := by
  simp only [Nat.add_mul, Nat.mul_add, Nat.mul_one, Nat.mul_assoc, Nat.two_mul]
  omega

/-- Schrittlemma: Ein Euro mehr zvE erhöht die Steuer um 0 oder 1 Euro — der Tarif ist monoton
und hat keine Sprünge, auch nicht an den Zonengrenzen 12 348, 17 799, 69 878 und 277 825 Euro. -/
theorem estTarif_schritt (x : Nat) :
    estTarif rechtsstand2026 x ≤ estTarif rechtsstand2026 (x + 1) ∧
    estTarif rechtsstand2026 (x + 1) ≤ estTarif rechtsstand2026 x + 1 := by
  obtain ⟨a1, a2, a3, a4, a5⟩ := estTarif_zonen x
  obtain ⟨b1, b2, b3, b4, b5⟩ := estTarif_zonen (x + 1)
  have q2 : 12348 ≤ x → (91451 * (x + 1 - 12348) + 1400000000) * (x + 1 - 12348)
      = (91451 * (x - 12348) + 1400000000) * (x - 12348)
        + (91451 * (2 * (x - 12348) + 1) + 1400000000) := by
    intro h; rw [show x + 1 - 12348 = (x - 12348) + 1 by omega]; exact quad_succ _ _ _
  have q3 : 17799 ≤ x → (17310 * (x + 1 - 17799) + 2397000000) * (x + 1 - 17799)
      = (17310 * (x - 17799) + 2397000000) * (x - 17799)
        + (17310 * (2 * (x - 17799) + 1) + 2397000000) := by
    intro h; rw [show x + 1 - 17799 = (x - 17799) + 1 by omega]; exact quad_succ _ _ _
  rcases (show x < 12348 ∨ x = 12348 ∨ (12348 < x ∧ x < 17799) ∨ x = 17799 ∨
      (17799 < x ∧ x < 69878) ∨ x = 69878 ∨ (69878 < x ∧ x < 277825) ∨ x = 277825 ∨ 277825 < x
      by omega) with h | h | h | h | h | h | h | h | h
  · rw [a1 (by omega), b1 (by omega)]; omega
  · subst h; decide
  · rw [a2 (by omega) (by omega), b2 (by omega) (by omega)]; have := q2 (by omega); omega
  · subst h; decide
  · rw [a3 (by omega) (by omega), b3 (by omega) (by omega)]; have := q3 (by omega); omega
  · subst h; decide
  · rw [a4 (by omega) (by omega), b4 (by omega) (by omega)]; omega
  · subst h; decide
  · rw [a5 (by omega), b5 (by omega)]; omega

/-- Monotonie des Tarifs: mehr zvE, nie weniger Steuer. -/
theorem estTarif_monoton {x y : Nat} (h : x ≤ y) : estTarif rechtsstand2026 x ≤ estTarif rechtsstand2026 y := by
  induction h with
  | refl => exact Nat.le_refl _
  | step _ ih => exact Nat.le_trans ih (estTarif_schritt _).1

/-- Sprungfreiheit global: `d` Euro mehr zvE kosten höchstens `d` Euro Steuer. -/
theorem estTarif_lipschitz (x d : Nat) : estTarif rechtsstand2026 (x + d) ≤ estTarif rechtsstand2026 x + d := by
  induction d with
  | zero => exact Nat.le_refl _
  | succ d ih =>
    have := (estTarif_schritt (x + d)).2
    rw [← Nat.add_assoc]; omega

theorem estSplitting_monoton {x y : Nat} (h : x ≤ y) :
    estSplitting rechtsstand2026 x ≤ estSplitting rechtsstand2026 y :=
  Nat.mul_le_mul_left 2 (estTarif_monoton (Nat.div_le_div_right h))

/-- Werte unmittelbar links und rechts der Zonengrenzen (abgerundete Steuer in Euro). -/
theorem estTarif_an_den_grenzen :
    estTarif rechtsstand2026 12348 = 0 ∧ estTarif rechtsstand2026 12349 = 0 ∧
    estTarif rechtsstand2026 17799 = 1034 ∧ estTarif rechtsstand2026 17800 = 1035 ∧
    estTarif rechtsstand2026 69878 = 18213 ∧ estTarif rechtsstand2026 69879 = 18213 ∧
    estTarif rechtsstand2026 277825 = 105550 ∧ estTarif rechtsstand2026 277826 = 105551 := by
  decide +kernel

/-- Anschluss der ungerundeten Zonenformeln an den Grenzen (in 10⁻¹⁰ Euro): exakt bei
12 348 und 277 825 Euro; bei 17 799 Euro liegt Zone 2 um 0,0020234851 Euro über dem Zone-3-Wert
1 034,87; bei 69 878 Euro liegt Zone 3 um 0,067000829 Euro unter Zone 4. Beide Abweichungen
stammen aus den auf Cent gerundeten Koeffizienten des Gesetzes und verschwinden beim Abrunden
auf volle Euro (gleiche Steuer von beiden Seiten). -/
theorem estTarif_anschluss :
    zone2Roh rechtsstand2026 12348 = 0 ∧
    zone2Roh rechtsstand2026 17799 = zone3Roh rechtsstand2026 17799 + 20234851 ∧
    zone3Roh rechtsstand2026 17799 = 10348700000000 ∧
    zone3Roh rechtsstand2026 69878 + 670008290 = zone4Roh rechtsstand2026 69878 ∧
    zone4Roh rechtsstand2026 277825 = zone5Roh rechtsstand2026 277825 ∧
    zone2Roh rechtsstand2026 17799 / 10000000000 = zone3Roh rechtsstand2026 17799 / 10000000000 ∧
    zone3Roh rechtsstand2026 69878 / 10000000000 = zone4Roh rechtsstand2026 69878 / 10000000000 := by
  decide +kernel

end Tarif2026

/-! ## Theoremgruppe B: Transferentzugsraten-Fallen 2026

Allgemeine Sätze (für jeden Rechtsstand) und die konkreten, im Kernel nachgerechneten Fallen
der Haushalte A, B und C. Je Falle: `falle_X` (Zeuge: mehr Brutto, weniger Netto, samt
Erholungspunkt), `falle_X_ursache` (Befund der auslösenden Leistungen an den Gitterpunkten) und
`falle_X_gegenprobe` (die auslösende Vorschrift abgeschaltet: kein Rückgang mehr). Die Theorem-Köpfe
erzeugt `transfer-export --lean-aussagen`; der Rust-Test `lean_theoreme_stimmen` prüft sie wörtlich.
-/

section System2026

theorem rdiv_monoton {a b : Nat} (d : Nat) (h : a ≤ b) : rdiv a d ≤ rdiv b d :=
  Nat.div_le_div_right (Nat.add_le_add_right (Nat.mul_le_mul_left 2 h) d)

/-- § 11b Abs. 2, 3 SGB II: Die Absetzbeträge fallen nie, wenn das Erwerbseinkommen steigt
(für jeden Rechtsstand). -/
theorem absetzbetraege_monoton (R : Rechtsstand) (h : HaushaltsAnnahme) {ae₁ ae₂ : Nat}
    (hle : ae₁ ≤ ae₂) : absetzbetraege R h ae₁ ≤ absetzbetraege R h ae₂ := by
  simp only [absetzbetraege]
  apply Nat.add_le_add (by omega)
  apply rdiv_monoton
  exact Nat.add_le_add (Nat.add_le_add
      (Nat.mul_le_mul_left 20 (Nat.sub_le_sub_right (by omega) _))
      (Nat.mul_le_mul_left 30 (Nat.sub_le_sub_right (by omega) _)))
    (Nat.mul_le_mul_left 10 (Nat.sub_le_sub_right (by omega) _))

/-- Allgemeiner Satz (beliebiger Rechtsstand, Haushalt, Einkommen): Ohne Sofortzuschlag nach
§ 72 SGB II kann der Wechsel vom Grundsicherungsgeld in die vorrangigen Leistungen
(§ 12a SGB II) das Haushaltsnetto nicht senken, sofern beim höheren Entgelt Abgaben und
Absetzbeträge nach § 11b SGB II vom Brutto gedeckt sind. Die Regimewechsel-Fallen A2 und B2
gehen also allein auf § 72 SGB II zurück. -/
theorem regimewechsel_ohne_sofortzuschlag (R : Rechtsstand) (P : AnnahmeParameter)
    (h : HaushaltsAnnahme) (ae₁ ae₂ : Nat) (hs : R.sofortzuschlag = 0)
    (h1 : (rechne R P h ae₁).grundsicherung = true) (h2 : (rechne R P h ae₂).grundsicherung = false)
    (hle : ae₁ ≤ ae₂)
    (hen : (svBeitraege R P h ae₂).summe + (steuer R h ae₂ (svBeitraege R P h ae₂)).monat
      + absetzbetraege R h ae₂ ≤ ae₂) :
    netto R P h ae₁ ≤ netto R P h ae₂ := by
  have habs := absetzbetraege_monoton R h hle
  simp only [netto, rechne, hs, Nat.zero_mul] at *
  by_cases p1 : bedarf R h ≤
      ae₁ - (svBeitraege R P h ae₁).summe - (steuer R h ae₁ (svBeitraege R P h ae₁)).monat
        - absetzbetraege R h ae₁ + R.kindergeld * 100 * h.kinder
        + kinderzuschlag R P h ae₁ (ae₁ - (svBeitraege R P h ae₁).summe
            - (steuer R h ae₁ (svBeitraege R P h ae₁)).monat - absetzbetraege R h ae₁)
        + (wohngeld R h ae₁ (svBeitraege R P h ae₁) (steuer R h ae₁ (svBeitraege R P h ae₁))).betrag
  · simp [p1] at h1
  by_cases p2 : bedarf R h ≤
      ae₂ - (svBeitraege R P h ae₂).summe - (steuer R h ae₂ (svBeitraege R P h ae₂)).monat
        - absetzbetraege R h ae₂ + R.kindergeld * 100 * h.kinder
        + kinderzuschlag R P h ae₂ (ae₂ - (svBeitraege R P h ae₂).summe
            - (steuer R h ae₂ (svBeitraege R P h ae₂)).monat - absetzbetraege R h ae₂)
        + (wohngeld R h ae₂ (svBeitraege R P h ae₂) (steuer R h ae₂ (svBeitraege R P h ae₂))).betrag
  · simp only [p1, p2, decide_true, decide_false, Bool.false_eq_true, ↓reduceIte]
    omega
  · simp [p2] at h2

/-- § 11 Abs. 2 BKGG (für jeden Rechtsstand, Haushalt und jedes Einkommen): Der ausgezahlte
Kinderzuschlag ist ein voller Euro-Betrag. -/
theorem kinderzuschlag_volle_euro (R : Rechtsstand) (P : AnnahmeParameter) (h : HaushaltsAnnahme)
    (ae ee : Nat) : kinderzuschlag R P h ae ee % 100 = 0 := by
  unfold kinderzuschlag
  split <;> (dsimp only; split <;> simp)

/-- § 11 Abs. 2 BKGG: unter 50 Cent wird abgerundet, ab 50 Cent aufgerundet (`rdiv · 100`). -/
theorem kiz_rundung_50_cent :
    rdiv 29749 100 * 100 = 29700 ∧ rdiv 29750 100 * 100 = 29800 ∧ rdiv 2449 100 * 100 = 2400 ∧
    rdiv 2450 100 * 100 = 2500 := by
  decide +kernel

/-- DA-KiZ-Tabelle zu § 6a Abs. 5 S. 4 BKGG: Für 1 bis 5 Kinder ist der Wohnkostenanteil der Eltern
das auf ganze Prozent gerundete Verhältnis der Wohnkosten des 12. Existenzminimumberichts
(Alleinstehende 4 212 €, Ehepaare 6 180 €, Kinder 1 248 €/Jahr). Haushalt A: 77 % von 740 € =
569,80 € (statt 570,86 € beim ungerundeten Verhältnis 77,14 %); Haushalt B: 71 % von 980 € = 695,80 €. -/
theorem kizWohnanteil_tabelle_emb12 :
    (List.range 5).all (fun i =>
      nth annahmen2026.kizWohnanteilProzentAllein i == emb12WohnanteilProzent annahmen2026 1 (i + 1) &&
      nth annahmen2026.kizWohnanteilProzentPaar i == emb12WohnanteilProzent annahmen2026 2 (i + 1)) = true ∧
    kizWohnanteilProzent annahmen2026 haushaltA = 77 ∧ kizWohnanteilEltern annahmen2026 haushaltA = 56980 ∧
    kizWohnanteilProzent annahmen2026 haushaltB = 71 ∧ kizWohnanteilEltern annahmen2026 haushaltB = 69580 := by
  decide +kernel

/-- § 20 Abs. 2a S. 2, 3 SGB IV: Gesamtsozialversicherungsbeitragssatz 2026 = 42,3 % und Faktor
F = 28 / 42,3 = 0,6619. Die BE nach S. 1 schließt an beiden Rändern des Übergangsbereichs an:
F · G = 0,6619 · 603 € = 399,13 € an der Geringfügigkeitsgrenze und 2 000 € an der Obergrenze;
die BE nach S. 6 beginnt bei 0 €. Bei 1 500 € Entgelt: BE S. 1 = 1 427,03 €, BE S. 6 = 1 284,18 €. -/
theorem uebergangsbereich_2026 :
    gesamtSvSatz rechtsstand2026 annahmen2026 = 4230 ∧ faktorF rechtsstand2026 annahmen2026 = 6619 ∧
    beSatz1 rechtsstand2026 annahmen2026 60300 = 39913 ∧ beSatz1 rechtsstand2026 annahmen2026 200000 = 200000 ∧
    beSatz6 rechtsstand2026 60300 = 0 ∧ beSatz6 rechtsstand2026 200000 = 200000 ∧
    beSatz1 rechtsstand2026 annahmen2026 150000 = 142703 ∧ beSatz6 rechtsstand2026 150000 = 128418 := by
  decide +kernel

/-- § 2 Abs. 2 S. 3, 6, 7 BVV bei 1 500 € Entgelt: PV-Arbeitnehmeranteil kinderlos (Haushalt C)
= 1,8 % · 1 284,18 € + 0,6 % · 1 427,03 € = 23,12 € + 8,56 € = 31,68 € (statt 0,6 % auf die BE nach
S. 6: 7,71 €); mit einem Kind (Haushalt A) 23,12 €; mit zwei Kindern (Haushalt B)
23,12 € − 0,25 % · 1 284,18 € = 23,12 € − 3,21 € = 19,91 €. -/
theorem pv_uebergangsbereich_1500 :
    (svBeitraege rechtsstand2026 annahmen2026 haushaltC 150000).pv = 3168 ∧
    (svBeitraege rechtsstand2026 annahmen2026 haushaltA 150000).pv = 2312 ∧
    (svBeitraege rechtsstand2026 annahmen2026 haushaltB 150000).pv = 1991 := by
  decide +kernel

/-- Prüfsumme über alle 601 × 9 Gitterwerte von Haushalt A (bitgleich mit Rust; vollständige Tabellen mit Kernel-Beweis in `LeanRecht.Transfer.Gitter2026`). -/
theorem gitter_pruefsumme_A : pruefsumme (gitter rechtsstand2026 annahmen2026 haushaltA) = 1778002053127122578 := by
  decide +kernel

/-- Vollständigkeit für Haushalt A: Jeder 10-€-Schritt mit sinkendem Netto liegt in einer der aufgeführten Fallen `[von, ende)`. -/
theorem fallen_vollstaendig_A : FallenVollstaendig rechtsstand2026 annahmen2026 haushaltA [(0, 3), (129, 137), (230, 232), (236, 238), (239, 251), (251, 331)] := by
  decide +kernel

/-- Falle A1 (Haushalt A): Brutto 0 € → 10 €, Netto 1 887,68 € → 1 866,63 € (Verlust 21,05 €, mittlere Grenzbelastung 310,50 %); das Ausgangsnetto wird erst bei 30 € wieder erreicht. Einordnung: bedingt (§ 6 Abs. 1b SGB VI). -/
theorem falle_A1 : IstFalle rechtsstand2026 annahmen2026 haushaltA 0 1 3 2105 := by
  decide +kernel

/-- Gegenprobe A1: Ohne § 163 Abs. 8 SGB VI fällt das Netto von Haushalt A zwischen 0 € und 30 € nirgends. -/
theorem falle_A1_gegenprobe : MonotonAuf (ohneMinijobMindestbemessung rechtsstand2026) annahmen2026 haushaltA 0 3 := by
  decide +kernel

/-- Ursache A1: Im Minijob bemisst sich die Rentenversicherung mindestens nach 175 € (§ 163 Abs. 8 SGB VI); der Arbeitgeber trägt nur 15 % des tatsächlichen Entgelts (§ 168 Abs. 1 Nr. 1b SGB VI). Bei 10 € Brutto zahlt der Haushalt daher 31,05 € Rentenbeitrag; das Grundsicherungsgeld gleicht das nicht aus, weil das anzurechnende Einkommen nicht unter 0 sinkt (§ 11b Abs. 1 S. 1 Nr. 2 SGB II). Nur ohne Befreiungsantrag nach § 6 Abs. 1b SGB VI. -/
theorem falle_A1_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltA 0 true [0, 0, 160368, 2500, 0, 0, 25900, 188768] 646 ∧
    Befund rechtsstand2026 annahmen2026 haushaltA 1 true [0, 3105, 160368, 2500, 0, 0, 25900, 186663] 646 := by
  decide +kernel

/-- Falle A2 (Haushalt A): Brutto 1 290 € → 1 300 €, Netto 2 244,68 € → 2 220,96 € (Verlust 23,72 €, mittlere Grenzbelastung 337,20 %); das Ausgangsnetto wird erst bei 1 370 € wieder erreicht. Einordnung: bedingt (§ 12a Satz 2 Nr. 2 SGB II; § 6a Abs. 1a BKGG; § 72 SGB II, § 6a Abs. 2 Satz 4 BKGG). -/
theorem falle_A2 : IstFalle rechtsstand2026 annahmen2026 haushaltA 129 130 137 2372 := by
  decide +kernel

/-- Gegenprobe A2: Ohne § 72 SGB II fällt das Netto von Haushalt A zwischen 1 290 € und 1 370 € nirgends. -/
theorem falle_A2_gegenprobe : MonotonAuf (ohneSofortzuschlag rechtsstand2026) annahmen2026 haushaltA 129 137 := by
  decide +kernel

/-- Ursache A2: Bei 1 290 € Grundsicherungsgeld 878,70 € plus Sofortzuschlag 25,00 € (§ 72 SGB II). Bei 1 300 € beseitigen Kinderzuschlag (297,00 €) und Wohngeld (576,00 €) die Hilfebedürftigkeit; das Grundsicherungsgeld entfällt (§ 12a SGB II, § 7 Abs. 1 Nr. 1 WoGG) und mit ihm der Sofortzuschlag. Der Vergleich setzt einen bestehenden SGB-II-Haushalt voraus, dessen Hilfebedürftigkeit mindestens drei Monate beseitigt wird (§ 12a S. 2 Nr. 2 SGB II); § 6a Abs. 1a BKGG ist nicht modelliert. -/
theorem falle_A2_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltA 129 true [0, 20802, 87870, 2500, 0, 0, 25900, 224468] 579 ∧
    Befund rechtsstand2026 annahmen2026 haushaltA 130 false [0, 21104, 0, 0, 57600, 29700, 25900, 222096] 576 := by
  decide +kernel

/-- Falle A3 (Haushalt A): Brutto 2 300 € → 2 310 €, Netto 2 611,55 € → 2 610,68 € (Verlust 0,87 €, mittlere Grenzbelastung 108,70 %); das Ausgangsnetto wird erst bei 2 320 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_A3 : IstFalle rechtsstand2026 annahmen2026 haushaltA 230 231 232 87 := by
  decide +kernel

/-- Gegenprobe A3: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt A zwischen 2 300 € und 2 320 € nirgends. -/
theorem falle_A3_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltA 230 232 := by
  decide +kernel

/-- Ursache A3: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (4,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+1,75 €) und Sozialabgaben (+2,12 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_A3_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltA 230 false [6500, 48645, 0, 0, 32300, 28100, 25900, 261155] 323 ∧
    Befund rechtsstand2026 annahmen2026 haushaltA 231 false [6675, 48857, 0, 0, 31900, 27800, 25900, 261068] 319 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltA 230 232 := by
  decide +kernel

/-- Falle A4 (Haushalt A): Brutto 2 360 € → 2 370 €, Netto 2 612,03 € → 2 611,99 € (Verlust 0,04 €, mittlere Grenzbelastung 100,40 %); das Ausgangsnetto wird erst bei 2 380 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_A4 : IstFalle rechtsstand2026 annahmen2026 haushaltA 236 237 238 4 := by
  decide +kernel

/-- Gegenprobe A4: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt A zwischen 2 360 € und 2 380 € nirgends. -/
theorem falle_A4_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltA 236 238 := by
  decide +kernel

/-- Ursache A4: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+1,92 €) und Sozialabgaben (+2,12 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_A4_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltA 236 false [7583, 49914, 0, 0, 30300, 26500, 25900, 261203] 303 ∧
    Befund rechtsstand2026 annahmen2026 haushaltA 237 false [7775, 50126, 0, 0, 30000, 26200, 25900, 261199] 300 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltA 236 238 := by
  decide +kernel

/-- Falle A5 (Haushalt A): Brutto 2 390 € → 2 440 €, Netto 2 613,01 € → 2 611,86 € (Verlust 1,15 €, mittlere Grenzbelastung 102,30 %); das Ausgangsnetto wird erst bei 2 510 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_A5 : IstFalle rechtsstand2026 annahmen2026 haushaltA 239 244 251 115 := by
  decide +kernel

/-- Gegenprobe A5: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt A zwischen 2 390 € und 2 510 € nirgends. -/
theorem falle_A5_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltA 239 251 := by
  decide +kernel

/-- Ursache A5: Durchgehend Vorrangbereich. Kinderzuschlag (14,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (17,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+9,58 €) und Sozialabgaben (+10,57 €) stärker, als das Brutto steigt (+50 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_A5_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltA 239 false [8150, 50549, 0, 0, 29400, 25700, 25900, 261301] 294 ∧
    Befund rechtsstand2026 annahmen2026 haushaltA 243 false [8916, 51395, 0, 0, 28100, 24600, 25900, 261289] 281 ∧
    Befund rechtsstand2026 annahmen2026 haushaltA 244 false [9108, 51606, 0, 0, 27700, 24300, 25900, 261186] 277 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltA 239 251 := by
  decide +kernel

/-- Falle A6 (Haushalt A): Brutto 2 510 € → 3 240 €, Netto 2 613,38 € → 2 592,08 € (Verlust 21,30 €, mittlere Grenzbelastung 102,92 %); das Ausgangsnetto wird erst bei 3 310 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_A6 : IstFalle rechtsstand2026 annahmen2026 haushaltA 251 324 331 2130 := by
  decide +kernel

/-- Gegenprobe A6: Ohne § 6a Abs. 6 BKGG + § 21 Nr. 1 WoGG fällt das Netto von Haushalt A zwischen 2 510 € und 3 310 € nirgends. Nur eine Vorschrift abgeschaltet, bliebe ein Rückgang (Rust-Gegenprobe): ohne § 6a Abs. 6 BKGG 4,27 €; ohne § 21 Nr. 1 WoGG 15,51 €. -/
theorem falle_A6_gegenprobe : MonotonAuf (ohneWoggMindestbetrag (ohneKizMinderung rechtsstand2026)) annahmen2026 haushaltA 251 331 := by
  decide +kernel

/-- Ursache A6: Durchgehend Vorrangbereich. Kinderzuschlag (192,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (255,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+149,91 €) und Sozialabgaben (+154,39 €) stärker, als das Brutto steigt (+730 €). Im letzten Schritt (3 230 € → 3 240 €) entfällt das Wohngeld von 10,00 € ganz, weil der errechnete Betrag (6 €) unter 10 € liegt (§ 21 Nr. 1 WoGG). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_A6_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltA 251 false [10475, 53087, 0, 0, 25500, 22500, 25900, 261338] 255 ∧
    Befund rechtsstand2026 annahmen2026 haushaltA 323 false [25250, 68315, 0, 0, 1000, 3600, 25900, 259935] 10 ∧
    Befund rechtsstand2026 annahmen2026 haushaltA 324 false [25466, 68526, 0, 0, 0, 3300, 25900, 259208] 6 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltA 251 331 := by
  decide +kernel

/-- Prüfsumme über alle 601 × 9 Gitterwerte von Haushalt B (bitgleich mit Rust; vollständige Tabellen mit Kernel-Beweis in `LeanRecht.Transfer.Gitter2026`). -/
theorem gitter_pruefsumme_B : pruefsumme (gitter rechtsstand2026 annahmen2026 haushaltB) = 581958713636927767 := by
  decide +kernel

/-- Vollständigkeit für Haushalt B: Jeder 10-€-Schritt mit sinkendem Netto liegt in einer der aufgeführten Fallen `[von, ende)`. -/
theorem fallen_vollstaendig_B : FallenVollstaendig rechtsstand2026 annahmen2026 haushaltB [(0, 3), (133, 141), (374, 376), (377, 379), (379, 382), (387, 389), (390, 392), (393, 395), (399, 401), (402, 404), (404, 406), (406, 408), (409, 411), (414, 416), (417, 419), (420, 423), (426, 429), (430, 432), (432, 434), (434, 437), (438, 440), (440, 442), (443, 446), (446, 449), (449, 451), (452, 454), (455, 457), (457, 460), (460, 463), (463, 465), (465, 468), (468, 470), (471, 474), (474, 476), (508, 510)] := by
  decide +kernel

/-- Falle B1 (Haushalt B): Brutto 0 € → 10 €, Netto 2 789,00 € → 2 767,95 € (Verlust 21,05 €, mittlere Grenzbelastung 310,50 %); das Ausgangsnetto wird erst bei 30 € wieder erreicht. Einordnung: bedingt (§ 6 Abs. 1b SGB VI). -/
theorem falle_B1 : IstFalle rechtsstand2026 annahmen2026 haushaltB 0 1 3 2105 := by
  decide +kernel

/-- Gegenprobe B1: Ohne § 163 Abs. 8 SGB VI fällt das Netto von Haushalt B zwischen 0 € und 30 € nirgends. -/
theorem falle_B1_gegenprobe : MonotonAuf (ohneMinijobMindestbemessung rechtsstand2026) annahmen2026 haushaltB 0 3 := by
  decide +kernel

/-- Ursache B1: Im Minijob bemisst sich die Rentenversicherung mindestens nach 175 € (§ 163 Abs. 8 SGB VI); der Arbeitgeber trägt nur 15 % des tatsächlichen Entgelts (§ 168 Abs. 1 Nr. 1b SGB VI). Bei 10 € Brutto zahlt der Haushalt daher 31,05 € Rentenbeitrag; das Grundsicherungsgeld gleicht das nicht aus, weil das anzurechnende Einkommen nicht unter 0 sinkt (§ 11b Abs. 1 S. 1 Nr. 2 SGB II). Nur ohne Befreiungsantrag nach § 6 Abs. 1b SGB VI. -/
theorem falle_B1_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 0 true [0, 0, 222100, 5000, 0, 0, 51800, 278900] 871 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 1 true [0, 3105, 222100, 5000, 0, 0, 51800, 276795] 871 := by
  decide +kernel

/-- Falle B2 (Haushalt B): Brutto 1 330 € → 1 340 €, Netto 3 150,00 € → 3 102,48 € (Verlust 47,52 €, mittlere Grenzbelastung 575,20 %); das Ausgangsnetto wird erst bei 1 410 € wieder erreicht. Einordnung: bedingt (§ 12a Satz 2 Nr. 2 SGB II; § 6a Abs. 1a BKGG; § 72 SGB II, § 6a Abs. 2 Satz 4 BKGG). -/
theorem falle_B2 : IstFalle rechtsstand2026 annahmen2026 haushaltB 133 134 141 4752 := by
  decide +kernel

/-- Gegenprobe B2: Ohne § 72 SGB II fällt das Netto von Haushalt B zwischen 1 330 € und 1 410 € nirgends. -/
theorem falle_B2_gegenprobe : MonotonAuf (ohneSofortzuschlag rechtsstand2026) annahmen2026 haushaltB 133 141 := by
  decide +kernel

/-- Ursache B2: Bei 1 330 € Grundsicherungsgeld 1 469,52 € plus Sofortzuschlag 50,00 € (§ 72 SGB II). Bei 1 340 € beseitigen Kinderzuschlag (594,00 €) und Wohngeld (871,00 €) die Hilfebedürftigkeit; das Grundsicherungsgeld entfällt (§ 12a SGB II, § 7 Abs. 1 Nr. 1 WoGG) und mit ihm der Sofortzuschlag. Der Vergleich setzt einen bestehenden SGB-II-Haushalt voraus, dessen Hilfebedürftigkeit mindestens drei Monate beseitigt wird (§ 12a S. 2 Nr. 2 SGB II); § 6a Abs. 1a BKGG ist nicht modelliert. -/
theorem falle_B2_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 133 true [0, 21752, 146952, 5000, 0, 0, 51800, 315000] 871 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 134 false [0, 22052, 0, 0, 87100, 59400, 51800, 310248] 871 := by
  decide +kernel

/-- Falle B3 (Haushalt B): Brutto 3 740 € → 3 750 €, Netto 3 971,01 € → 3 970,91 € (Verlust 0,10 €, mittlere Grenzbelastung 101,00 %); das Ausgangsnetto wird erst bei 3 760 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B3 : IstFalle rechtsstand2026 annahmen2026 haushaltB 374 375 376 10 := by
  decide +kernel

/-- Gegenprobe B3: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 3 740 € und 3 760 € nirgends. -/
theorem falle_B3_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 374 376 := by
  decide +kernel

/-- Ursache B3: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,10 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B3_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 374 false [15933, 78166, 0, 0, 38100, 27300, 51800, 397101] 381 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 375 false [16133, 78376, 0, 0, 37800, 27000, 51800, 397091] 378 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 374 376 := by
  decide +kernel

/-- Falle B4 (Haushalt B): Brutto 3 770 € → 3 780 €, Netto 3 973,06 € → 3 972,98 € (Verlust 0,08 €, mittlere Grenzbelastung 100,80 %); das Ausgangsnetto wird erst bei 3 790 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B4 : IstFalle rechtsstand2026 annahmen2026 haushaltB 377 378 379 8 := by
  decide +kernel

/-- Gegenprobe B4: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 3 770 € und 3 790 € nirgends. -/
theorem falle_B4_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 377 379 := by
  decide +kernel

/-- Ursache B4: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,08 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B4_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 377 false [16500, 78794, 0, 0, 37300, 26500, 51800, 397306] 373 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 378 false [16700, 79002, 0, 0, 37000, 26200, 51800, 397298] 370 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 377 379 := by
  decide +kernel

/-- Falle B5 (Haushalt B): Brutto 3 790 € → 3 810 €, Netto 3 975,05 € → 3 974,87 € (Verlust 0,18 €, mittlere Grenzbelastung 100,90 %); das Ausgangsnetto wird erst bei 3 820 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B5 : IstFalle rechtsstand2026 annahmen2026 haushaltB 379 381 382 18 := by
  decide +kernel

/-- Gegenprobe B5: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 3 790 € und 3 820 € nirgends. -/
theorem falle_B5_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 379 382 := by
  decide +kernel

/-- Ursache B5: Durchgehend Vorrangbereich. Kinderzuschlag (6,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (6,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+4,00 €) und Sozialabgaben (+4,18 €) stärker, als das Brutto steigt (+20 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B5_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 379 false [16883, 79212, 0, 0, 36800, 26000, 51800, 397505] 368 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 380 false [17083, 79420, 0, 0, 36500, 25700, 51800, 397497] 365 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 381 false [17283, 79630, 0, 0, 36200, 25400, 51800, 397487] 362 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 379 382 := by
  decide +kernel

/-- Falle B6 (Haushalt B): Brutto 3 870 € → 3 880 €, Netto 3 979,83 € → 3 979,75 € (Verlust 0,08 €, mittlere Grenzbelastung 100,80 %); das Ausgangsnetto wird erst bei 3 890 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B6 : IstFalle rechtsstand2026 annahmen2026 haushaltB 387 388 389 8 := by
  decide +kernel

/-- Gegenprobe B6: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 3 870 € und 3 890 € nirgends. -/
theorem falle_B6_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 387 389 := by
  decide +kernel

/-- Ursache B6: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,08 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B6_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 387 false [18433, 80884, 0, 0, 34700, 23800, 51800, 397983] 347 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 388 false [18633, 81092, 0, 0, 34400, 23500, 51800, 397975] 344 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 387 389 := by
  decide +kernel

/-- Falle B7 (Haushalt B): Brutto 3 900 € → 3 910 €, Netto 3 981,74 € → 3 981,64 € (Verlust 0,10 €, mittlere Grenzbelastung 101,00 %); das Ausgangsnetto wird erst bei 3 920 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B7 : IstFalle rechtsstand2026 annahmen2026 haushaltB 390 391 392 10 := by
  decide +kernel

/-- Gegenprobe B7: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 3 900 € und 3 920 € nirgends. -/
theorem falle_B7_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 390 392 := by
  decide +kernel

/-- Ursache B7: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,10 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B7_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 390 false [19016, 81510, 0, 0, 33900, 23000, 51800, 398174] 339 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 391 false [19216, 81720, 0, 0, 33600, 22700, 51800, 398164] 336 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 390 392 := by
  decide +kernel

/-- Falle B8 (Haushalt B): Brutto 3 930 € → 3 940 €, Netto 3 983,62 € → 3 983,54 € (Verlust 0,08 €, mittlere Grenzbelastung 100,80 %); das Ausgangsnetto wird erst bei 3 950 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B8 : IstFalle rechtsstand2026 annahmen2026 haushaltB 393 394 395 8 := by
  decide +kernel

/-- Gegenprobe B8: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 3 930 € und 3 950 € nirgends. -/
theorem falle_B8_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 393 395 := by
  decide +kernel

/-- Ursache B8: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,08 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B8_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 393 false [19600, 82138, 0, 0, 33100, 22200, 51800, 398362] 331 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 394 false [19800, 82346, 0, 0, 32800, 21900, 51800, 398354] 328 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 393 395 := by
  decide +kernel

/-- Falle B9 (Haushalt B): Brutto 3 990 € → 4 000 €, Netto 3 987,25 € → 3 987,17 € (Verlust 0,08 €, mittlere Grenzbelastung 100,80 %); das Ausgangsnetto wird erst bei 4 010 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B9 : IstFalle rechtsstand2026 annahmen2026 haushaltB 399 400 401 8 := by
  decide +kernel

/-- Gegenprobe B9: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 3 990 € und 4 010 € nirgends. -/
theorem falle_B9_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 399 401 := by
  decide +kernel

/-- Ursache B9: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,08 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B9_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 399 false [20783, 83392, 0, 0, 31500, 20600, 51800, 398725] 315 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 400 false [20983, 83600, 0, 0, 31200, 20300, 51800, 398717] 312 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 399 401 := by
  decide +kernel

/-- Falle B10 (Haushalt B): Brutto 4 020 € → 4 030 €, Netto 3 989,16 € → 3 989,06 € (Verlust 0,10 €, mittlere Grenzbelastung 101,00 %); das Ausgangsnetto wird erst bei 4 040 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B10 : IstFalle rechtsstand2026 annahmen2026 haushaltB 402 403 404 10 := by
  decide +kernel

/-- Gegenprobe B10: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 020 € und 4 040 € nirgends. -/
theorem falle_B10_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 402 404 := by
  decide +kernel

/-- Ursache B10: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,10 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B10_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 402 false [21366, 84018, 0, 0, 30700, 19800, 51800, 398916] 307 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 403 false [21566, 84228, 0, 0, 30400, 19500, 51800, 398906] 304 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 402 404 := by
  decide +kernel

/-- Falle B11 (Haushalt B): Brutto 4 040 € → 4 050 €, Netto 3 989,98 € → 3 989,88 € (Verlust 0,10 €, mittlere Grenzbelastung 101,00 %); das Ausgangsnetto wird erst bei 4 060 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B11 : IstFalle rechtsstand2026 annahmen2026 haushaltB 404 405 406 10 := by
  decide +kernel

/-- Gegenprobe B11: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 040 € und 4 060 € nirgends. -/
theorem falle_B11_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 404 406 := by
  decide +kernel

/-- Ursache B11: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,10 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B11_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 404 false [21766, 84436, 0, 0, 30100, 19300, 51800, 398998] 301 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 405 false [21966, 84646, 0, 0, 29800, 19000, 51800, 398988] 298 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 404 406 := by
  decide +kernel

/-- Falle B12 (Haushalt B): Brutto 4 060 € → 4 070 €, Netto 3 990,96 € → 3 990,86 € (Verlust 0,10 €, mittlere Grenzbelastung 101,00 %); das Ausgangsnetto wird erst bei 4 080 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B12 : IstFalle rechtsstand2026 annahmen2026 haushaltB 406 407 408 10 := by
  decide +kernel

/-- Gegenprobe B12: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 060 € und 4 080 € nirgends. -/
theorem falle_B12_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 406 408 := by
  decide +kernel

/-- Ursache B12: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,10 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B12_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 406 false [22150, 84854, 0, 0, 29600, 18700, 51800, 399096] 296 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 407 false [22350, 85064, 0, 0, 29300, 18400, 51800, 399086] 293 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 406 408 := by
  decide +kernel

/-- Falle B13 (Haushalt B): Brutto 4 090 € → 4 100 €, Netto 3 992,68 € → 3 992,60 € (Verlust 0,08 €, mittlere Grenzbelastung 100,80 %); das Ausgangsnetto wird erst bei 4 110 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B13 : IstFalle rechtsstand2026 annahmen2026 haushaltB 409 410 411 8 := by
  decide +kernel

/-- Gegenprobe B13: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 090 € und 4 110 € nirgends. -/
theorem falle_B13_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 409 411 := by
  decide +kernel

/-- Ursache B13: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,08 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B13_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 409 false [22750, 85482, 0, 0, 28800, 17900, 51800, 399268] 288 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 410 false [22950, 85690, 0, 0, 28500, 17600, 51800, 399260] 285 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 409 411 := by
  decide +kernel

/-- Falle B14 (Haushalt B): Brutto 4 140 € → 4 150 €, Netto 3 995,41 € → 3 995,31 € (Verlust 0,10 €, mittlere Grenzbelastung 101,00 %); das Ausgangsnetto wird erst bei 4 160 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B14 : IstFalle rechtsstand2026 annahmen2026 haushaltB 414 415 416 10 := by
  decide +kernel

/-- Gegenprobe B14: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 140 € und 4 160 € nirgends. -/
theorem falle_B14_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 414 416 := by
  decide +kernel

/-- Ursache B14: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,10 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B14_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 414 false [23733, 86526, 0, 0, 27400, 16600, 51800, 399541] 274 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 415 false [23933, 86736, 0, 0, 27100, 16300, 51800, 399531] 271 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 414 416 := by
  decide +kernel

/-- Falle B15 (Haushalt B): Brutto 4 170 € → 4 180 €, Netto 3 997,13 € → 3 997,05 € (Verlust 0,08 €, mittlere Grenzbelastung 100,80 %); das Ausgangsnetto wird erst bei 4 190 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B15 : IstFalle rechtsstand2026 annahmen2026 haushaltB 417 418 419 8 := by
  decide +kernel

/-- Gegenprobe B15: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 170 € und 4 190 € nirgends. -/
theorem falle_B15_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 417 419 := by
  decide +kernel

/-- Ursache B15: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,08 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B15_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 417 false [24333, 87154, 0, 0, 26600, 15800, 51800, 399713] 266 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 418 false [24533, 87362, 0, 0, 26300, 15500, 51800, 399705] 263 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 417 419 := by
  decide +kernel

/-- Falle B16 (Haushalt B): Brutto 4 200 € → 4 210 €, Netto 3 998,87 € → 3 998,77 € (Verlust 0,10 €, mittlere Grenzbelastung 101,00 %); das Ausgangsnetto wird erst bei 4 230 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B16 : IstFalle rechtsstand2026 annahmen2026 haushaltB 420 421 423 10 := by
  decide +kernel

/-- Gegenprobe B16: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 200 € und 4 230 € nirgends. -/
theorem falle_B16_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 420 423 := by
  decide +kernel

/-- Ursache B16: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,10 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B16_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 420 false [24933, 87780, 0, 0, 25800, 15000, 51800, 399887] 258 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 421 false [25133, 87990, 0, 0, 25500, 14700, 51800, 399877] 255 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 420 423 := by
  decide +kernel

/-- Falle B17 (Haushalt B): Brutto 4 260 € → 4 280 €, Netto 4 002,50 € → 4 002,32 € (Verlust 0,18 €, mittlere Grenzbelastung 100,90 %); das Ausgangsnetto wird erst bei 4 290 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B17 : IstFalle rechtsstand2026 annahmen2026 haushaltB 426 428 429 18 := by
  decide +kernel

/-- Gegenprobe B17: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 260 € und 4 290 € nirgends. -/
theorem falle_B17_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 426 429 := by
  decide +kernel

/-- Ursache B17: Durchgehend Vorrangbereich. Kinderzuschlag (6,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (6,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+4,00 €) und Sozialabgaben (+4,18 €) stärker, als das Brutto steigt (+20 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B17_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 426 false [26116, 89034, 0, 0, 24200, 13400, 51800, 400250] 242 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 427 false [26316, 89244, 0, 0, 23900, 13100, 51800, 400240] 239 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 428 false [26516, 89452, 0, 0, 23600, 12800, 51800, 400232] 236 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 426 429 := by
  decide +kernel

/-- Falle B18 (Haushalt B): Brutto 4 300 € → 4 310 €, Netto 4 004,14 € → 4 004,04 € (Verlust 0,10 €, mittlere Grenzbelastung 101,00 %); das Ausgangsnetto wird erst bei 4 320 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B18 : IstFalle rechtsstand2026 annahmen2026 haushaltB 430 431 432 10 := by
  decide +kernel

/-- Gegenprobe B18: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 300 € und 4 320 € nirgends. -/
theorem falle_B18_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 430 432 := by
  decide +kernel

/-- Ursache B18: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,10 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B18_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 430 false [26916, 89870, 0, 0, 23100, 12300, 51800, 400414] 231 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 431 false [27116, 90080, 0, 0, 22800, 12000, 51800, 400404] 228 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 430 432 := by
  decide +kernel

/-- Falle B19 (Haushalt B): Brutto 4 320 € → 4 330 €, Netto 4 004,96 € → 4 004,86 € (Verlust 0,10 €, mittlere Grenzbelastung 101,00 %); das Ausgangsnetto wird erst bei 4 340 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B19 : IstFalle rechtsstand2026 annahmen2026 haushaltB 432 433 434 10 := by
  decide +kernel

/-- Gegenprobe B19: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 320 € und 4 340 € nirgends. -/
theorem falle_B19_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 432 434 := by
  decide +kernel

/-- Ursache B19: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,10 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B19_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 432 false [27316, 90288, 0, 0, 22500, 11800, 51800, 400496] 225 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 433 false [27516, 90498, 0, 0, 22200, 11500, 51800, 400486] 222 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 432 434 := by
  decide +kernel

/-- Falle B20 (Haushalt B): Brutto 4 340 € → 4 360 €, Netto 4 006,61 € → 4 006,43 € (Verlust 0,18 €, mittlere Grenzbelastung 100,90 %); das Ausgangsnetto wird erst bei 4 370 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B20 : IstFalle rechtsstand2026 annahmen2026 haushaltB 434 436 437 18 := by
  decide +kernel

/-- Gegenprobe B20: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 340 € und 4 370 € nirgends. -/
theorem falle_B20_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 434 437 := by
  decide +kernel

/-- Ursache B20: Durchgehend Vorrangbereich. Kinderzuschlag (6,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (6,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+4,00 €) und Sozialabgaben (+4,18 €) stärker, als das Brutto steigt (+20 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B20_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 434 false [27733, 90706, 0, 0, 22000, 11300, 51800, 400661] 220 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 435 false [27933, 90916, 0, 0, 21700, 11000, 51800, 400651] 217 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 436 false [28133, 91124, 0, 0, 21400, 10700, 51800, 400643] 214 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 434 437 := by
  decide +kernel

/-- Falle B21 (Haushalt B): Brutto 4 380 € → 4 390 €, Netto 4 008,25 € → 4 008,15 € (Verlust 0,10 €, mittlere Grenzbelastung 101,00 %); das Ausgangsnetto wird erst bei 4 400 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B21 : IstFalle rechtsstand2026 annahmen2026 haushaltB 438 439 440 10 := by
  decide +kernel

/-- Gegenprobe B21: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 380 € und 4 400 € nirgends. -/
theorem falle_B21_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 438 440 := by
  decide +kernel

/-- Ursache B21: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,10 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B21_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 438 false [28533, 91542, 0, 0, 20900, 10200, 51800, 400825] 209 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 439 false [28733, 91752, 0, 0, 20600, 9900, 51800, 400815] 206 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 438 440 := by
  decide +kernel

/-- Falle B22 (Haushalt B): Brutto 4 400 € → 4 410 €, Netto 4 009,07 € → 4 008,97 € (Verlust 0,10 €, mittlere Grenzbelastung 101,00 %); das Ausgangsnetto wird erst bei 4 420 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B22 : IstFalle rechtsstand2026 annahmen2026 haushaltB 440 441 442 10 := by
  decide +kernel

/-- Gegenprobe B22: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 400 € und 4 420 € nirgends. -/
theorem falle_B22_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 440 442 := by
  decide +kernel

/-- Ursache B22: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,10 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B22_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 440 false [28933, 91960, 0, 0, 20300, 9700, 51800, 400907] 203 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 441 false [29133, 92170, 0, 0, 20000, 9400, 51800, 400897] 200 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 440 442 := by
  decide +kernel

/-- Falle B23 (Haushalt B): Brutto 4 430 € → 4 450 €, Netto 4 010,79 € → 4 010,44 € (Verlust 0,35 €, mittlere Grenzbelastung 101,75 %); das Ausgangsnetto wird erst bei 4 460 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B23 : IstFalle rechtsstand2026 annahmen2026 haushaltB 443 445 446 35 := by
  decide +kernel

/-- Gegenprobe B23: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 430 € und 4 460 € nirgends. -/
theorem falle_B23_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 443 446 := by
  decide +kernel

/-- Ursache B23: Durchgehend Vorrangbereich. Kinderzuschlag (6,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (6,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+4,17 €) und Sozialabgaben (+4,18 €) stärker, als das Brutto steigt (+20 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B23_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 443 false [29533, 92588, 0, 0, 19500, 8900, 51800, 401079] 195 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 444 false [29733, 92796, 0, 0, 19200, 8600, 51800, 401071] 192 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 445 false [29950, 93006, 0, 0, 18900, 8300, 51800, 401044] 189 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 443 446 := by
  decide +kernel

/-- Falle B24 (Haushalt B): Brutto 4 460 € → 4 480 €, Netto 4 012,36 € → 4 012,18 € (Verlust 0,18 €, mittlere Grenzbelastung 100,90 %); das Ausgangsnetto wird erst bei 4 490 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B24 : IstFalle rechtsstand2026 annahmen2026 haushaltB 446 448 449 18 := by
  decide +kernel

/-- Gegenprobe B24: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 460 € und 4 490 € nirgends. -/
theorem falle_B24_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 446 449 := by
  decide +kernel

/-- Ursache B24: Durchgehend Vorrangbereich. Kinderzuschlag (6,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (6,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+4,00 €) und Sozialabgaben (+4,18 €) stärker, als das Brutto steigt (+20 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B24_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 446 false [30150, 93214, 0, 0, 18700, 8100, 51800, 401236] 187 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 447 false [30350, 93424, 0, 0, 18400, 7800, 51800, 401226] 184 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 448 false [30550, 93632, 0, 0, 18100, 7500, 51800, 401218] 181 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 446 449 := by
  decide +kernel

/-- Falle B25 (Haushalt B): Brutto 4 490 € → 4 500 €, Netto 4 013,08 € → 4 013,00 € (Verlust 0,08 €, mittlere Grenzbelastung 100,80 %); das Ausgangsnetto wird erst bei 4 510 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B25 : IstFalle rechtsstand2026 annahmen2026 haushaltB 449 450 451 8 := by
  decide +kernel

/-- Gegenprobe B25: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 490 € und 4 510 € nirgends. -/
theorem falle_B25_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 449 451 := by
  decide +kernel

/-- Ursache B25: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,08 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B25_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 449 false [30750, 93842, 0, 0, 17800, 7300, 51800, 401308] 178 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 450 false [30950, 94050, 0, 0, 17500, 7000, 51800, 401300] 175 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 449 451 := by
  decide +kernel

/-- Falle B26 (Haushalt B): Brutto 4 520 € → 4 530 €, Netto 4 014,66 € → 4 014,56 € (Verlust 0,10 €, mittlere Grenzbelastung 101,00 %); das Ausgangsnetto wird erst bei 4 540 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B26 : IstFalle rechtsstand2026 annahmen2026 haushaltB 452 453 454 10 := by
  decide +kernel

/-- Gegenprobe B26: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 520 € und 4 540 € nirgends. -/
theorem falle_B26_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 452 454 := by
  decide +kernel

/-- Ursache B26: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,10 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B26_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 452 false [31366, 94468, 0, 0, 17000, 6500, 51800, 401466] 170 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 453 false [31566, 94678, 0, 0, 16700, 6200, 51800, 401456] 167 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 452 454 := by
  decide +kernel

/-- Falle B27 (Haushalt B): Brutto 4 550 € → 4 560 €, Netto 4 016,38 € → 4 016,13 € (Verlust 0,25 €, mittlere Grenzbelastung 102,50 %); das Ausgangsnetto wird erst bei 4 570 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B27 : IstFalle rechtsstand2026 annahmen2026 haushaltB 455 456 457 25 := by
  decide +kernel

/-- Gegenprobe B27: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 550 € und 4 570 € nirgends. -/
theorem falle_B27_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 455 457 := by
  decide +kernel

/-- Ursache B27: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,17 €) und Sozialabgaben (+2,08 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B27_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 455 false [31966, 95096, 0, 0, 16200, 5700, 51800, 401638] 162 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 456 false [32183, 95304, 0, 0, 15900, 5400, 51800, 401613] 159 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 455 457 := by
  decide +kernel

/-- Falle B28 (Haushalt B): Brutto 4 570 € → 4 590 €, Netto 4 017,03 € → 4 016,85 € (Verlust 0,18 €, mittlere Grenzbelastung 100,90 %); das Ausgangsnetto wird erst bei 4 600 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B28 : IstFalle rechtsstand2026 annahmen2026 haushaltB 457 459 460 18 := by
  decide +kernel

/-- Gegenprobe B28: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 570 € und 4 600 € nirgends. -/
theorem falle_B28_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 457 460 := by
  decide +kernel

/-- Ursache B28: Durchgehend Vorrangbereich. Kinderzuschlag (6,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (6,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+4,00 €) und Sozialabgaben (+4,18 €) stärker, als das Brutto steigt (+20 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B28_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 457 false [32383, 95514, 0, 0, 15600, 5200, 51800, 401703] 156 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 458 false [32583, 95722, 0, 0, 15300, 4900, 51800, 401695] 153 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 459 false [32783, 95932, 0, 0, 15000, 4600, 51800, 401685] 150 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 457 460 := by
  decide +kernel

/-- Falle B29 (Haushalt B): Brutto 4 600 € → 4 620 €, Netto 4 018,60 € → 4 018,42 € (Verlust 0,18 €, mittlere Grenzbelastung 100,90 %); das Ausgangsnetto wird erst bei 4 630 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B29 : IstFalle rechtsstand2026 annahmen2026 haushaltB 460 462 463 18 := by
  decide +kernel

/-- Gegenprobe B29: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 600 € und 4 630 € nirgends. -/
theorem falle_B29_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 460 463 := by
  decide +kernel

/-- Ursache B29: Durchgehend Vorrangbereich. Kinderzuschlag (6,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (6,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+4,00 €) und Sozialabgaben (+4,18 €) stärker, als das Brutto steigt (+20 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B29_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 460 false [33000, 96140, 0, 0, 14800, 4400, 51800, 401860] 148 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 461 false [33200, 96350, 0, 0, 14500, 4100, 51800, 401850] 145 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 462 false [33400, 96558, 0, 0, 14200, 3800, 51800, 401842] 142 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 460 463 := by
  decide +kernel

/-- Falle B30 (Haushalt B): Brutto 4 630 € → 4 640 €, Netto 4 019,32 € → 4 019,24 € (Verlust 0,08 €, mittlere Grenzbelastung 100,80 %); das Ausgangsnetto wird erst bei 4 650 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B30 : IstFalle rechtsstand2026 annahmen2026 haushaltB 463 464 465 8 := by
  decide +kernel

/-- Gegenprobe B30: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 630 € und 4 650 € nirgends. -/
theorem falle_B30_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 463 465 := by
  decide +kernel

/-- Ursache B30: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,08 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B30_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 463 false [33600, 96768, 0, 0, 13900, 3600, 51800, 401932] 139 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 464 false [33800, 96976, 0, 0, 13600, 3300, 51800, 401924] 136 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 463 465 := by
  decide +kernel

/-- Falle B31 (Haushalt B): Brutto 4 650 € → 4 670 €, Netto 4 020,98 € → 4 020,63 € (Verlust 0,35 €, mittlere Grenzbelastung 101,75 %); das Ausgangsnetto wird erst bei 4 680 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B31 : IstFalle rechtsstand2026 annahmen2026 haushaltB 465 467 468 35 := by
  decide +kernel

/-- Gegenprobe B31: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 650 € und 4 680 € nirgends. -/
theorem falle_B31_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 465 468 := by
  decide +kernel

/-- Ursache B31: Durchgehend Vorrangbereich. Kinderzuschlag (6,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (6,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+4,17 €) und Sozialabgaben (+4,18 €) stärker, als das Brutto steigt (+20 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B31_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 465 false [34016, 97186, 0, 0, 13400, 3100, 51800, 402098] 134 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 466 false [34216, 97394, 0, 0, 13100, 2800, 51800, 402090] 131 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 467 false [34433, 97604, 0, 0, 12800, 2500, 51800, 402063] 128 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 465 468 := by
  decide +kernel

/-- Falle B32 (Haushalt B): Brutto 4 680 € → 4 690 €, Netto 4 021,55 € → 4 021,45 € (Verlust 0,10 €, mittlere Grenzbelastung 101,00 %); das Ausgangsnetto wird erst bei 4 700 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B32 : IstFalle rechtsstand2026 annahmen2026 haushaltB 468 469 470 10 := by
  decide +kernel

/-- Gegenprobe B32: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 680 € und 4 700 € nirgends. -/
theorem falle_B32_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 468 470 := by
  decide +kernel

/-- Ursache B32: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,10 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B32_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 468 false [34633, 97812, 0, 0, 12500, 2300, 51800, 402155] 125 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 469 false [34833, 98022, 0, 0, 12200, 2000, 51800, 402145] 122 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 468 470 := by
  decide +kernel

/-- Falle B33 (Haushalt B): Brutto 4 710 € → 4 730 €, Netto 4 023,10 € → 4 022,92 € (Verlust 0,18 €, mittlere Grenzbelastung 100,90 %); das Ausgangsnetto wird erst bei 4 740 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B33 : IstFalle rechtsstand2026 annahmen2026 haushaltB 471 473 474 18 := by
  decide +kernel

/-- Gegenprobe B33: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 710 € und 4 740 € nirgends. -/
theorem falle_B33_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 471 474 := by
  decide +kernel

/-- Ursache B33: Durchgehend Vorrangbereich. Kinderzuschlag (6,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (6,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+4,00 €) und Sozialabgaben (+4,18 €) stärker, als das Brutto steigt (+20 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B33_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 471 false [35250, 98440, 0, 0, 11700, 1500, 51800, 402310] 117 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 472 false [35450, 98648, 0, 0, 11400, 1200, 51800, 402302] 114 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 473 false [35650, 98858, 0, 0, 11100, 900, 51800, 402292] 111 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 471 474 := by
  decide +kernel

/-- Falle B34 (Haushalt B): Brutto 4 740 € → 4 750 €, Netto 4 023,68 € → 4 023,58 € (Verlust 0,10 €, mittlere Grenzbelastung 101,00 %); das Ausgangsnetto wird erst bei 4 760 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG; § 6a Abs. 7 BKGG; § 6a Abs. 8 BKGG; § 6a Abs. 3 BKGG). -/
theorem falle_B34 : IstFalle rechtsstand2026 annahmen2026 haushaltB 474 475 476 10 := by
  decide +kernel

/-- Gegenprobe B34: Ohne § 6a Abs. 6 BKGG fällt das Netto von Haushalt B zwischen 4 740 € und 4 760 € nirgends. -/
theorem falle_B34_gegenprobe : MonotonAuf (ohneKizMinderung rechtsstand2026) annahmen2026 haushaltB 474 476 := by
  decide +kernel

/-- Ursache B34: Durchgehend Vorrangbereich. Kinderzuschlag (3,00 € weniger, § 6a Abs. 6 BKGG: 45 % des Elterneinkommens über dem Elternbedarf, Auszahlung auf volle Euro nach § 11 Abs. 2 BKGG) und Wohngeld (3,00 € weniger, § 19 WoGG, Rundung auf volle Euro nach Anlage 3 Nr. 3) sinken zusammen mit Steuern (+2,00 €) und Sozialabgaben (+2,10 €) stärker, als das Brutto steigt (+10 €). Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG, § 6a Abs. 7, 8 BKGG). -/
theorem falle_B34_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 474 false [35866, 99066, 0, 0, 10800, 700, 51800, 402368] 108 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 475 false [36066, 99276, 0, 0, 10500, 400, 51800, 402358] 105 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 474 476 := by
  decide +kernel

/-- Falle B35 (Haushalt B): Brutto 5 080 € → 5 090 €, Netto 4 117,78 € → 4 112,52 € (Verlust 5,26 €, mittlere Grenzbelastung 152,60 %); das Ausgangsnetto wird erst bei 5 100 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG). -/
theorem falle_B35 : IstFalle rechtsstand2026 annahmen2026 haushaltB 508 509 510 526 := by
  decide +kernel

/-- Gegenprobe B35: Ohne § 21 Nr. 1 WoGG fällt das Netto von Haushalt B zwischen 5 080 € und 5 100 € nirgends. -/
theorem falle_B35_gegenprobe : MonotonAuf (ohneWoggMindestbetrag rechtsstand2026) annahmen2026 haushaltB 508 510 := by
  decide +kernel

/-- Ursache B35: Das Wohngeld fällt von 11,00 € auf 0 €, weil der errechnete Betrag (8 €) unter 10 € liegt (§ 21 Nr. 1 WoGG); Steuern und Sozialabgaben steigen weiter. Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG). -/
theorem falle_B35_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltB 508 false [42950, 106172, 0, 0, 1100, 0, 51800, 411778] 11 ∧
    Befund rechtsstand2026 annahmen2026 haushaltB 509 false [43166, 106382, 0, 0, 0, 0, 51800, 411252] 8 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltB 508 510 := by
  decide +kernel

/-- Prüfsumme über alle 601 × 9 Gitterwerte von Haushalt C (bitgleich mit Rust; vollständige Tabellen mit Kernel-Beweis in `LeanRecht.Transfer.Gitter2026`). -/
theorem gitter_pruefsumme_C : pruefsumme (gitter rechtsstand2026 annahmen2026 haushaltC) = 1785961274445216379 := by
  decide +kernel

/-- Vollständigkeit für Haushalt C: Jeder 10-€-Schritt mit sinkendem Netto liegt in einer der aufgeführten Fallen `[von, ende)`. -/
theorem fallen_vollstaendig_C : FallenVollstaendig rechtsstand2026 annahmen2026 haushaltC [(0, 3), (226, 228)] := by
  decide +kernel

/-- Falle C1 (Haushalt C): Brutto 0 € → 10 €, Netto 1 113,00 € → 1 091,95 € (Verlust 21,05 €, mittlere Grenzbelastung 310,50 %); das Ausgangsnetto wird erst bei 30 € wieder erreicht. Einordnung: bedingt (§ 6 Abs. 1b SGB VI). -/
theorem falle_C1 : IstFalle rechtsstand2026 annahmen2026 haushaltC 0 1 3 2105 := by
  decide +kernel

/-- Gegenprobe C1: Ohne § 163 Abs. 8 SGB VI fällt das Netto von Haushalt C zwischen 0 € und 30 € nirgends. -/
theorem falle_C1_gegenprobe : MonotonAuf (ohneMinijobMindestbemessung rechtsstand2026) annahmen2026 haushaltC 0 3 := by
  decide +kernel

/-- Ursache C1: Im Minijob bemisst sich die Rentenversicherung mindestens nach 175 € (§ 163 Abs. 8 SGB VI); der Arbeitgeber trägt nur 15 % des tatsächlichen Entgelts (§ 168 Abs. 1 Nr. 1b SGB VI). Bei 10 € Brutto zahlt der Haushalt daher 31,05 € Rentenbeitrag; das Grundsicherungsgeld gleicht das nicht aus, weil das anzurechnende Einkommen nicht unter 0 sinkt (§ 11b Abs. 1 S. 1 Nr. 2 SGB II). Nur ohne Befreiungsantrag nach § 6 Abs. 1b SGB VI. -/
theorem falle_C1_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltC 0 true [0, 0, 111300, 0, 0, 0, 0, 111300] 524 ∧
    Befund rechtsstand2026 annahmen2026 haushaltC 1 true [0, 3105, 111300, 0, 0, 0, 0, 109195] 524 := by
  decide +kernel

/-- Falle C2 (Haushalt C): Brutto 2 260 € → 2 270 €, Netto 1 640,29 € → 1 635,11 € (Verlust 5,18 €, mittlere Grenzbelastung 151,80 %); das Ausgangsnetto wird erst bei 2 280 € wieder erreicht. Einordnung: neubewilligungsvergleich (§ 27 Abs. 2 WoGG). -/
theorem falle_C2 : IstFalle rechtsstand2026 annahmen2026 haushaltC 226 227 228 518 := by
  decide +kernel

/-- Gegenprobe C2: Ohne § 21 Nr. 1 WoGG fällt das Netto von Haushalt C zwischen 2 260 € und 2 280 € nirgends. -/
theorem falle_C2_gegenprobe : MonotonAuf (ohneWoggMindestbetrag rechtsstand2026) annahmen2026 haushaltC 226 228 := by
  decide +kernel

/-- Ursache C2: Das Wohngeld fällt von 11,00 € auf 0 €, weil der errechnete Betrag (7 €) unter 10 € liegt (§ 21 Nr. 1 WoGG); Steuern und Sozialabgaben steigen weiter. Vergleich zweier Neubewilligungen (§ 27 Abs. 2 WoGG). -/
theorem falle_C2_ursache :
    Befund rechtsstand2026 annahmen2026 haushaltC 226 false [13916, 49155, 0, 0, 1100, 0, 0, 164029] 11 ∧
    Befund rechtsstand2026 annahmen2026 haushaltC 227 false [14116, 49373, 0, 0, 0, 0, 0, 163511] 7 ∧
    VorrangAuf rechtsstand2026 annahmen2026 haushaltC 226 228 := by
  decide +kernel

end System2026

/-! ## Axiomprüfung

Jedes Theorem dieses Moduls hängt höchstens von den Standardaxiomen `propext`, `Classical.choice`
und `Quot.sound` ab (kein `sorryAx`, kein `Lean.ofReduceBool` aus kompilierter Auswertung, keine
eigenen Axiome). `#guard_msgs` lässt die Prüfung fehlschlagen, sobald sich eine Abhängigkeit ändert. -/

/-- info: 'LeanRecht.Transfer.IstFalle.netto_sinkt' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms IstFalle.netto_sinkt

/-- info: 'LeanRecht.Transfer.estTarif_zonen' depends on axioms: [propext, Quot.sound] -/
#guard_msgs in
#print axioms estTarif_zonen

/-- info: 'LeanRecht.Transfer.quad_succ' depends on axioms: [propext, Quot.sound] -/
#guard_msgs in
#print axioms quad_succ

/-- info: 'LeanRecht.Transfer.estTarif_schritt' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms estTarif_schritt

/-- info: 'LeanRecht.Transfer.estTarif_monoton' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms estTarif_monoton

/-- info: 'LeanRecht.Transfer.estTarif_lipschitz' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms estTarif_lipschitz

/-- info: 'LeanRecht.Transfer.estSplitting_monoton' depends on axioms: [propext, Classical.choice, Quot.sound] -/
#guard_msgs in
#print axioms estSplitting_monoton

/-- info: 'LeanRecht.Transfer.estTarif_an_den_grenzen' does not depend on any axioms -/
#guard_msgs in
#print axioms estTarif_an_den_grenzen

/-- info: 'LeanRecht.Transfer.estTarif_anschluss' does not depend on any axioms -/
#guard_msgs in
#print axioms estTarif_anschluss

/-- info: 'LeanRecht.Transfer.rdiv_monoton' depends on axioms: [propext] -/
#guard_msgs in
#print axioms rdiv_monoton

/-- info: 'LeanRecht.Transfer.absetzbetraege_monoton' depends on axioms: [propext, Quot.sound] -/
#guard_msgs in
#print axioms absetzbetraege_monoton

/-- info: 'LeanRecht.Transfer.regimewechsel_ohne_sofortzuschlag' depends on axioms: [propext, Quot.sound] -/
#guard_msgs in
#print axioms regimewechsel_ohne_sofortzuschlag

/-- info: 'LeanRecht.Transfer.kinderzuschlag_volle_euro' depends on axioms: [propext] -/
#guard_msgs in
#print axioms kinderzuschlag_volle_euro

/-- info: 'LeanRecht.Transfer.kiz_rundung_50_cent' does not depend on any axioms -/
#guard_msgs in
#print axioms kiz_rundung_50_cent

/-- info: 'LeanRecht.Transfer.kizWohnanteil_tabelle_emb12' depends on axioms: [propext] -/
#guard_msgs in
#print axioms kizWohnanteil_tabelle_emb12

/-- info: 'LeanRecht.Transfer.uebergangsbereich_2026' does not depend on any axioms -/
#guard_msgs in
#print axioms uebergangsbereich_2026

/-- info: 'LeanRecht.Transfer.pv_uebergangsbereich_1500' does not depend on any axioms -/
#guard_msgs in
#print axioms pv_uebergangsbereich_1500

/-- info: 'LeanRecht.Transfer.gitter_pruefsumme_A' depends on axioms: [propext] -/
#guard_msgs in
#print axioms gitter_pruefsumme_A

/-- info: 'LeanRecht.Transfer.fallen_vollstaendig_A' depends on axioms: [propext] -/
#guard_msgs in
#print axioms fallen_vollstaendig_A

/-- info: 'LeanRecht.Transfer.falle_A1' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A1

/-- info: 'LeanRecht.Transfer.falle_A1_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A1_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_A1_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A1_ursache

/-- info: 'LeanRecht.Transfer.falle_A2' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A2

/-- info: 'LeanRecht.Transfer.falle_A2_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A2_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_A2_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A2_ursache

/-- info: 'LeanRecht.Transfer.falle_A3' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A3

/-- info: 'LeanRecht.Transfer.falle_A3_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A3_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_A3_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A3_ursache

/-- info: 'LeanRecht.Transfer.falle_A4' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A4

/-- info: 'LeanRecht.Transfer.falle_A4_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A4_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_A4_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A4_ursache

/-- info: 'LeanRecht.Transfer.falle_A5' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A5

/-- info: 'LeanRecht.Transfer.falle_A5_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A5_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_A5_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A5_ursache

/-- info: 'LeanRecht.Transfer.falle_A6' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A6

/-- info: 'LeanRecht.Transfer.falle_A6_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A6_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_A6_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_A6_ursache

/-- info: 'LeanRecht.Transfer.gitter_pruefsumme_B' depends on axioms: [propext] -/
#guard_msgs in
#print axioms gitter_pruefsumme_B

/-- info: 'LeanRecht.Transfer.fallen_vollstaendig_B' depends on axioms: [propext] -/
#guard_msgs in
#print axioms fallen_vollstaendig_B

/-- info: 'LeanRecht.Transfer.falle_B1' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B1

/-- info: 'LeanRecht.Transfer.falle_B1_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B1_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B1_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B1_ursache

/-- info: 'LeanRecht.Transfer.falle_B2' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B2

/-- info: 'LeanRecht.Transfer.falle_B2_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B2_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B2_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B2_ursache

/-- info: 'LeanRecht.Transfer.falle_B3' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B3

/-- info: 'LeanRecht.Transfer.falle_B3_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B3_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B3_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B3_ursache

/-- info: 'LeanRecht.Transfer.falle_B4' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B4

/-- info: 'LeanRecht.Transfer.falle_B4_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B4_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B4_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B4_ursache

/-- info: 'LeanRecht.Transfer.falle_B5' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B5

/-- info: 'LeanRecht.Transfer.falle_B5_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B5_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B5_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B5_ursache

/-- info: 'LeanRecht.Transfer.falle_B6' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B6

/-- info: 'LeanRecht.Transfer.falle_B6_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B6_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B6_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B6_ursache

/-- info: 'LeanRecht.Transfer.falle_B7' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B7

/-- info: 'LeanRecht.Transfer.falle_B7_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B7_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B7_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B7_ursache

/-- info: 'LeanRecht.Transfer.falle_B8' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B8

/-- info: 'LeanRecht.Transfer.falle_B8_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B8_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B8_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B8_ursache

/-- info: 'LeanRecht.Transfer.falle_B9' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B9

/-- info: 'LeanRecht.Transfer.falle_B9_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B9_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B9_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B9_ursache

/-- info: 'LeanRecht.Transfer.falle_B10' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B10

/-- info: 'LeanRecht.Transfer.falle_B10_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B10_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B10_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B10_ursache

/-- info: 'LeanRecht.Transfer.falle_B11' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B11

/-- info: 'LeanRecht.Transfer.falle_B11_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B11_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B11_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B11_ursache

/-- info: 'LeanRecht.Transfer.falle_B12' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B12

/-- info: 'LeanRecht.Transfer.falle_B12_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B12_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B12_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B12_ursache

/-- info: 'LeanRecht.Transfer.falle_B13' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B13

/-- info: 'LeanRecht.Transfer.falle_B13_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B13_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B13_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B13_ursache

/-- info: 'LeanRecht.Transfer.falle_B14' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B14

/-- info: 'LeanRecht.Transfer.falle_B14_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B14_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B14_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B14_ursache

/-- info: 'LeanRecht.Transfer.falle_B15' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B15

/-- info: 'LeanRecht.Transfer.falle_B15_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B15_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B15_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B15_ursache

/-- info: 'LeanRecht.Transfer.falle_B16' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B16

/-- info: 'LeanRecht.Transfer.falle_B16_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B16_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B16_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B16_ursache

/-- info: 'LeanRecht.Transfer.falle_B17' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B17

/-- info: 'LeanRecht.Transfer.falle_B17_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B17_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B17_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B17_ursache

/-- info: 'LeanRecht.Transfer.falle_B18' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B18

/-- info: 'LeanRecht.Transfer.falle_B18_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B18_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B18_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B18_ursache

/-- info: 'LeanRecht.Transfer.falle_B19' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B19

/-- info: 'LeanRecht.Transfer.falle_B19_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B19_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B19_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B19_ursache

/-- info: 'LeanRecht.Transfer.falle_B20' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B20

/-- info: 'LeanRecht.Transfer.falle_B20_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B20_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B20_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B20_ursache

/-- info: 'LeanRecht.Transfer.falle_B21' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B21

/-- info: 'LeanRecht.Transfer.falle_B21_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B21_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B21_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B21_ursache

/-- info: 'LeanRecht.Transfer.falle_B22' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B22

/-- info: 'LeanRecht.Transfer.falle_B22_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B22_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B22_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B22_ursache

/-- info: 'LeanRecht.Transfer.falle_B23' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B23

/-- info: 'LeanRecht.Transfer.falle_B23_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B23_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B23_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B23_ursache

/-- info: 'LeanRecht.Transfer.falle_B24' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B24

/-- info: 'LeanRecht.Transfer.falle_B24_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B24_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B24_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B24_ursache

/-- info: 'LeanRecht.Transfer.falle_B25' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B25

/-- info: 'LeanRecht.Transfer.falle_B25_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B25_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B25_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B25_ursache

/-- info: 'LeanRecht.Transfer.falle_B26' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B26

/-- info: 'LeanRecht.Transfer.falle_B26_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B26_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B26_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B26_ursache

/-- info: 'LeanRecht.Transfer.falle_B27' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B27

/-- info: 'LeanRecht.Transfer.falle_B27_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B27_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B27_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B27_ursache

/-- info: 'LeanRecht.Transfer.falle_B28' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B28

/-- info: 'LeanRecht.Transfer.falle_B28_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B28_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B28_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B28_ursache

/-- info: 'LeanRecht.Transfer.falle_B29' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B29

/-- info: 'LeanRecht.Transfer.falle_B29_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B29_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B29_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B29_ursache

/-- info: 'LeanRecht.Transfer.falle_B30' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B30

/-- info: 'LeanRecht.Transfer.falle_B30_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B30_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B30_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B30_ursache

/-- info: 'LeanRecht.Transfer.falle_B31' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B31

/-- info: 'LeanRecht.Transfer.falle_B31_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B31_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B31_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B31_ursache

/-- info: 'LeanRecht.Transfer.falle_B32' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B32

/-- info: 'LeanRecht.Transfer.falle_B32_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B32_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B32_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B32_ursache

/-- info: 'LeanRecht.Transfer.falle_B33' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B33

/-- info: 'LeanRecht.Transfer.falle_B33_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B33_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B33_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B33_ursache

/-- info: 'LeanRecht.Transfer.falle_B34' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B34

/-- info: 'LeanRecht.Transfer.falle_B34_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B34_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B34_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B34_ursache

/-- info: 'LeanRecht.Transfer.falle_B35' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B35

/-- info: 'LeanRecht.Transfer.falle_B35_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B35_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_B35_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_B35_ursache

/-- info: 'LeanRecht.Transfer.gitter_pruefsumme_C' depends on axioms: [propext] -/
#guard_msgs in
#print axioms gitter_pruefsumme_C

/-- info: 'LeanRecht.Transfer.fallen_vollstaendig_C' depends on axioms: [propext] -/
#guard_msgs in
#print axioms fallen_vollstaendig_C

/-- info: 'LeanRecht.Transfer.falle_C1' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_C1

/-- info: 'LeanRecht.Transfer.falle_C1_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_C1_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_C1_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_C1_ursache

/-- info: 'LeanRecht.Transfer.falle_C2' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_C2

/-- info: 'LeanRecht.Transfer.falle_C2_gegenprobe' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_C2_gegenprobe

/-- info: 'LeanRecht.Transfer.falle_C2_ursache' depends on axioms: [propext] -/
#guard_msgs in
#print axioms falle_C2_ursache

end LeanRecht.Transfer
