import Lean
import LeanRecht.Fristen.Kalender
import LeanRecht.Fristen.Feiertage
import LeanRecht.Fristen.Bgb187
import LeanRecht.Fristen.Differential
import LeanRecht.Fristen.Faelle

/-!
# LeanRecht.Fristen

Verifizierter Fristenkern: §§ 187–193 BGB, § 108 AO, § 222 ZPO, § 31 VwVfG und die
gesetzlichen Feiertage aller 16 Länder.

| Modul | Inhalt |
|---|---|
| `Kalender` | proleptisch-gregorianischer Kalender, Tageszahl-Bijektion, Wochentag, Ostersonntag |
| `Feiertage` | Feiertagsregeln je Land und Gemeinde, Werktag binnen neun Tagen |
| `Bgb187` | Fristbeginn, Fristende, Werktagsregeln, Bekanntgabefiktion |
| `Differential` | Flächenprüfsummen für den Abgleich mit dem Rust-Spiegel |
| `Faelle` | aus der Rust-Falltabelle erzeugte Grenzfälle, je ein Kernel-Beweis |

Der Rust-Spiegel liegt in `crates/leanrecht-fristen`; `fristen-verify` schreibt den Bericht
`results/fristen_verify.json`.

## Achsenprüfung

`#pruefe_fristen_achsen` geht jede Konstante der Module `LeanRecht.Fristen.*` durch, sammelt für
jeden Satz die transitiv benutzten Achsen (`Lean.collectAxioms`) und bricht die Elaboration
dieser Datei mit einem Fehler ab, sobald eine Achse außer `propext`, `Classical.choice` und
`Quot.sound` auftaucht. Unvollständige Beweise (`sorryAx`) und compilergestützte Entscheidungen
erscheinen dort als zusätzliche Achsen und lassen die Datei scheitern.
-/

namespace LeanRecht.Fristen.Pruefung

open Lean Elab Command

/-- Die drei Standardachsen des Lean-Kerns. -/
def erlaubteAchsen : List Name := [``propext, ``Classical.choice, ``Quot.sound]

/-- Prüft alle Sätze der Module `LeanRecht.Fristen.*` auf ihre Achsen. -/
elab "#pruefe_fristen_achsen" : command => do
  let env ← getEnv
  let mut saetze : Nat := 0
  let mut ohneAchsen : Nat := 0
  let mut verstoesse : Array String := #[]
  for (modul, daten) in env.header.moduleNames.zip env.header.moduleData do
    unless (`LeanRecht.Fristen).isPrefixOf modul do continue
    for name in daten.constNames do
      let some (.thmInfo _) := env.find? name | continue
      saetze := saetze + 1
      let achsen ← liftCoreM (collectAxioms name)
      if achsen.isEmpty then ohneAchsen := ohneAchsen + 1
      for a in achsen do
        unless erlaubteAchsen.contains a do
          verstoesse := verstoesse.push s!"{name} benutzt {a}"
  if saetze == 0 then
    throwError "keine Sätze unter LeanRecht.Fristen gefunden"
  unless verstoesse.isEmpty do
    throwError "unzulässige Achsen:\n{String.intercalate "\n" verstoesse.toList}"
  logInfo m!"{saetze} Sätze in LeanRecht.Fristen.* geprüft ({ohneAchsen} ganz ohne Achsen); \
    benutzte Achsen ⊆ [propext, Classical.choice, Quot.sound]"

end LeanRecht.Fristen.Pruefung

#pruefe_fristen_achsen

/-! Die geforderten Hauptsätze mit ihren Achsen. -/

section Hauptsaetze

open LeanRecht.Fristen

#print axioms zuTagen_vonTagen
#print axioms vonTagen_zuTagen
#print axioms ostersonntag_ist_sonntag
#print axioms ostersonntag_2024_bis_2030
#print axioms werktag_binnen_neun_tagen
#print axioms fristende_nie_wochenende_oder_feiertag
#print axioms ereignis_vs_beginn_unterschied
#print axioms monatsende_kappung_2026_und_2024
#print axioms bundesland_divergenz_beweis
#print axioms bekanntgabe_postmodg_stichtag
#print axioms feiertage_2026_brandenburg
#print axioms berlin_17_juni_2028
#print axioms kommunale_divergenz_bayern
#print axioms Faelle.fall_R04
#print axioms Differential.kalenderPruefsumme_kernel
#print axioms Differential.osterPruefsumme_kernel

end Hauptsaetze
