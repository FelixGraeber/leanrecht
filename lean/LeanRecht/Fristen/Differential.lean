import LeanRecht.Fristen.Bgb187

/-!
# LeanRecht.Fristen.Differential

Flächenabgleich Lean ↔ Rust. Beide Seiten berechnen dieselbe Prüfsumme über

* jeden Tag 1990-01-01 … 2040-12-31: Datum, Wochentag (`kalenderPruefsumme`),
* jedes Jahr 1583 … 4099: Ostersonntag (`osterPruefsumme`),
* 20 Orte (16 Länder, 4 kommunale Zusätze) × jeden Tag 2024–2030: Feiertag und nächster
  Werktag (`feiertagPruefsumme`),
* 20 Orte × jeder Ankertag 2026 × 2 Fristarten × 6 Dauern: rohes Fristende und Fristende nach
  § 108 Abs. 3 AO (`fristPruefsumme`; die Gleichheit der vier Rechtsgebiete ist allgemein
  bewiesen, `rechtsgebiete_paritaet`).

`tests/differential.rs` liest die Konstanten unten aus dieser Datei und vergleicht sie mit den
Rust-Werten; ein unabhängiges Python-Orakel (`crates/leanrecht-fristen/orakel/orakel.py`)
rechnet sie ein drittes Mal nach.

* `#guard` wertet alle vier Summen mit Lean aus und lässt die Datei bei Abweichung scheitern.
* Kalender- und Oster-Prüfsumme sind zusätzlich Kernel-Sätze (`decide +kernel`, zusammen
  etwa 8 s). Für Feiertags- und Fristsumme kostet der Kernel 78 s bzw. mehr als 100 s; dort
  bleibt es bei `#guard`, die Einzelfälle sind in `Faelle.lean` je per Kernel bewiesen.
-/

namespace LeanRecht.Fristen.Differential

open LeanRecht.Fristen

/-- Polynomielle Mischfunktion modulo der Mersenne-Primzahl 2^61 - 1. -/
def mische (h v : Nat) : Nat := (h * 1000003 + v) % 2305843009213693951

def pruefOrte : List Ort :=
  Bundesland.alle.map Ort.nurLand ++
    [{ land := .BY, mariaeHimmelfahrt := true },
     { land := .BY, mariaeHimmelfahrt := true, friedensfest := true },
     { land := .SN, fronleichnam := true },
     { land := .TH, fronleichnam := true }]

def tageBereich (von bis : Datum) : List Nat :=
  (List.range (zuTagen bis + 1 - zuTagen von)).map (· + zuTagen von)

def kalenderPruefsumme : Nat :=
  (tageBereich ⟨1990, 1, 1⟩ ⟨2040, 12, 31⟩).foldl (fun h z =>
    let d := vonTagen z
    mische (mische (mische (mische h d.jahr) d.monat) d.tag) (wochentagNr z)) 0

def osterPruefsumme : Nat :=
  ((List.range (4100 - 1583)).map (· + 1583)).foldl (fun h y => mische h (osterTage y)) 0

def feiertagPruefsumme : Nat :=
  let tage := tageBereich ⟨2024, 1, 1⟩ ⟨2030, 12, 31⟩
  pruefOrte.foldl (fun h o =>
    tage.foldl (fun h z =>
      mische (mische h (if istFeiertag o z then 1 else 0)) (naechsterWerktag o z - z)) h) 0

def pruefDauern : List Dauer :=
  [.tage 1, .tage 14, .wochen 2, .monate 1, .monate 3, .jahre 1]

def fristPruefsumme : Nat :=
  let anker := (tageBereich ⟨2026, 1, 1⟩ ⟨2026, 12, 31⟩).map vonTagen
  pruefOrte.foldl (fun h o =>
    anker.foldl (fun h d =>
      [FristArt.ereignisfrist, .beginnfrist].foldl (fun h art =>
        pruefDauern.foldl (fun h dauer =>
          let a : Anfrage := ⟨.AO, art, d, dauer, o, true, false, false⟩
          mische (mische h a.roh) (fristende a)) h) h) h) 0

#guard kalenderPruefsumme = 1239794341817740882
#guard osterPruefsumme = 909008883490357668
#guard feiertagPruefsumme = 1620035056691674125
#guard fristPruefsumme = 817052673061636583

/-- Kernel-Beweis der Kalender-Prüfsumme 1990–2040 (derselbe Wert wie im Rust-Spiegel). -/
theorem kalenderPruefsumme_kernel : kalenderPruefsumme = 1239794341817740882 := by
  decide +kernel

/-- Kernel-Beweis der Oster-Prüfsumme 1583–4099 (derselbe Wert wie im Rust-Spiegel). -/
theorem osterPruefsumme_kernel : osterPruefsumme = 909008883490357668 := by
  decide +kernel

end LeanRecht.Fristen.Differential
