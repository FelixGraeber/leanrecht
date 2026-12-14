-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0277:§ 8#erlass:krw_abfg`

Hausratsperrmüll-, Wertstoff- und Problemmüllsatzung § 8 Abs. 1 nennt dynamisch das Kreislaufwirtschafts- und Abfallgesetz (aufgehoben ab 20120601) — Prüfstatus .zielAufgehoben.

* Satzung: Stadtrecht Nr. 277 (Hausratsperrmüll-, Wertstoff- und Problemmüllsatzung) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/277.html
* Kategorie: `AufgehobenesGesetz`, Konfidenz: `Hoch`
* Fundtext: „Kreislaufwirtschafts- und Abfallgesetzes“
* Zitat: „Private Haushalte sind solche im Sinne des Kreislaufwirtschafts- und Abfallgesetzes sowie sonstige Herkunftsbereiche von Altgeräten, soweit die Beschaffenheit und Menge der dort anfallenden Altgeräte mit den in privaten Haushaltungen anfallenden Altgeräten vergleichbar sind.“
* Quelle: `data/muenchen/ortsrecht/0277.md` (SHA-256 `aa81fe5a0ae2f2eb76bd714757139d17c29b2bed2abf9892185c830ec26440f6`), Bytes [20770, 20810)
* Aufgehoben ab 20120601 — Nachfolger: Kreislaufwirtschaftsgesetz (KrWG) — Beleg: aufgehoben durch Art. 6 Abs. 1 Satz 2 des Gesetzes zur Neuordnung des Kreislaufwirtschafts- und Abfallrechts vom 24.02.2012 (BGBl. I S. 212) mit Wirkung vom 01.06.2012
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/277/version6/0.html): `echter_fehler`, Nachfolgenorm § 3 Nr. 5 ElektroG — Gewichtiger als bei Nr. 250: Das alte Gesetz trägt hier eine Definition. Die einschlägige aktuelle Definition enthält § 3 Nr. 5 ElektroG.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.E_muc_0277_8_erlass_krw_abfg_93507c30
open LeanRecht LeanRecht.Muenchen

/-- Kuratiertes Register (Stand 20261214); Namen außerhalb bleiben `datenlageOffen`. -/
def register : List ErlassEintrag := [
    { id := "baymeldeg", name := "Bayerisches Meldegesetz", aufgehobenAb := some 20151101, nachfolger := "Bundesmeldegesetz (BMG), in Kraft seit 01.11.2015" },
    { id := "bshg", name := "Bundessozialhilfegesetz", aufgehobenAb := some 20050101, nachfolger := "Zwölftes Buch Sozialgesetzbuch (SGB XII)" },
    { id := "agbshg", name := "Gesetz zur Ausführung des Bundessozialhilfegesetzes (AGBSHG)", aufgehobenAb := some 20070101, nachfolger := "Gesetz zur Ausführung der Sozialgesetze (AGSG) vom 08.12.2006" },
    { id := "bseuchg", name := "Bundes-Seuchengesetz", aufgehobenAb := some 20010101, nachfolger := "Infektionsschutzgesetz (IfSG)" },
    { id := "krw_abfg", name := "Kreislaufwirtschafts- und Abfallgesetz", aufgehobenAb := some 20120601, nachfolger := "Kreislaufwirtschaftsgesetz (KrWG)" },
    { id := "ii_wobaug", name := "Zweites Wohnungsbaugesetz", aufgehobenAb := some 20020101, nachfolger := "Wohnraumförderungsgesetz (WoFG)" },
    { id := "bbaug", name := "Bundesbaugesetz", aufgehobenAb := some 19870701, nachfolger := "Baugesetzbuch (BauGB)" },
    { id := "jwg", name := "Jugendwohlfahrtsgesetz", aufgehobenAb := some 19910101, nachfolger := "Achtes Buch Sozialgesetzbuch (SGB VIII)" },
    { id := "schwbg", name := "Schwerbehindertengesetz", aufgehobenAb := some 20010701, nachfolger := "Neuntes Buch Sozialgesetzbuch (SGB IX)" },
    { id := "auslg", name := "Ausländergesetz", aufgehobenAb := some 20050101, nachfolger := "Aufenthaltsgesetz (AufenthG)" }]

def nennung : ErlassNennung :=
  { quelle := { bjnrDoknr := "MUC-277", giiSlug := "muc_0277", eli := none, jurabk := "Hausratsperrmüll-, Wertstoff- und Problemmüllsatzung", fassungStand := "Stadtrecht Nr. 277, Fassung gültig ab 2026-07-31", sourceSha256 := "aa81fe5a0ae2f2eb76bd714757139d17c29b2bed2abf9892185c830ec26440f6", einheit := "§ 8", pfad := { absatz := (some "1") }, byteSpan := (20770, 20810) },
    zitat := "Private Haushalte sind solche im Sinne des Kreislaufwirtschafts- und Abfallgesetzes sowie sonstige Herkunftsbereiche von Altgeräten, soweit die Beschaffenheit und Menge der dort anfallenden Altgeräte mit den in privaten Haushaltungen anfallenden Altgeräten vergleichbar sind.",
    erlassId := "krw_abfg", zeitbindung := .dynamisch }

theorem befund : pruefeErlass register 20261214 nennung = .zielAufgehoben := by decide +kernel

/-- Dieselbe Nennung als statische Fassung wäre nie ein Bruch. -/
theorem statisch_waere_offen :
    pruefeErlass register 20261214 { nennung with zeitbindung := .statisch "vom …" } = .datenlageOffen := by
  decide +kernel

end LeanRecht.Muenchen.Certs.E_muc_0277_8_erlass_krw_abfg_93507c30
