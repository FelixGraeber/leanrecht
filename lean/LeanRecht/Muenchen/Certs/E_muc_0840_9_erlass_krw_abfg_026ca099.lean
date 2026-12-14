-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0840:§ 9#erlass:krw_abfg`

LändeanlageS § 9 Abs. 2 nennt dynamisch das Kreislaufwirtschafts- und Abfallgesetz (aufgehoben ab 20120601) — Prüfstatus .zielAufgehoben.

* Satzung: Stadtrecht Nr. 840 (LändeanlageS) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/840.html
* Kategorie: `AufgehobenesGesetzBussgeld`, Konfidenz: `Hoch`
* Fundtext: „Kreislaufwirtschafts- und Abfallgesetz“
* Zitat: „3 Kreislaufwirtschafts- und Abfallgesetz mit Geldbuße geahndet werden.“
* Quelle: `data/muenchen/ortsrecht/0840.md` (SHA-256 `5455cc4dffe4deafa6621dc4cd9184c702cceece418d4ba5ada7398d47458b10`), Bytes [8265, 8303)
* Aufgehoben ab 20120601 — Nachfolger: Kreislaufwirtschaftsgesetz (KrWG) — Beleg: aufgehoben durch Art. 6 Abs. 1 Satz 2 des Gesetzes zur Neuordnung des Kreislaufwirtschafts- und Abfallrechts vom 24.02.2012 (BGBl. I S. 212) mit Wirkung vom 01.06.2012
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/840/version1/0.html): `echter_fehler`, Nachfolgenorm § 69 KrWG — Das aufgehobene Gesetz ist als heutige Bußgeldfundstelle unbrauchbar. Ob ein Verhalten heute § 69 KrWG erfüllt, hängt vom jeweiligen Tatbestand ab.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.E_muc_0840_9_erlass_krw_abfg_026ca099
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
  { quelle := { bjnrDoknr := "MUC-840", giiSlug := "muc_0840", eli := none, jurabk := "LändeanlageS", fassungStand := "Stadtrecht Nr. 840, Fassung gültig ab 2000-11-29", sourceSha256 := "5455cc4dffe4deafa6621dc4cd9184c702cceece418d4ba5ada7398d47458b10", einheit := "§ 9", pfad := { absatz := (some "2") }, byteSpan := (8265, 8303) },
    zitat := "3 Kreislaufwirtschafts- und Abfallgesetz mit Geldbuße geahndet werden.",
    erlassId := "krw_abfg", zeitbindung := .dynamisch }

theorem befund : pruefeErlass register 20261214 nennung = .zielAufgehoben := by decide +kernel

/-- Dieselbe Nennung als statische Fassung wäre nie ein Bruch. -/
theorem statisch_waere_offen :
    pruefeErlass register 20261214 { nennung with zeitbindung := .statisch "vom …" } = .datenlageOffen := by
  decide +kernel

end LeanRecht.Muenchen.Certs.E_muc_0840_9_erlass_krw_abfg_026ca099
