import LeanRecht

/-!
# Achsenprüfung über das ganze Projekt

`#leanrecht_audit` geht jedes Modul `LeanRecht.*` durch, das `LeanRecht.lean` importiert, und
fragt den Kernel für **jeden** Satz nach den transitiv benutzten Achsen (`Lean.collectAxioms`,
dasselbe wie `#print axioms`): für die Sätze aus dem Quelltext, für automatisch erzeugte
(`injEq`, `sizeOf_spec`, Gleichungslemmas) und für interne Hilfssätze. Die Prüfung scheitert,
sobald

* ein Modul unter `LeanRecht` eine eigene Achse deklariert,
* ein Satz eine Achse außer `propext`, `Classical.choice` und `Quot.sound` benutzt
  (`sorryAx` für `sorry`/`admit`, `Lean.ofReduceBool` für `native_decide`,
  `Lean.trustCompiler`, …),
* oder ein Modul, das `scripts/audit.sh` im Quelltext findet, nicht importiert ist.

Die Satzliste mit den Achsen je Satz schreibt sie nach `.lake/audit/achsen.tsv`.
-/

open Lean Elab Command

namespace LeanRechtAudit

def erlaubteAchsen : List Name := [``propext, ``Classical.choice, ``Quot.sound]

elab "#leanrecht_audit" : command => do
  let env ← getEnv
  let mut module : Nat := 0
  let mut saetze : Nat := 0
  let mut quelltext : Nat := 0
  let mut hilfssaetze : Nat := 0
  let mut ohneAchsen : Nat := 0
  let mut verstoesse : Array String := #[]
  let mut tsv : Array String := #["modul\tsatz\tquelltext\tachsen"]
  let mut zeilen : Array String := #[]
  for (modul, daten) in env.header.moduleNames.zip env.header.moduleData do
    unless (`LeanRecht).isPrefixOf modul do continue
    module := module + 1
    let mut mSaetze : Nat := 0
    let mut mQuelle : Nat := 0
    let mut mOhne : Nat := 0
    for name in daten.constNames do
      match env.find? name with
      | some (.axiomInfo _) =>
        verstoesse := verstoesse.push s!"{modul}: eigene Achse {name}"
      | some (.thmInfo _) =>
        let achsen ← liftCoreM (collectAxioms name)
        for a in achsen do
          unless erlaubteAchsen.contains a do
            verstoesse := verstoesse.push s!"{name} benutzt {a}"
        if name.isInternal then
          hilfssaetze := hilfssaetze + 1
        else
          mSaetze := mSaetze + 1
          -- Sätze aus dem Quelltext tragen eine Deklarationsposition; automatisch erzeugte
          -- (`injEq`, `sizeOf_spec`, Gleichungslemmas `eq_n`) nicht.
          let quelle := (← liftCoreM (findDeclarationRanges? name)).isSome
          if quelle then
            mQuelle := mQuelle + 1
            if achsen.isEmpty then mOhne := mOhne + 1
          let liste := ", ".intercalate (achsen.toList.map toString)
          tsv := tsv.push s!"{modul}\t{name}\t{if quelle then "ja" else "nein"}\t{liste}"
      | _ => pure ()
    saetze := saetze + mSaetze
    quelltext := quelltext + mQuelle
    ohneAchsen := ohneAchsen + mOhne
    if mSaetze > 0 then
      zeilen := zeilen.push
        s!"  {modul}: {mQuelle} Sätze aus dem Quelltext ({mOhne} ohne Achsen), \
          {mSaetze - mQuelle} erzeugte"
  if module == 0 || saetze == 0 then
    throwError "keine Module oder Sätze unter LeanRecht gefunden"
  unless verstoesse.isEmpty do
    throwError "AUDIT FAIL:\n{"\n".intercalate verstoesse.toList}"
  IO.FS.createDirAll ".lake/audit"
  IO.FS.writeFile ".lake/audit/achsen.tsv" ("\n".intercalate tsv.toList ++ "\n")
  let module_ := ", ".intercalate
    (env.header.moduleNames.filter (`LeanRecht).isPrefixOf |>.toList.map toString)
  logInfo m!"{"\n".intercalate zeilen.toList}\nAUDIT MODULE {module_}\n\
    AUDIT PASS module={module} quelltext={quelltext} ohne_achsen={ohneAchsen} \
    standardachsen={quelltext - ohneAchsen} erzeugt={saetze - quelltext} hilfssaetze={hilfssaetze}"

end LeanRechtAudit

#leanrecht_audit
