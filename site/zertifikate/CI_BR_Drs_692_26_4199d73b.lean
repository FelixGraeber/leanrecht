-- leanrecht:generated (ci-lint) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# CI-Lint: BR-Drs. 692/26

Gesetz für mehr Gerechtigkeit durch die Stärkung der Zollverwaltung und die Bekämpfung der Finanzkriminalität (Gesetzesbeschluss des Deutschen Bundestages vom 12. November 2026)

* Entwurf: `fixtures/br_drs_692_26_hdr.txt` (hdr-prosa, SHA-256 `22b8618c911a8154f36b641966b22882094f9d14eda9967688b8eb53e1d84747`)
* Quelle: https://dserver.bundestag.de/brd/2026/0692-26.pdf (SHA-256 `6810cb23dc066047737877eac7b67894a398979d10c016793c853c287fe68380`, abgerufen 2026-12-09)
* Hinweis: Aus HdR-Prosa kompiliert (leanrecht hdr): 3 Artikel, 2 Befehle, davon 0 nicht unterstützt; 3 Auslassungen im Auszug. Auszug: Gesetzestitel, Art. 10 (S. 68), Art. 19 Eingangssatz (S. 92) und Nr. 30 (S. 104), Art. 26 (S. 206–207); Auslassungen als Zeile „[…]“
* Korpus: 6153 Dokumente; Lean-Stand: 2 Gesetze, 38 verfolgte Verweise
* Ergebnis ci-lint: 1 behobene Bestandsfehler, 0 neu eingeführte Fehler, 3 unentscheidbar → bestanden
* Annahme: Stichtage: „Tag nach der Verkündung“ zuerst, dann weitere verkündungsabhängige Tage in Textreihenfolge, dann feste Daten chronologisch (Annahme: Verkündung vor dem ersten festen Datum).
* Annahme: Alle Artikel desselben Stichtags werden gemeinsam angewendet, bevor geprüft wird; ereignisabhängige oder unlesbare Inkrafttretensregeln werden nie angewendet (unentscheidbar).
* Annahme: Fehler sind Verweise mit Status ZielFehlt oder ZielAufgehoben; Datenlage offen (unvollständige Dokumente, statische Verweise, Satzebene) zählt nie als Fehler.
* Annahme: Rückwärtsprüfung: Vorfilter über alle Namen und Abkürzungen der Zielgesetze aus der Registry; Einheiten ohne Treffer können die Zielgesetze nicht zitieren.

Die Sätze `stichtagN_behoben` / `stichtagN_neu` lässt Lean selbst ausrechnen: `anwendeBatch` wendet die Befehle stichtagsweise an, `behoben`/`neuGebrochen` vergleichen die gebrochenen Verweise vor und nach dem Stichtag. `decide +kernel` lässt allein den Lean-Kernel auswerten (keine Compiler-Auswertung, keine zusätzlichen Axiome).
-/

namespace LeanRecht.Certs.CI_BR_Drs_692_26_4199d73b
open LeanRecht

def tag1 : String := "Tag nach der Verkündung"

/-- AO 1977 (data/gii/xml/ao_1977/BJNR006130976.xml, SHA-256 `01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597`, Stand: Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;) -/
def dok_ao_1977 : DokumentIndex :=
  { bjnrDoknr := "BJNR006130976"
    giiSlug := "ao_1977"
    sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht", status := .unbekannt },
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 2a" },
      { enbez := "§ 3" },
      { enbez := "§ 4" },
      { enbez := "§ 5" },
      { enbez := "§ 6" },
      { enbez := "§ 7" },
      { enbez := "§ 8" },
      { enbez := "§ 9" },
      { enbez := "§ 10" },
      { enbez := "§ 11" },
      { enbez := "§ 12" },
      { enbez := "§ 13" },
      { enbez := "§ 14" },
      { enbez := "§ 14a" },
      { enbez := "§ 14b" },
      { enbez := "§ 15" },
      { enbez := "§ 16" },
      { enbez := "§ 17" },
      { enbez := "§ 18" },
      { enbez := "§ 19" },
      { enbez := "§ 20" },
      { enbez := "§ 20a" },
      { enbez := "§ 21" },
      { enbez := "§ 22" },
      { enbez := "§ 22a" },
      { enbez := "§ 23" },
      { enbez := "§ 24" },
      { enbez := "§ 25" },
      { enbez := "§ 26" },
      { enbez := "§ 27" },
      { enbez := "§ 28" },
      { enbez := "§ 29" },
      { enbez := "§ 29a" },
      { enbez := "§ 29b" },
      { enbez := "§ 29c" },
      { enbez := "§ 30", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2", nummern := [
          { label := "1", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }] },
          { label := "2" },
          { label := "3" }] },
        { label := "3", nummern := [
          { label := "1" },
          { label := "1a" },
          { label := "2" },
          { label := "3" }] },
        { label := "4", nummern := [
          { label := "1" },
          { label := "1a" },
          { label := "1b" },
          { label := "2" },
          { label := "2a" },
          { label := "2b" },
          { label := "2c" },
          { label := "2d" },
          { label := "3" },
          { label := "4", buchstaben := [{ label := "a" }, { label := "b" }] },
          { label := "5", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }] },
          { label := "6" }] },
        { label := "5" },
        { label := "6" },
        { label := "7", status := .weggefallen },
        { label := "8" },
        { label := "9" },
        { label := "10" },
        { label := "11", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" }] }] },
      { enbez := "§ 31" },
      { enbez := "§ 31a" },
      { enbez := "§ 31b", gliederungBekannt := true, absaetze := [
        { label := "1", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5" }] },
        { label := "2", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "2a", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "2b", status := .weggefallen },
        { label := "3", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "3a" },
        { label := "4" }] },
      { enbez := "§ 31c" },
      { enbez := "§ 32" },
      { enbez := "§ 32a" },
      { enbez := "§ 32b" },
      { enbez := "§ 32c" },
      { enbez := "§ 32d" },
      { enbez := "§ 32e" },
      { enbez := "§ 32f" },
      { enbez := "§ 32g" },
      { enbez := "§ 32h" },
      { enbez := "§ 32i" },
      { enbez := "§ 32j" },
      { enbez := "§ 33" },
      { enbez := "§ 34" },
      { enbez := "§ 35" },
      { enbez := "§ 36" },
      { enbez := "§ 37" },
      { enbez := "§ 38" },
      { enbez := "§ 39" },
      { enbez := "§ 40" },
      { enbez := "§ 41" },
      { enbez := "§ 42" },
      { enbez := "§ 43" },
      { enbez := "§ 44" },
      { enbez := "§ 45" },
      { enbez := "§ 46" },
      { enbez := "§ 47" },
      { enbez := "§ 48" },
      { enbez := "§ 49" },
      { enbez := "§ 50" },
      { enbez := "§ 51" },
      { enbez := "§ 52" },
      { enbez := "§ 53" },
      { enbez := "§ 54" },
      { enbez := "§ 55" },
      { enbez := "§ 56" },
      { enbez := "§ 57" },
      { enbez := "§ 58" },
      { enbez := "§ 58a" },
      { enbez := "§ 59" },
      { enbez := "§ 60" },
      { enbez := "§ 60a" },
      { enbez := "§ 60b" },
      { enbez := "§ 61" },
      { enbez := "§ 62" },
      { enbez := "§ 63" },
      { enbez := "§ 64" },
      { enbez := "§ 65" },
      { enbez := "§ 66" },
      { enbez := "§ 67" },
      { enbez := "§ 67a" },
      { enbez := "§ 68" },
      { enbez := "§ 69" },
      { enbez := "§ 70" },
      { enbez := "§ 71" },
      { enbez := "§ 72" },
      { enbez := "§ 72a" },
      { enbez := "§ 73" },
      { enbez := "§ 74" },
      { enbez := "§ 75" },
      { enbez := "§ 76" },
      { enbez := "§ 77" },
      { enbez := "§ 78" },
      { enbez := "§ 79" },
      { enbez := "§ 80" },
      { enbez := "§ 80a" },
      { enbez := "§ 81" },
      { enbez := "§ 82" },
      { enbez := "§ 83" },
      { enbez := "§ 84" },
      { enbez := "§ 85" },
      { enbez := "§ 86" },
      { enbez := "§ 87" },
      { enbez := "§ 87a" },
      { enbez := "§ 87b" },
      { enbez := "§ 87c" },
      { enbez := "§ 87d" },
      { enbez := "§ 87e" },
      { enbez := "§ 88" },
      { enbez := "§ 88a" },
      { enbez := "§ 88b" },
      { enbez := "§ 88c" },
      { enbez := "§ 89" },
      { enbez := "§ 89a" },
      { enbez := "§ 89b" },
      { enbez := "§ 90" },
      { enbez := "§ 91" },
      { enbez := "§ 92" },
      { enbez := "§ 93" },
      { enbez := "§ 93a" },
      { enbez := "§ 93b" },
      { enbez := "§ 93c" },
      { enbez := "§ 93d" },
      { enbez := "§ 94" },
      { enbez := "§ 95" },
      { enbez := "§ 96" },
      { enbez := "§ 97" },
      { enbez := "§ 98" },
      { enbez := "§ 99" },
      { enbez := "§ 100" },
      { enbez := "§ 101" },
      { enbez := "§ 102" },
      { enbez := "§ 103" },
      { enbez := "§ 104" },
      { enbez := "§ 105" },
      { enbez := "§ 106" },
      { enbez := "§ 107" },
      { enbez := "§ 108" },
      { enbez := "§ 109" },
      { enbez := "§ 110" },
      { enbez := "§ 111" },
      { enbez := "§ 112" },
      { enbez := "§ 113" },
      { enbez := "§ 114" },
      { enbez := "§ 115" },
      { enbez := "§ 116" },
      { enbez := "§ 117" },
      { enbez := "§ 117a" },
      { enbez := "§ 117b" },
      { enbez := "§ 117c" },
      { enbez := "§ 117d" },
      { enbez := "§ 117e" },
      { enbez := "§ 117f" },
      { enbez := "§ 117g" },
      { enbez := "§ 117h" },
      { enbez := "§ 117i" },
      { enbez := "§ 117j" },
      { enbez := "§ 117k" },
      { enbez := "§ 117l" },
      { enbez := "§ 118" },
      { enbez := "§ 119" },
      { enbez := "§ 120" },
      { enbez := "§ 121" },
      { enbez := "§ 122" },
      { enbez := "§ 122a" },
      { enbez := "§ 123" },
      { enbez := "§ 124" },
      { enbez := "§ 125" },
      { enbez := "§ 126" },
      { enbez := "§ 127" },
      { enbez := "§ 128" },
      { enbez := "§ 129" },
      { enbez := "§ 130" },
      { enbez := "§ 131" },
      { enbez := "§ 132" },
      { enbez := "§ 133" },
      { enbez := "§ 134", status := .weggefallen },
      { enbez := "§ 135", status := .weggefallen },
      { enbez := "§ 136", status := .weggefallen },
      { enbez := "§ 137" },
      { enbez := "§ 138" },
      { enbez := "§ 138a" },
      { enbez := "§ 138b" },
      { enbez := "§ 138c" },
      { enbez := "§ 138d" },
      { enbez := "§ 138e" },
      { enbez := "§ 138f" },
      { enbez := "§ 138g" },
      { enbez := "§ 138h" },
      { enbez := "§ 138i" },
      { enbez := "§ 138j" },
      { enbez := "§ 138k" },
      { enbez := "§ 139" },
      { enbez := "§ 139a" },
      { enbez := "§ 139b" },
      { enbez := "§ 139c" },
      { enbez := "§ 139d" },
      { enbez := "§ 139e" },
      { enbez := "§ 140" },
      { enbez := "§ 141" },
      { enbez := "§ 142" },
      { enbez := "§ 143" },
      { enbez := "§ 144" },
      { enbez := "§ 145" },
      { enbez := "§ 146" },
      { enbez := "§ 146a" },
      { enbez := "§ 146b" },
      { enbez := "§ 147" },
      { enbez := "§ 147a" },
      { enbez := "§ 147b" },
      { enbez := "§ 148" },
      { enbez := "§ 149" },
      { enbez := "§ 150" },
      { enbez := "§ 151" },
      { enbez := "§ 152" },
      { enbez := "§ 153" },
      { enbez := "§ 154" },
      { enbez := "§ 155" },
      { enbez := "§ 156" },
      { enbez := "§ 157" },
      { enbez := "§ 158" },
      { enbez := "§ 159" },
      { enbez := "§ 160" },
      { enbez := "§ 161" },
      { enbez := "§ 162" },
      { enbez := "§ 163" },
      { enbez := "§ 164" },
      { enbez := "§ 165" },
      { enbez := "§ 166" },
      { enbez := "§ 167" },
      { enbez := "§ 168" },
      { enbez := "§ 169" },
      { enbez := "§ 170" },
      { enbez := "§ 171" },
      { enbez := "§ 172" },
      { enbez := "§ 173" },
      { enbez := "§ 173a" },
      { enbez := "§ 174" },
      { enbez := "§ 175" },
      { enbez := "§ 175a" },
      { enbez := "§ 175b" },
      { enbez := "§ 176" },
      { enbez := "§ 177" },
      { enbez := "§ 178" },
      { enbez := "§ 179" },
      { enbez := "§ 180" },
      { enbez := "§ 181" },
      { enbez := "§ 182" },
      { enbez := "§ 183" },
      { enbez := "§ 183a" },
      { enbez := "§ 184" },
      { enbez := "§ 185" },
      { enbez := "§ 186" },
      { enbez := "§ 187" },
      { enbez := "§ 188" },
      { enbez := "§ 189" },
      { enbez := "§ 190" },
      { enbez := "§ 191" },
      { enbez := "§ 192" },
      { enbez := "§ 193" },
      { enbez := "§ 194" },
      { enbez := "§ 195" },
      { enbez := "§ 196" },
      { enbez := "§ 197" },
      { enbez := "§ 198" },
      { enbez := "§ 199" },
      { enbez := "§ 200" },
      { enbez := "§ 200a" },
      { enbez := "§ 201" },
      { enbez := "§ 202" },
      { enbez := "§ 203" },
      { enbez := "§ 203a" },
      { enbez := "§ 204" },
      { enbez := "§ 205" },
      { enbez := "§ 206" },
      { enbez := "§ 207" },
      { enbez := "§ 208" },
      { enbez := "§ 208a" },
      { enbez := "§ 209" },
      { enbez := "§ 210" },
      { enbez := "§ 211" },
      { enbez := "§ 212" },
      { enbez := "§ 213" },
      { enbez := "§ 214" },
      { enbez := "§ 215" },
      { enbez := "§ 216" },
      { enbez := "§ 217" },
      { enbez := "§ 218" },
      { enbez := "§ 219" },
      { enbez := "§ 220" },
      { enbez := "§ 221" },
      { enbez := "§ 222" },
      { enbez := "§ 223", status := .weggefallen },
      { enbez := "§ 224" },
      { enbez := "§ 224a" },
      { enbez := "§ 225" },
      { enbez := "§ 226" },
      { enbez := "§ 227" },
      { enbez := "§ 228" },
      { enbez := "§ 229" },
      { enbez := "§ 230" },
      { enbez := "§ 231" },
      { enbez := "§ 232" },
      { enbez := "§ 233" },
      { enbez := "§ 233a" },
      { enbez := "§ 234" },
      { enbez := "§ 235" },
      { enbez := "§ 236" },
      { enbez := "§ 237" },
      { enbez := "§ 238" },
      { enbez := "§ 239" },
      { enbez := "§ 240" },
      { enbez := "§ 241" },
      { enbez := "§ 242" },
      { enbez := "§ 243" },
      { enbez := "§ 244" },
      { enbez := "§ 245" },
      { enbez := "§ 246" },
      { enbez := "§ 247" },
      { enbez := "§ 248" },
      { enbez := "§ 249" },
      { enbez := "§ 250" },
      { enbez := "§ 251" },
      { enbez := "§ 252" },
      { enbez := "§ 253" },
      { enbez := "§ 254" },
      { enbez := "§ 255" },
      { enbez := "§ 256" },
      { enbez := "§ 257" },
      { enbez := "§ 258" },
      { enbez := "§ 259" },
      { enbez := "§ 260" },
      { enbez := "§ 261" },
      { enbez := "§ 262" },
      { enbez := "§ 263" },
      { enbez := "§ 264" },
      { enbez := "§ 265" },
      { enbez := "§ 266" },
      { enbez := "§ 267" },
      { enbez := "§ 268" },
      { enbez := "§ 269" },
      { enbez := "§ 270" },
      { enbez := "§ 271" },
      { enbez := "§ 272" },
      { enbez := "§ 273" },
      { enbez := "§ 274" },
      { enbez := "§ 275", status := .weggefallen },
      { enbez := "§ 276" },
      { enbez := "§ 277" },
      { enbez := "§ 278" },
      { enbez := "§ 279" },
      { enbez := "§ 280" },
      { enbez := "§ 281" },
      { enbez := "§ 282" },
      { enbez := "§ 283" },
      { enbez := "§ 284" },
      { enbez := "§ 285" },
      { enbez := "§ 286" },
      { enbez := "§ 287" },
      { enbez := "§ 288" },
      { enbez := "§ 289" },
      { enbez := "§ 290" },
      { enbez := "§ 291" },
      { enbez := "§ 292" },
      { enbez := "§ 293" },
      { enbez := "§ 294" },
      { enbez := "§ 295" },
      { enbez := "§ 296" },
      { enbez := "§ 297" },
      { enbez := "§ 298" },
      { enbez := "§ 299" },
      { enbez := "§ 300" },
      { enbez := "§ 301" },
      { enbez := "§ 302" },
      { enbez := "§ 303" },
      { enbez := "§ 304" },
      { enbez := "§ 305" },
      { enbez := "§ 306" },
      { enbez := "§ 307" },
      { enbez := "§ 308" },
      { enbez := "§ 309" },
      { enbez := "§ 310" },
      { enbez := "§ 311" },
      { enbez := "§ 312" },
      { enbez := "§ 313" },
      { enbez := "§ 314" },
      { enbez := "§ 315" },
      { enbez := "§ 316" },
      { enbez := "§ 317" },
      { enbez := "§ 318" },
      { enbez := "§ 319" },
      { enbez := "§ 320" },
      { enbez := "§ 321" },
      { enbez := "§ 322" },
      { enbez := "§ 323" },
      { enbez := "§ 324" },
      { enbez := "§ 325" },
      { enbez := "§ 326" },
      { enbez := "§ 327" },
      { enbez := "§ 328" },
      { enbez := "§ 329" },
      { enbez := "§ 330" },
      { enbez := "§ 331" },
      { enbez := "§ 332" },
      { enbez := "§ 333" },
      { enbez := "§ 334" },
      { enbez := "§ 335" },
      { enbez := "§ 336" },
      { enbez := "§ 337" },
      { enbez := "§ 338" },
      { enbez := "§ 339" },
      { enbez := "§ 340" },
      { enbez := "§ 341" },
      { enbez := "§ 342" },
      { enbez := "§ 343", status := .weggefallen },
      { enbez := "§ 344" },
      { enbez := "§ 345" },
      { enbez := "§ 346" },
      { enbez := "§ 347" },
      { enbez := "§ 348" },
      { enbez := "§ 349", status := .weggefallen },
      { enbez := "§ 350" },
      { enbez := "§ 351" },
      { enbez := "§ 352" },
      { enbez := "§ 353" },
      { enbez := "§ 354" },
      { enbez := "§ 355" },
      { enbez := "§ 356" },
      { enbez := "§ 357" },
      { enbez := "§ 358" },
      { enbez := "§ 359" },
      { enbez := "§ 360" },
      { enbez := "§ 361" },
      { enbez := "§ 362" },
      { enbez := "§ 363" },
      { enbez := "§ 364" },
      { enbez := "§ 364a" },
      { enbez := "§ 364b" },
      { enbez := "§ 365" },
      { enbez := "§ 366" },
      { enbez := "§ 367" },
      { enbez := "§ 368", status := .weggefallen },
      { enbez := "§ 369" },
      { enbez := "§ 370" },
      { enbez := "§ 371" },
      { enbez := "§ 372" },
      { enbez := "§ 373" },
      { enbez := "§ 374" },
      { enbez := "§ 375" },
      { enbez := "§ 376" },
      { enbez := "§ 377" },
      { enbez := "§ 378" },
      { enbez := "§ 379" },
      { enbez := "§ 380" },
      { enbez := "§ 381" },
      { enbez := "§ 382" },
      { enbez := "§ 383" },
      { enbez := "§ 383a" },
      { enbez := "§ 383b" },
      { enbez := "§ 384" },
      { enbez := "§ 384a" },
      { enbez := "§ 385" },
      { enbez := "§ 386" },
      { enbez := "§ 387" },
      { enbez := "§ 388" },
      { enbez := "§ 389" },
      { enbez := "§ 390" },
      { enbez := "§ 391" },
      { enbez := "§ 392" },
      { enbez := "§ 393" },
      { enbez := "§ 394" },
      { enbez := "§ 395" },
      { enbez := "§ 396" },
      { enbez := "§ 397" },
      { enbez := "§ 398" },
      { enbez := "§ 398a" },
      { enbez := "§ 399" },
      { enbez := "§ 400" },
      { enbez := "§ 401" },
      { enbez := "§ 402" },
      { enbez := "§ 403" },
      { enbez := "§ 404" },
      { enbez := "§ 405" },
      { enbez := "§ 406" },
      { enbez := "§ 407" },
      { enbez := "§ 408" },
      { enbez := "§ 409" },
      { enbez := "§ 410" },
      { enbez := "§ 411" },
      { enbez := "§ 412" },
      { enbez := "§ 413" },
      { enbez := "§ 414" },
      { enbez := "§ 415" },
      { enbez := "Anlage 1" }] }

/-- GwG 2017 (data/gii/xml/gwg_2017/BJNR182210017.xml, SHA-256 `e6c3dda080da5cbf6a3b3657feb8184380c09542c154e3bad8828dc2230f3d2f`, Stand: Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197) -/
def dok_gwg_2017 : DokumentIndex :=
  { bjnrDoknr := "BJNR182210017"
    giiSlug := "gwg_2017"
    sourceSha256 := "e6c3dda080da5cbf6a3b3657feb8184380c09542c154e3bad8828dc2230f3d2f"
    fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht", status := .unbekannt },
      { enbez := "§ 1", absaetze := [
        { label := "1" },
        { label := "2", nummern := [
          { label := "1", buchstaben := [{ label := "a" }, { label := "b" }] },
          { label := "2" },
          { label := "3" }] },
        { label := "3", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "4" },
        { label := "5" },
        { label := "6" },
        { label := "7", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "7a" },
        { label := "8" },
        { label := "9" },
        { label := "10", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5" }] },
        { label := "11" },
        { label := "12", nummern := [
          { label := "1", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d" }, { label := "e" }, { label := "f" }, { label := "g" }, { label := "h" }, { label := "i" }] },
          { label := "2" }] },
        { label := "13", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" }] },
        { label := "14", nummern := [
          { label := "1", buchstaben := [{ label := "a" }, { label := "b" }] },
          { label := "2" },
          { label := "3", buchstaben := [{ label := "a" }, { label := "b" }] }] },
        { label := "15" },
        { label := "16", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" }] },
        { label := "17", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "18" },
        { label := "19" },
        { label := "20", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" }] },
        { label := "21", nummern := [
          { label := "1" },
          { label := "2", buchstaben := [{ label := "a" }, { label := "b" }] }] },
        { label := "22", nummern := [
          { label := "1" },
          { label := "2", buchstaben := [{ label := "a" }, { label := "b" }] }] },
        { label := "23" },
        { label := "24", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5" },
          { label := "6" }] },
        { label := "25" },
        { label := "26" },
        { label := "27" },
        { label := "28", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5" }] },
        { label := "29" },
        { label := "30" },
        { label := "31" },
        { label := "32" },
        { label := "33" }] },
      { enbez := "§ 2", gliederungBekannt := true, absaetze := [
        { label := "1", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5" },
          { label := "6" },
          { label := "7", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d" }] },
          { label := "8" },
          { label := "9" },
          { label := "10", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d" }, { label := "e" }] },
          { label := "11" },
          { label := "12" },
          { label := "13", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d" }, { label := "e" }, { label := "f" }] },
          { label := "14" },
          { label := "15", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d", status := .weggefallen }] },
          { label := "16" }] },
        { label := "2", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" }] },
        { label := "3" },
        { label := "4" }] },
      { enbez := "§ 3" },
      { enbez := "§ 3a" },
      { enbez := "§ 4" },
      { enbez := "§ 5" },
      { enbez := "§ 6" },
      { enbez := "§ 7" },
      { enbez := "§ 8" },
      { enbez := "§ 9" },
      { enbez := "§ 10" },
      { enbez := "§ 11" },
      { enbez := "§ 11a" },
      { enbez := "§ 12" },
      { enbez := "§ 13" },
      { enbez := "§ 14" },
      { enbez := "§ 15" },
      { enbez := "§ 15a" },
      { enbez := "§ 16" },
      { enbez := "§ 16a" },
      { enbez := "§ 17" },
      { enbez := "§ 18" },
      { enbez := "§ 19" },
      { enbez := "§ 19a" },
      { enbez := "§ 19b" },
      { enbez := "§ 20" },
      { enbez := "§ 20a" },
      { enbez := "§ 21" },
      { enbez := "§ 22" },
      { enbez := "§ 23" },
      { enbez := "§ 23a" },
      { enbez := "§ 23b" },
      { enbez := "§ 24" },
      { enbez := "§ 25" },
      { enbez := "§ 26" },
      { enbez := "§ 26a" },
      { enbez := "§ 27" },
      { enbez := "§ 28", gliederungBekannt := true, absaetze := [
        { label := "1", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5" },
          { label := "6" },
          { label := "7" },
          { label := "8" },
          { label := "9" },
          { label := "10" },
          { label := "11" },
          { label := "12" },
          { label := "13" }] },
        { label := "1a" },
        { label := "2" },
        { label := "3" },
        { label := "4" }] },
      { enbez := "§ 28a" },
      { enbez := "§ 29" },
      { enbez := "§ 30" },
      { enbez := "§ 31", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2" },
        { label := "3", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" }] },
        { label := "4" },
        { label := "4a" },
        { label := "5", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "5a", status := .weggefallen },
        { label := "6" },
        { label := "7", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" }] }] },
      { enbez := "§ 32" },
      { enbez := "§ 32a" },
      { enbez := "§ 33" },
      { enbez := "§ 34" },
      { enbez := "§ 35" },
      { enbez := "§ 36" },
      { enbez := "§ 37" },
      { enbez := "§ 38" },
      { enbez := "§ 38a" },
      { enbez := "§ 39" },
      { enbez := "§ 40" },
      { enbez := "§ 41" },
      { enbez := "§ 42" },
      { enbez := "§ 43" },
      { enbez := "§ 44" },
      { enbez := "§ 45", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2" },
        { label := "3" },
        { label := "4" },
        { label := "5" }] },
      { enbez := "§ 46" },
      { enbez := "§ 47", gliederungBekannt := true, absaetze := [
        { label := "1", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" }] },
        { label := "2", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }] },
          { label := "5", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }] }] },
        { label := "3", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5" }] },
        { label := "4" },
        { label := "5", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "6" }] },
      { enbez := "§ 48" },
      { enbez := "§ 49" },
      { enbez := "§ 50", gliederungBekannt := true, absaetze := [
        { label := "", nummern := [
          { label := "1", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d" }, { label := "e" }, { label := "f" }, { label := "g" }, { label := "h" }, { label := "i" }] },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5", buchstaben := [{ label := "a" }, { label := "b" }] },
          { label := "5a" },
          { label := "6" },
          { label := "7" },
          { label := "7a" },
          { label := "8" },
          { label := "9" }] }] },
      { enbez := "§ 51", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2" },
        { label := "2a" },
        { label := "3" },
        { label := "4" },
        { label := "5", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" }] },
        { label := "5a" },
        { label := "5b" },
        { label := "6" },
        { label := "7", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "8" },
        { label := "9", nummern := [
          { label := "1", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d" }, { label := "e" }] },
          { label := "2" }] },
        { label := "10" },
        { label := "11", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "12", nummern := [
          { label := "1" },
          { label := "2" }] }] },
      { enbez := "§ 51a" },
      { enbez := "§ 52" },
      { enbez := "§ 53" },
      { enbez := "§ 54" },
      { enbez := "§ 55", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2" },
        { label := "3" },
        { label := "3b" },
        { label := "4" },
        { label := "5" },
        { label := "6" },
        { label := "6a" },
        { label := "6b" },
        { label := "7", nummern := [
          { label := "1" },
          { label := "2", buchstaben := [{ label := "a" }, { label := "b" }] },
          { label := "3" },
          { label := "4" }] },
        { label := "8" }] },
      { enbez := "§ 56", absaetze := [
        { label := "1", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5" },
          { label := "6" },
          { label := "7" },
          { label := "8" },
          { label := "9" },
          { label := "10" },
          { label := "11" },
          { label := "12" },
          { label := "13" },
          { label := "14" },
          { label := "15" },
          { label := "16" },
          { label := "17" },
          { label := "18" },
          { label := "19" },
          { label := "20" },
          { label := "21" },
          { label := "22" },
          { label := "23" },
          { label := "24" },
          { label := "25" },
          { label := "26" },
          { label := "27" },
          { label := "28" },
          { label := "29" },
          { label := "30" },
          { label := "31" },
          { label := "32" },
          { label := "33" },
          { label := "34" },
          { label := "35" },
          { label := "36" },
          { label := "37" },
          { label := "38" },
          { label := "39" },
          { label := "40" },
          { label := "41" },
          { label := "42" },
          { label := "43" },
          { label := "44" },
          { label := "44a" },
          { label := "45" },
          { label := "46" },
          { label := "47" },
          { label := "48" },
          { label := "49" },
          { label := "50" },
          { label := "51" },
          { label := "52" },
          { label := "53" },
          { label := "54" },
          { label := "55", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d" }] },
          { label := "56" },
          { label := "57" },
          { label := "58" },
          { label := "59" },
          { label := "60" },
          { label := "61", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d" }] },
          { label := "62" },
          { label := "63" },
          { label := "64" },
          { label := "65" },
          { label := "66" },
          { label := "67" },
          { label := "68" },
          { label := "69" },
          { label := "70" },
          { label := "71" },
          { label := "72" },
          { label := "73", buchstaben := [{ label := "a" }, { label := "b" }] },
          { label := "73a" },
          { label := "74" }] },
        { label := "2", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5" },
          { label := "6" },
          { label := "7" },
          { label := "8" }] },
        { label := "2a", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5" }] },
        { label := "3", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "1" },
          { label := "2" }] },
        { label := "4", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" }] },
        { label := "5" },
        { label := "5a" },
        { label := "6" },
        { label := "7" },
        { label := "8", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" }] }] },
      { enbez := "§ 57" },
      { enbez := "§ 58", status := .weggefallen },
      { enbez := "§ 59" },
      { enbez := "Anlage 1" },
      { enbez := "Anlage 2" }] }

/-- AO 1977 § 31b Abs. 1 → § 30 ao_1977 -/
def v0 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1") }, byteSpan := (168361, 169627) },
    zitat := "(1) Die Offenbarung der nach § 30 geschützten Daten der betroffenen Person an die jeweils zuständige Stelle ist auch ohne Ersuchen zulässig, soweit sie einem der folgenden Zwecke dient:",
    zielSlug := "ao_1977", zielEinheit := "§ 30", zielPfad := {},
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 1 → § 1 Abs. 1 Geldwäschegesetzes -/
def v1 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "1") }, byteSpan := (168597, 168779) },
    zitat := "der Durchführung eines Strafverfahrens wegen Geldwäsche oder Terrorismusfinanzierung nach § 1 Absatz 1 und 2 des Geldwäschegesetzes,",
    zielSlug := "gwg_2017", zielEinheit := "§ 1", zielPfad := { absatz := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 1 → § 1 Abs. 2 Geldwäschegesetzes -/
def v2 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "1") }, byteSpan := (168597, 168779) },
    zitat := "der Durchführung eines Strafverfahrens wegen Geldwäsche oder Terrorismusfinanzierung nach § 1 Absatz 1 und 2 des Geldwäschegesetzes,",
    zielSlug := "gwg_2017", zielEinheit := "§ 1", zielPfad := { absatz := (some "2") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 2 → § 1 Abs. 1 Geldwäschegesetzes -/
def v3 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "2") }, byteSpan := (168790, 168976) },
    zitat := "der Verhinderung, Aufdeckung und Bekämpfung von Geldwäsche oder Terrorismusfinanzierung nach § 1 Absatz 1 und 2 des Geldwäschegesetzes,",
    zielSlug := "gwg_2017", zielEinheit := "§ 1", zielPfad := { absatz := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 2 → § 1 Abs. 2 Geldwäschegesetzes -/
def v4 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "2") }, byteSpan := (168790, 168976) },
    zitat := "der Verhinderung, Aufdeckung und Bekämpfung von Geldwäsche oder Terrorismusfinanzierung nach § 1 Absatz 1 und 2 des Geldwäschegesetzes,",
    zielSlug := "gwg_2017", zielEinheit := "§ 1", zielPfad := { absatz := (some "2") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 3 → § 56 Geldwäschegesetzes -/
def v5 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "3") }, byteSpan := (168987, 169192) },
    zitat := "der Durchführung eines Bußgeldverfahrens nach § 56 des Geldwäschegesetzes gegen Verpflichtete nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes,",
    zielSlug := "gwg_2017", zielEinheit := "§ 56", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 3 → § 2 Abs. 1 Nr. 13 Geldwäschegesetzes -/
def v6 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "3") }, byteSpan := (168987, 169192) },
    zitat := "der Durchführung eines Bußgeldverfahrens nach § 56 des Geldwäschegesetzes gegen Verpflichtete nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes,",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "13") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 3 → § 2 Abs. 1 Nr. 16 Geldwäschegesetzes -/
def v7 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "3") }, byteSpan := (168987, 169192) },
    zitat := "der Durchführung eines Bußgeldverfahrens nach § 56 des Geldwäschegesetzes gegen Verpflichtete nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes,",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "16") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 4 → § 51 Abs. 2 Geldwäschegesetzes -/
def v8 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "4") }, byteSpan := (169203, 169426) },
    zitat := "dem Treffen von Maßnahmen und Anordnungen nach § 51 Absatz 2 des Geldwäschegesetzes gegenüber Verpflichteten nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes oder",
    zielSlug := "gwg_2017", zielEinheit := "§ 51", zielPfad := { absatz := (some "2") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 4 → § 2 Abs. 1 Nr. 13 Geldwäschegesetzes -/
def v9 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "4") }, byteSpan := (169203, 169426) },
    zitat := "dem Treffen von Maßnahmen und Anordnungen nach § 51 Absatz 2 des Geldwäschegesetzes gegenüber Verpflichteten nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes oder",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "13") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 4 → § 2 Abs. 1 Nr. 16 Geldwäschegesetzes -/
def v10 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "4") }, byteSpan := (169203, 169426) },
    zitat := "dem Treffen von Maßnahmen und Anordnungen nach § 51 Absatz 2 des Geldwäschegesetzes gegenüber Verpflichteten nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes oder",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "16") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 5 → § 28 Abs. 1 Geldwäschegesetzes -/
def v11 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "5") }, byteSpan := (169437, 169618) },
    zitat := "der Wahrnehmung von Aufgaben nach § 28 Absatz 1 des Geldwäschegesetzes durch die Zentralstelle für Finanztransaktionsuntersuchungen.",
    zielSlug := "gwg_2017", zielEinheit := "§ 28", zielPfad := { absatz := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 2 → § 45 Abs. 3 Geldwäschegesetzes -/
def v12 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "2") }, byteSpan := (169627, 170667) },
    zitat := "…n, das die Vertraulichkeit und Integrität des Datensatzes gewährleistet. Im Fall einer Störung der Datenübertragung ist ausnahmsweise eine Mitteilung auf dem Postweg möglich. § 45 Absatz 3 und 4 des Geldwäschegesetzes gilt entsprechend.",
    zielSlug := "gwg_2017", zielEinheit := "§ 45", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .entsprechendeAnwendung }

/-- AO 1977 § 31b Abs. 2 → § 45 Abs. 4 Geldwäschegesetzes -/
def v13 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "2") }, byteSpan := (169627, 170667) },
    zitat := "…n, das die Vertraulichkeit und Integrität des Datensatzes gewährleistet. Im Fall einer Störung der Datenübertragung ist ausnahmsweise eine Mitteilung auf dem Postweg möglich. § 45 Absatz 3 und 4 des Geldwäschegesetzes gilt entsprechend.",
    zielSlug := "gwg_2017", zielEinheit := "§ 45", zielPfad := { absatz := (some "4") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .entsprechendeAnwendung }

/-- AO 1977 § 31b Abs. 2a → § 31 Abs. 5 Geldwäschegesetzes -/
def v14 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "2a") }, byteSpan := (170667, 171600) },
    zitat := "(2a) Die Finanzbehörden übermitteln der Zentralstelle für Finanztransaktionsuntersuchungen folgende Daten nach Maßgabe des § 31 Absatz 5 des Geldwäschegesetzes im automatisierten Verfahren, soweit dies zur Wahrnehmung der Aufgaben der Zentralstelle für Finanztransaktionsuntersuchungen nach § 28 Absatz 1 Satz 2 Nummer 2 des Geldwäschegesetzes erforderlich ist:",
    zielSlug := "gwg_2017", zielEinheit := "§ 31", zielPfad := { absatz := (some "5") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 2a → § 28 Abs. 1 Satz 2 Nr. 2 Geldwäschegesetzes -/
def v15 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "2a") }, byteSpan := (170667, 171600) },
    zitat := "(2a) Die Finanzbehörden übermitteln der Zentralstelle für Finanztransaktionsuntersuchungen folgende Daten nach Maßgabe des § 31 Absatz 5 des Geldwäschegesetzes im automatisierten Verfahren, soweit dies zur Wahrnehmung der Aufgaben der Zentralstelle für Finanztransaktionsuntersuchungen nach § 28 Absatz 1 Satz 2 Nummer 2 des Geldwäschegesetzes erforderlich ist:",
    zielSlug := "gwg_2017", zielEinheit := "§ 28", zielPfad := { absatz := (some "1"), satzHeuristik := (some "2"), nummer := (some "2") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3 Nr. 1 → § 2 Abs. 1 Nr. 13 Geldwäschegesetzes -/
def v16 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3"), nummer := (some "1") }, byteSpan := (171817, 172030) },
    zitat := "ein Verpflichteter nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes eine Ordnungswidrigkeit nach § 56 des Geldwäschegesetzes begangen hat oder begeht oder",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "13") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3 Nr. 1 → § 2 Abs. 1 Nr. 16 Geldwäschegesetzes -/
def v17 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3"), nummer := (some "1") }, byteSpan := (171817, 172030) },
    zitat := "ein Verpflichteter nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes eine Ordnungswidrigkeit nach § 56 des Geldwäschegesetzes begangen hat oder begeht oder",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "16") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3 Nr. 1 → § 56 Geldwäschegesetzes -/
def v18 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3"), nummer := (some "1") }, byteSpan := (171817, 172030) },
    zitat := "ein Verpflichteter nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes eine Ordnungswidrigkeit nach § 56 des Geldwäschegesetzes begangen hat oder begeht oder",
    zielSlug := "gwg_2017", zielEinheit := "§ 56", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3 Nr. 2 → § 51 Abs. 2 Geldwäschegesetzes -/
def v19 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3"), nummer := (some "2") }, byteSpan := (172041, 172298) },
    zitat := "die Voraussetzungen für das Treffen von Maßnahmen und Anordnungen nach § 51 Absatz 2 des Geldwäschegesetzes gegenüber Verpflichteten nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes gegeben sind.",
    zielSlug := "gwg_2017", zielEinheit := "§ 51", zielPfad := { absatz := (some "2") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3 Nr. 2 → § 2 Abs. 1 Nr. 13 Geldwäschegesetzes -/
def v20 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3"), nummer := (some "2") }, byteSpan := (172041, 172298) },
    zitat := "die Voraussetzungen für das Treffen von Maßnahmen und Anordnungen nach § 51 Absatz 2 des Geldwäschegesetzes gegenüber Verpflichteten nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes gegeben sind.",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "13") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3 Nr. 2 → § 2 Abs. 1 Nr. 16 Geldwäschegesetzes -/
def v21 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3"), nummer := (some "2") }, byteSpan := (172041, 172298) },
    zitat := "die Voraussetzungen für das Treffen von Maßnahmen und Anordnungen nach § 51 Absatz 2 des Geldwäschegesetzes gegenüber Verpflichteten nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes gegeben sind.",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "16") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3a → § 50c Geldwäschegesetzes -/
def v22 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (172307, 173046) },
    zitat := "(3a) Die Finanzbehörden übermitteln einer Koordinierenden Stelle eines Landes nach § 50c des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder Nummer 16 des Geldwäschegesetzes nach Maßgabe des § 55 …",
    zielSlug := "gwg_2017", zielEinheit := "§ 50c", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3a → § 2 Abs. 1 Nr. 13 Geldwäschegesetzes -/
def v23 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (172307, 173046) },
    zitat := "… übermitteln einer Koordinierenden Stelle eines Landes nach § 50c des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder Nummer 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden…",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "13") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AO 1977 § 31b Abs. 3a → § 2 Abs. 1 Nr. 14 Geldwäschegesetzes -/
def v24 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (172307, 173046) },
    zitat := "… übermitteln einer Koordinierenden Stelle eines Landes nach § 50c des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder Nummer 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden…",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "14") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AO 1977 § 31b Abs. 3a → § 2 Abs. 1 Nr. 16 Geldwäschegesetzes -/
def v25 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (172307, 173046) },
    zitat := "… übermitteln einer Koordinierenden Stelle eines Landes nach § 50c des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder Nummer 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden…",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "16") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AO 1977 § 31b Abs. 3a → § 55 Abs. 3b Geldwäschegesetzes -/
def v26 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (172307, 173046) },
    zitat := "…setzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder Nummer 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden an die zuständigen Koordinierenden Stellen nach § 50c d…",
    zielSlug := "gwg_2017", zielEinheit := "§ 55", zielPfad := { absatz := (some "3b") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3a → § 50 Nr. 9 Geldwäschegesetzes -/
def v27 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (172307, 173046) },
    zitat := "…Finanzbehörden an die zuständigen Koordinierenden Stellen nach § 50c des Geldwäschegesetzes übermittelten Daten können von diesen an die zuständigen Aufsichtsbehörden nach § 50 Nummer 9 des Geldwäschegesetzes zur Erfüllung ihrer Aufgaben nach dem Geldwäschegesetz weitergegeben werden.",
    zielSlug := "gwg_2017", zielEinheit := "§ 50", zielPfad := { nummer := (some "9") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 4 → § 47 Abs. 3 Geldwäschegesetzes -/
def v28 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "4") }, byteSpan := (173046, 173114) },
    zitat := "(4) § 47 Absatz 3 des Geldwäschegesetzes gilt entsprechend.",
    zielSlug := "gwg_2017", zielEinheit := "§ 47", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .entsprechendeAnwendung }

/-- AO 1977 § 138b Abs. 5 → § 31b ao_1977 -/
def v29 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 138b", pfad := { absatz := (some "5") }, byteSpan := (503807, 504038) },
    zitat := "(5) Das für die mitteilungspflichtige Stelle zuständige Finanzamt hat die Mitteilungen an das für den inländischen Steuerpflichtigen nach den §§ 18 bis 20 zuständige Finanzamt weiterzuleiten. § 31b bleibt unberührt.",
    zielSlug := "ao_1977", zielEinheit := "§ 31b", zielPfad := {},
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .sonstig }

/-- EUAHiG § 15 Abs. 1 → § 31b Abgabenordnung -/
def v30 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR180910013", giiSlug := "euahig", eli := none, jurabk := "EUAHiG", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 22.12.2025 I Nr. 353", sourceSha256 := "6f1ed58ed1f2118713871d88e2d4834bb89084edb3fc10cafc31433fe54c0fcf", einheit := "§ 15", pfad := { absatz := (some "1") }, byteSpan := (73972, 74350) },
    zitat := "(1) Übermittelt das zentrale Verbindungsbüro einem anderen Mitgliedstaat Informationen, so gestattet es diesem auf Anfrage, die Informationen für andere als die in § 19 Absatz 2 Satz 1 genannten Zwecke zu verwenden, wenn die Verwendung für einen vergleichbaren Zweck nach deutschem Recht unter Beachtung der §§ 30, 31, 31a und 31b der Abgabenordnung zulässig ist.",
    zielSlug := "ao_1977", zielEinheit := "§ 31b", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- EUAHiG § 15 Abs. 3 → § 31b Abgabenordnung -/
def v31 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR180910013", giiSlug := "euahig", eli := none, jurabk := "EUAHiG", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 22.12.2025 I Nr. 353", sourceSha256 := "6f1ed58ed1f2118713871d88e2d4834bb89084edb3fc10cafc31433fe54c0fcf", einheit := "§ 15", pfad := { absatz := (some "3") }, byteSpan := (75193, 75659) },
    zitat := "(3) Sollen Informationen und Dokumente für andere als die in § 19 Absatz 2 Satz 1 genannten Zwecke nach Absatz 2 weitergegeben oder verwendet werden, so muss hierfür die Einwilligung jenes Mitgliedstaats eingeholt werden, von dem die Informationen und Dokumente stammen. Die Weitergabe darf nur erfolgen, wenn die Verwendung für einen vergleichbaren Zweck nach deutschem Recht unter Beachtung der §§ 30, 31, 31a und 31b der Abgabenordnung zulässig ist.",
    zielSlug := "ao_1977", zielEinheit := "§ 31b", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- EUBeitrG § 21 Abs. 2 → § 31b Abgabenordnung -/
def v32 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR259210011", giiSlug := "eubeitrg", eli := none, jurabk := "EUBeitrG", fassungStand := "Stand: Geändert durch Art. 21 G v. 26.6.2013 I 1809", sourceSha256 := "613852b9b17da5ea9eea28f937c4b3e62ac1c574b7d2278b507e8f49be533cec", einheit := "§ 21", pfad := { absatz := (some "2") }, byteSpan := (46435, 46771) },
    zitat := "(2) Erteilt Deutschland einem anderen Mitgliedstaat Auskünfte, so gestattet es diesem auf Anfrage, die Auskünfte für andere als die in Absatz 1 genannten Zwecke zu verwenden, wenn die Verwendung für einen vergleichbaren Zweck nach deutschem Recht unter Beachtung der §§ 30, 31, 31a und 31b der Abgabenordnung zulässig ist.",
    zielSlug := "ao_1977", zielEinheit := "§ 31b", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- GwG 2017 § 30 Abs. 1 Nr. 2 → § 31b Abgabenordnung -/
def v33 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR182210017", giiSlug := "gwg_2017", eli := none, jurabk := "GwG 2017", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197", sourceSha256 := "e6c3dda080da5cbf6a3b3657feb8184380c09542c154e3bad8828dc2230f3d2f", einheit := "§ 30", pfad := { absatz := (some "1"), nummer := (some "2") }, byteSpan := (223497, 223593) },
    zitat := "Mitteilungen von Finanzbehörden nach § 31b der Abgabenordnung,",
    zielSlug := "ao_1977", zielEinheit := "§ 31b", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- GwG 2017 § 31 Abs. 5 → § 31b Abs. 1 Nr. 5 Abgabenordnung -/
def v34 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR182210017", giiSlug := "gwg_2017", eli := none, jurabk := "GwG 2017", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197", sourceSha256 := "e6c3dda080da5cbf6a3b3657feb8184380c09542c154e3bad8828dc2230f3d2f", einheit := "§ 31", pfad := { absatz := (some "5") }, byteSpan := (233681, 237692) },
    zitat := "(5) Finanzbehörden erteilen der Zentralstelle für Finanztransaktionsuntersuchungen nach Maßgabe des § 31b Absatz 1 Nummer 5 der Abgabenordnung Auskunft und teilen ihr nach § 31b Absatz 2 der Abgabenordnung die dort genannten Informationen mit. Die Zentralstelle für Finanztransaktionsuntersuchungen darf zur Wahrnehmung …",
    zielSlug := "ao_1977", zielEinheit := "§ 31b", zielPfad := { absatz := (some "1"), nummer := (some "5") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- GwG 2017 § 31 Abs. 5 → § 31b Abs. 2 Abgabenordnung -/
def v35 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR182210017", giiSlug := "gwg_2017", eli := none, jurabk := "GwG 2017", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197", sourceSha256 := "e6c3dda080da5cbf6a3b3657feb8184380c09542c154e3bad8828dc2230f3d2f", einheit := "§ 31", pfad := { absatz := (some "5") }, byteSpan := (233681, 237692) },
    zitat := "(5) Finanzbehörden erteilen der Zentralstelle für Finanztransaktionsuntersuchungen nach Maßgabe des § 31b Absatz 1 Nummer 5 der Abgabenordnung Auskunft und teilen ihr nach § 31b Absatz 2 der Abgabenordnung die dort genannten Informationen mit. Die Zentralstelle für Finanztransaktionsuntersuchungen darf zur Wahrnehmung ihrer Aufgaben nach § 28 Absatz 1 Satz 3 Nummer 2 folgende, nac…",
    zielSlug := "ao_1977", zielEinheit := "§ 31b", zielPfad := { absatz := (some "2") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- GwG 2017 § 31 Abs. 5 → § 31b Abgabenordnung -/
def v36 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR182210017", giiSlug := "gwg_2017", eli := none, jurabk := "GwG 2017", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197", sourceSha256 := "e6c3dda080da5cbf6a3b3657feb8184380c09542c154e3bad8828dc2230f3d2f", einheit := "§ 31", pfad := { absatz := (some "5") }, byteSpan := (233681, 237692) },
    zitat := "…chert sind und die nach § 30 der Abgabenordnung dem Steuergeheimnis unterliegen, durch die Zentralstelle für Finanztransaktionsuntersuchungen ist nur zulässig, soweit dies nach § 31b der Abgabenordnung oder sonst in den Steuergesetzen zugelassen ist. Abweichend von den Sätzen 2 bis 9 findet für den Abruf von Daten, die bei den Finanzbehörden der Zollverwaltung gespeichert sin…",
    zielSlug := "ao_1977", zielEinheit := "§ 31b", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- GwG 2017 § 41 Abs. 3 → § 31b Abs. 2 Abgabenordnung -/
def v37 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR182210017", giiSlug := "gwg_2017", eli := none, jurabk := "GwG 2017", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197", sourceSha256 := "e6c3dda080da5cbf6a3b3657feb8184380c09542c154e3bad8828dc2230f3d2f", einheit := "§ 41", pfad := { absatz := (some "3") }, byteSpan := (281561, 281690) },
    zitat := "(3) Die Absätze 1 und 2 Satz 1 gelten auch im Falle des § 44 dieses Gesetzes und des § 31b Absatz 2 der Abgabenordnung.",
    zielSlug := "ao_1977", zielEinheit := "§ 31b", zielPfad := { absatz := (some "2") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

def stand0 : Rechtsstand :=
  { dokumente := [dok_ao_1977, dok_gwg_2017],
    verweise := [v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37] }

/-- AO 1977 § 31b in der Fassung von Art. 10 -/
def e0 : EinheitEintrag :=
  { enbez := "§ 31b", gliederungBekannt := true, absaetze := [
        { label := "1", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5" }] },
        { label := "2", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "2a", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "2b", status := .weggefallen },
        { label := "3", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "3a" },
        { label := "4" }] }

/-- AO 1977 § 31b Abs. 1 → § 30 ao_1977 -/
def w0 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1") }, byteSpan := (168361, 169627) },
    zitat := "(1) Die Offenbarung der nach § 30 geschützten Daten der betroffenen Person an die jeweils zuständige Stelle ist auch ohne Ersuchen zulässig, soweit sie einem der folgenden Zwecke dient:",
    zielSlug := "ao_1977", zielEinheit := "§ 30", zielPfad := {},
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 1 → § 1 Abs. 1 Geldwäschegesetzes -/
def w1 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "1") }, byteSpan := (168597, 168779) },
    zitat := "der Durchführung eines Strafverfahrens wegen Geldwäsche oder Terrorismusfinanzierung nach § 1 Absatz 1 und 2 des Geldwäschegesetzes,",
    zielSlug := "gwg_2017", zielEinheit := "§ 1", zielPfad := { absatz := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 1 → § 1 Abs. 2 Geldwäschegesetzes -/
def w2 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "1") }, byteSpan := (168597, 168779) },
    zitat := "der Durchführung eines Strafverfahrens wegen Geldwäsche oder Terrorismusfinanzierung nach § 1 Absatz 1 und 2 des Geldwäschegesetzes,",
    zielSlug := "gwg_2017", zielEinheit := "§ 1", zielPfad := { absatz := (some "2") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 2 → § 1 Abs. 1 Geldwäschegesetzes -/
def w3 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "2") }, byteSpan := (168790, 168976) },
    zitat := "der Verhinderung, Aufdeckung und Bekämpfung von Geldwäsche oder Terrorismusfinanzierung nach § 1 Absatz 1 und 2 des Geldwäschegesetzes,",
    zielSlug := "gwg_2017", zielEinheit := "§ 1", zielPfad := { absatz := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 2 → § 1 Abs. 2 Geldwäschegesetzes -/
def w4 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "2") }, byteSpan := (168790, 168976) },
    zitat := "der Verhinderung, Aufdeckung und Bekämpfung von Geldwäsche oder Terrorismusfinanzierung nach § 1 Absatz 1 und 2 des Geldwäschegesetzes,",
    zielSlug := "gwg_2017", zielEinheit := "§ 1", zielPfad := { absatz := (some "2") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 3 → § 56 Geldwäschegesetzes -/
def w5 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "3") }, byteSpan := (168987, 169192) },
    zitat := "der Durchführung eines Bußgeldverfahrens nach § 56 des Geldwäschegesetzes gegen Verpflichtete nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes,",
    zielSlug := "gwg_2017", zielEinheit := "§ 56", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 3 → § 2 Abs. 1 Nr. 13 Geldwäschegesetzes -/
def w6 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "3") }, byteSpan := (168987, 169192) },
    zitat := "der Durchführung eines Bußgeldverfahrens nach § 56 des Geldwäschegesetzes gegen Verpflichtete nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes,",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "13") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 3 → § 2 Abs. 1 Nr. 16 Geldwäschegesetzes -/
def w7 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "3") }, byteSpan := (168987, 169192) },
    zitat := "der Durchführung eines Bußgeldverfahrens nach § 56 des Geldwäschegesetzes gegen Verpflichtete nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes,",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "16") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 4 → § 51 Abs. 2 Geldwäschegesetzes -/
def w8 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "4") }, byteSpan := (169203, 169426) },
    zitat := "dem Treffen von Maßnahmen und Anordnungen nach § 51 Absatz 2 des Geldwäschegesetzes gegenüber Verpflichteten nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes oder",
    zielSlug := "gwg_2017", zielEinheit := "§ 51", zielPfad := { absatz := (some "2") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 4 → § 2 Abs. 1 Nr. 13 Geldwäschegesetzes -/
def w9 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "4") }, byteSpan := (169203, 169426) },
    zitat := "dem Treffen von Maßnahmen und Anordnungen nach § 51 Absatz 2 des Geldwäschegesetzes gegenüber Verpflichteten nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes oder",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "13") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 4 → § 2 Abs. 1 Nr. 16 Geldwäschegesetzes -/
def w10 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "4") }, byteSpan := (169203, 169426) },
    zitat := "dem Treffen von Maßnahmen und Anordnungen nach § 51 Absatz 2 des Geldwäschegesetzes gegenüber Verpflichteten nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes oder",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "16") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 1 Nr. 5 → § 28 Abs. 1 Geldwäschegesetzes -/
def w11 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "1"), nummer := (some "5") }, byteSpan := (169437, 169618) },
    zitat := "der Wahrnehmung von Aufgaben nach § 28 Absatz 1 des Geldwäschegesetzes durch die Zentralstelle für Finanztransaktionsuntersuchungen.",
    zielSlug := "gwg_2017", zielEinheit := "§ 28", zielPfad := { absatz := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 2 → § 45 Abs. 3 Geldwäschegesetzes -/
def w12 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "2") }, byteSpan := (169627, 170667) },
    zitat := "…n, das die Vertraulichkeit und Integrität des Datensatzes gewährleistet. Im Fall einer Störung der Datenübertragung ist ausnahmsweise eine Mitteilung auf dem Postweg möglich. § 45 Absatz 3 und 4 des Geldwäschegesetzes gilt entsprechend.",
    zielSlug := "gwg_2017", zielEinheit := "§ 45", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .entsprechendeAnwendung }

/-- AO 1977 § 31b Abs. 2 → § 45 Abs. 4 Geldwäschegesetzes -/
def w13 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "2") }, byteSpan := (169627, 170667) },
    zitat := "…n, das die Vertraulichkeit und Integrität des Datensatzes gewährleistet. Im Fall einer Störung der Datenübertragung ist ausnahmsweise eine Mitteilung auf dem Postweg möglich. § 45 Absatz 3 und 4 des Geldwäschegesetzes gilt entsprechend.",
    zielSlug := "gwg_2017", zielEinheit := "§ 45", zielPfad := { absatz := (some "4") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .entsprechendeAnwendung }

/-- AO 1977 § 31b Abs. 2a → § 31 Abs. 5 Geldwäschegesetzes -/
def w14 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "2a") }, byteSpan := (170667, 171600) },
    zitat := "(2a) Die Finanzbehörden übermitteln der Zentralstelle für Finanztransaktionsuntersuchungen folgende Daten nach Maßgabe des § 31 Absatz 5 des Geldwäschegesetzes im automatisierten Verfahren, soweit dies zur Wahrnehmung der Aufgaben der Zentralstelle für Finanztransaktionsuntersuchungen nach § 28 Absatz 1 Satz 2 Nummer 2 des Geldwäschegesetzes erforderlich ist:",
    zielSlug := "gwg_2017", zielEinheit := "§ 31", zielPfad := { absatz := (some "5") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 2a → § 28 Abs. 1 Satz 2 Nr. 2 Geldwäschegesetzes -/
def w15 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "2a") }, byteSpan := (170667, 171600) },
    zitat := "(2a) Die Finanzbehörden übermitteln der Zentralstelle für Finanztransaktionsuntersuchungen folgende Daten nach Maßgabe des § 31 Absatz 5 des Geldwäschegesetzes im automatisierten Verfahren, soweit dies zur Wahrnehmung der Aufgaben der Zentralstelle für Finanztransaktionsuntersuchungen nach § 28 Absatz 1 Satz 2 Nummer 2 des Geldwäschegesetzes erforderlich ist:",
    zielSlug := "gwg_2017", zielEinheit := "§ 28", zielPfad := { absatz := (some "1"), satzHeuristik := (some "2"), nummer := (some "2") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3 Nr. 1 → § 2 Abs. 1 Nr. 13 Geldwäschegesetzes -/
def w16 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3"), nummer := (some "1") }, byteSpan := (171817, 172030) },
    zitat := "ein Verpflichteter nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes eine Ordnungswidrigkeit nach § 56 des Geldwäschegesetzes begangen hat oder begeht oder",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "13") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3 Nr. 1 → § 2 Abs. 1 Nr. 16 Geldwäschegesetzes -/
def w17 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3"), nummer := (some "1") }, byteSpan := (171817, 172030) },
    zitat := "ein Verpflichteter nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes eine Ordnungswidrigkeit nach § 56 des Geldwäschegesetzes begangen hat oder begeht oder",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "16") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3 Nr. 1 → § 56 Geldwäschegesetzes -/
def w18 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3"), nummer := (some "1") }, byteSpan := (171817, 172030) },
    zitat := "ein Verpflichteter nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes eine Ordnungswidrigkeit nach § 56 des Geldwäschegesetzes begangen hat oder begeht oder",
    zielSlug := "gwg_2017", zielEinheit := "§ 56", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3 Nr. 2 → § 51 Abs. 2 Geldwäschegesetzes -/
def w19 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3"), nummer := (some "2") }, byteSpan := (172041, 172298) },
    zitat := "die Voraussetzungen für das Treffen von Maßnahmen und Anordnungen nach § 51 Absatz 2 des Geldwäschegesetzes gegenüber Verpflichteten nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes gegeben sind.",
    zielSlug := "gwg_2017", zielEinheit := "§ 51", zielPfad := { absatz := (some "2") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3 Nr. 2 → § 2 Abs. 1 Nr. 13 Geldwäschegesetzes -/
def w20 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3"), nummer := (some "2") }, byteSpan := (172041, 172298) },
    zitat := "die Voraussetzungen für das Treffen von Maßnahmen und Anordnungen nach § 51 Absatz 2 des Geldwäschegesetzes gegenüber Verpflichteten nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes gegeben sind.",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "13") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3 Nr. 2 → § 2 Abs. 1 Nr. 16 Geldwäschegesetzes -/
def w21 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3"), nummer := (some "2") }, byteSpan := (172041, 172298) },
    zitat := "die Voraussetzungen für das Treffen von Maßnahmen und Anordnungen nach § 51 Absatz 2 des Geldwäschegesetzes gegenüber Verpflichteten nach § 2 Absatz 1 Nummer 13 bis 16 des Geldwäschegesetzes gegeben sind.",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "16") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3a → § 50 Nr. 9 Geldwäschegesetzes -/
def w22 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (0, 0) },
    zitat := "(3a) Die Finanzbehörden übermitteln einer Aufsichtsbehörde der Länder nach § 50 Nummer 9 des Geldwäschegesetzes oder einer Koordinierenden Stelle eines Landes nach § 50a des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Abs…",
    zielSlug := "gwg_2017", zielEinheit := "§ 50", zielPfad := { nummer := (some "9") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3a → § 50a Geldwäschegesetzes -/
def w23 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (0, 0) },
    zitat := "(3a) Die Finanzbehörden übermitteln einer Aufsichtsbehörde der Länder nach § 50 Nummer 9 des Geldwäschegesetzes oder einer Koordinierenden Stelle eines Landes nach § 50a des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz …",
    zielSlug := "gwg_2017", zielEinheit := "§ 50a", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 3a → § 2 Abs. 1 Nr. 13 Geldwäschegesetzes -/
def w24 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (0, 0) },
    zitat := "…gesetzes oder einer Koordinierenden Stelle eines Landes nach § 50a des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden…",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "13") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AO 1977 § 31b Abs. 3a → § 2 Abs. 1 Nr. 14 Geldwäschegesetzes -/
def w25 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (0, 0) },
    zitat := "…gesetzes oder einer Koordinierenden Stelle eines Landes nach § 50a des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden…",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "14") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AO 1977 § 31b Abs. 3a → § 2 Abs. 1 Nr. 16 Geldwäschegesetzes -/
def w26 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (0, 0) },
    zitat := "…gesetzes oder einer Koordinierenden Stelle eines Landes nach § 50a des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden…",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "16") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AO 1977 § 31b Abs. 3a → § 55 Abs. 3b Geldwäschegesetzes -/
def w27 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (0, 0) },
    zitat := "…schegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden an die zuständigen Koordinierenden Stellen nach § 50a d…",
    zielSlug := "gwg_2017", zielEinheit := "§ 55", zielPfad := { absatz := (some "3b") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- AO 1977 § 31b Abs. 4 → § 47 Abs. 3 Geldwäschegesetzes -/
def w28 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "4") }, byteSpan := (173046, 173114) },
    zitat := "(4) § 47 Absatz 3 des Geldwäschegesetzes gilt entsprechend.",
    zielSlug := "gwg_2017", zielEinheit := "§ 47", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .entsprechendeAnwendung }

/-- GwG 2017 § 50a in der Fassung von Art. 19 -/
def e1 : EinheitEintrag :=
  { enbez := "§ 50a", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" }] },
        { label := "3" }] }

/-- GwG 2017 § 50a Abs. 2 Nr. 3 → § 50 Nr. 9 gwg_2017 -/
def w29 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR182210017", giiSlug := "gwg_2017", eli := none, jurabk := "GwG 2017", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197", sourceSha256 := "e6c3dda080da5cbf6a3b3657feb8184380c09542c154e3bad8828dc2230f3d2f", einheit := "§ 50a", pfad := { absatz := (some "2"), nummer := (some "3") }, byteSpan := (0, 0) },
    zitat := "Unterstützung der jeweils zuständigen Stellen nach § 50 Nummer 9 bei der Bestimmung der Verpflichteten nach § 2 Absatz 1 Nummer 13, 14 und 16 durch Datenabrufe nach § 55 Absatz 3b und Übermittlung dieser Daten zur Aufsichtswahrnehmung nach § 51.",
    zielSlug := "gwg_2017", zielEinheit := "§ 50", zielPfad := { nummer := (some "9") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .sonstig }

/-- GwG 2017 § 50a Abs. 2 Nr. 3 → § 2 Abs. 1 Nr. 13 gwg_2017 -/
def w30 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR182210017", giiSlug := "gwg_2017", eli := none, jurabk := "GwG 2017", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197", sourceSha256 := "e6c3dda080da5cbf6a3b3657feb8184380c09542c154e3bad8828dc2230f3d2f", einheit := "§ 50a", pfad := { absatz := (some "2"), nummer := (some "3") }, byteSpan := (0, 0) },
    zitat := "Unterstützung der jeweils zuständigen Stellen nach § 50 Nummer 9 bei der Bestimmung der Verpflichteten nach § 2 Absatz 1 Nummer 13, 14 und 16 durch Datenabrufe nach § 55 Absatz 3b und Übermittlung dieser Daten zur Aufsichtswahrnehmung nach § 51.",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "13") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .sonstig }

/-- GwG 2017 § 50a Abs. 2 Nr. 3 → § 2 Abs. 1 Nr. 14 gwg_2017 -/
def w31 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR182210017", giiSlug := "gwg_2017", eli := none, jurabk := "GwG 2017", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197", sourceSha256 := "e6c3dda080da5cbf6a3b3657feb8184380c09542c154e3bad8828dc2230f3d2f", einheit := "§ 50a", pfad := { absatz := (some "2"), nummer := (some "3") }, byteSpan := (0, 0) },
    zitat := "Unterstützung der jeweils zuständigen Stellen nach § 50 Nummer 9 bei der Bestimmung der Verpflichteten nach § 2 Absatz 1 Nummer 13, 14 und 16 durch Datenabrufe nach § 55 Absatz 3b und Übermittlung dieser Daten zur Aufsichtswahrnehmung nach § 51.",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "14") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .sonstig }

/-- GwG 2017 § 50a Abs. 2 Nr. 3 → § 2 Abs. 1 Nr. 16 gwg_2017 -/
def w32 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR182210017", giiSlug := "gwg_2017", eli := none, jurabk := "GwG 2017", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197", sourceSha256 := "e6c3dda080da5cbf6a3b3657feb8184380c09542c154e3bad8828dc2230f3d2f", einheit := "§ 50a", pfad := { absatz := (some "2"), nummer := (some "3") }, byteSpan := (0, 0) },
    zitat := "Unterstützung der jeweils zuständigen Stellen nach § 50 Nummer 9 bei der Bestimmung der Verpflichteten nach § 2 Absatz 1 Nummer 13, 14 und 16 durch Datenabrufe nach § 55 Absatz 3b und Übermittlung dieser Daten zur Aufsichtswahrnehmung nach § 51.",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "16") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .sonstig }

/-- GwG 2017 § 50a Abs. 2 Nr. 3 → § 55 Abs. 3b gwg_2017 -/
def w33 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR182210017", giiSlug := "gwg_2017", eli := none, jurabk := "GwG 2017", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197", sourceSha256 := "e6c3dda080da5cbf6a3b3657feb8184380c09542c154e3bad8828dc2230f3d2f", einheit := "§ 50a", pfad := { absatz := (some "2"), nummer := (some "3") }, byteSpan := (0, 0) },
    zitat := "Unterstützung der jeweils zuständigen Stellen nach § 50 Nummer 9 bei der Bestimmung der Verpflichteten nach § 2 Absatz 1 Nummer 13, 14 und 16 durch Datenabrufe nach § 55 Absatz 3b und Übermittlung dieser Daten zur Aufsichtswahrnehmung nach § 51.",
    zielSlug := "gwg_2017", zielEinheit := "§ 55", zielPfad := { absatz := (some "3b") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .sonstig }

/-- GwG 2017 § 50a Abs. 2 Nr. 3 → § 51 gwg_2017 -/
def w34 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR182210017", giiSlug := "gwg_2017", eli := none, jurabk := "GwG 2017", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197", sourceSha256 := "e6c3dda080da5cbf6a3b3657feb8184380c09542c154e3bad8828dc2230f3d2f", einheit := "§ 50a", pfad := { absatz := (some "2"), nummer := (some "3") }, byteSpan := (0, 0) },
    zitat := "Unterstützung der jeweils zuständigen Stellen nach § 50 Nummer 9 bei der Bestimmung der Verpflichteten nach § 2 Absatz 1 Nummer 13, 14 und 16 durch Datenabrufe nach § 55 Absatz 3b und Übermittlung dieser Daten zur Aufsichtswahrnehmung nach § 51.",
    zielSlug := "gwg_2017", zielEinheit := "§ 51", zielPfad := {},
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .sonstig }

/-- Art. 10 → ao_1977 (Stichtag("Tag nach der Verkündung")) -/
def art_10 : Aenderungsartikel :=
  { bezeichnung := "Art. 10", zielSlug := "ao_1977",
    inkrafttreten := .stichtag "Tag nach der Verkündung",
    ops := [.insertParagrafMit e0 [w0, w1, w2, w3, w4, w5, w6, w7, w8, w9, w10, w11, w12, w13, w14, w15, w16, w17, w18, w19, w20, w21, w22, w23, w24, w25, w26, w27, w28]] }

/-- Art. 19 → gwg_2017 (Stichtag("Tag nach der Verkündung")) -/
def art_19 : Aenderungsartikel :=
  { bezeichnung := "Art. 19", zielSlug := "gwg_2017",
    inkrafttreten := .stichtag "Tag nach der Verkündung",
    ops := [.insertParagrafMit e1 [w29, w30, w31, w32, w33, w34]] }

/-- Art. 26 Abs. 3 (betrifft Art. 13 Nr. 1 Buchst. b): Inkrafttreten ereignisabhängig bzw. nicht lesbar – nie angewendet. -/
def offen_art_26_abs_3 : Aenderungsartikel :=
  { bezeichnung := "Art. 26 Abs. 3", zielSlug := "",
    inkrafttreten := .ereignisabhaengig "Tag, an dem die Generalzolldirektion ihre innerorganisatorische Zielstruktur eingenommen hat; Bekanntgabe durch das Bundesministerium der Finanzen im Bundesanzeiger",
    ops := [] }

/-- Art. 26 Abs. 5 (betrifft Art. 23 Abs. 9): Inkrafttreten ereignisabhängig bzw. nicht lesbar – nie angewendet. -/
def offen_art_26_abs_5 : Aenderungsartikel :=
  { bezeichnung := "Art. 26 Abs. 5", zielSlug := "",
    inkrafttreten := .ereignisabhaengig "Tag, an dem die technischen Voraussetzungen zur Speicherung der Daten nach § 3 Absatz 1 Nummer 11 und § 29 Nummer 4 des AZR-Gesetzes im Ausländerzentralregister vorliegen; Bekanntgabe durch das Bundesministerium des Innern im Bundesgesetzblatt",
    ops := [] }

/-- Art. 26 Abs. 6 (betrifft Art. 9): Inkrafttreten ereignisabhängig bzw. nicht lesbar – nie angewendet. -/
def offen_art_26_abs_6 : Aenderungsartikel :=
  { bezeichnung := "Art. 26 Abs. 6", zielSlug := "",
    inkrafttreten := .ereignisabhaengig "Tag der Inbetriebnahme des Europäischen Reiseinformations- und -genehmigungssystems (Beschluss der Kommission gemäß Artikel 88 Absatz 1 der Verordnung (EU) 2018/1240); Bekanntgabe durch das Bundesministerium des Innern im Bundesgesetzblatt",
    ops := [] }

def alle : List Aenderungsartikel :=
  [art_10, art_19, offen_art_26_abs_3, offen_art_26_abs_5, offen_art_26_abs_6]

/-- Rechtsstand nach Stichtag 1 (Tag nach der Verkündung). -/
def stand1 : Rechtsstand := anwendeBatch stand0 alle tag1

set_option maxRecDepth 200000 in
/-- Stichtag 1 („Tag nach der Verkündung“): behobene Bestandsfehler. -/
theorem stichtag1_behoben :
    (behoben stand0 stand1).map Verweis.stelle =
      [("ao_1977 § 31b", "gwg_2017 § 50c")] := by decide +kernel

set_option maxRecDepth 200000 in
/-- Stichtag 1 („Tag nach der Verkündung“): neu eingeführte Fehler (vorwärts und rückwärts). -/
theorem stichtag1_neu :
    (neuGebrochen stand0 stand1).map Verweis.stelle =
      [] := by decide +kernel

/-- Am Stichtag 1 („Tag nach der Verkündung“) unentscheidbar: ereignisabhängige Inkrafttretensregeln. -/
theorem stichtag1_unentscheidbar : unentscheidbareArtikel alle tag1 = ["Art. 26 Abs. 3", "Art. 26 Abs. 5", "Art. 26 Abs. 6"] := by decide

/-- Die unentscheidbaren Regeln verändern den Rechtsstand an keinem Stichtag. -/
theorem unentscheidbare_wirkungslos : anwendeBatch stand0 [offen_art_26_abs_3, offen_art_26_abs_5, offen_art_26_abs_6] tag1 = stand0 :=
  anwendeBatch_ereignis_noop stand0 [offen_art_26_abs_3, offen_art_26_abs_5, offen_art_26_abs_6] tag1 (by
    intro a h
    simp only [List.mem_cons, List.not_mem_nil, or_false] at h
    rcases h with h | h | h
    all_goals (subst h; exact ⟨_, rfl⟩))

end LeanRecht.Certs.CI_BR_Drs_692_26_4199d73b
