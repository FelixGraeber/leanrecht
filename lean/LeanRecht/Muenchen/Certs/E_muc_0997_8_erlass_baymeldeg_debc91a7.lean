-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0997:§ 8#erlass:baymeldeg`

ZwStS § 8 Abs. 1 nennt dynamisch das Bayerisches Meldegesetz (aufgehoben ab 20151101) — Prüfstatus .zielAufgehoben.

* Satzung: Stadtrecht Nr. 997 (ZwStS) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/997.html
* Kategorie: `AufgehobenesGesetz`, Konfidenz: `Hoch`
* Fundtext: „Bayerischen Meldegesetz“
* Zitat: „Die Anmeldung oder Abmeldung von Personen nach dem Bayerischen Meldegesetz gilt als Anzeige im Sinne dieser Vorschrift.“
* Quelle: `data/muenchen/ortsrecht/0997.md` (SHA-256 `ffac5b4a1144dd74c487c96e64836116f8bc35f5f0ada51a6c6e985e5d82dc28`), Bytes [5831, 5854)
* Aufgehoben ab 20151101 — Nachfolger: Bundesmeldegesetz (BMG), in Kraft seit 01.11.2015 — Beleg: Melderecht seit 01.11.2015 bundeseinheitlich im BMG (Art. 4 MeldFortG i. d. F. des G v. 20.11.2014, BGBl. I S. 1738); das Bayerische Meldegesetz ist außer Kraft
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/997/version2/0.html): `echter_fehler`, Nachfolgenorm § 17 BMG — Echter Verweisfehler, im Vollzug abgemildert: München versendet nach Anmeldung einer Nebenwohnung regelmäßig das Steuerformular.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.E_muc_0997_8_erlass_baymeldeg_debc91a7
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
  { quelle := { bjnrDoknr := "MUC-997", giiSlug := "muc_0997", eli := none, jurabk := "ZwStS", fassungStand := "Stadtrecht Nr. 997, Fassung gültig ab 2022-01-01", sourceSha256 := "ffac5b4a1144dd74c487c96e64836116f8bc35f5f0ada51a6c6e985e5d82dc28", einheit := "§ 8", pfad := { absatz := (some "1") }, byteSpan := (5831, 5854) },
    zitat := "Die Anmeldung oder Abmeldung von Personen nach dem Bayerischen Meldegesetz gilt als Anzeige im Sinne dieser Vorschrift.",
    erlassId := "baymeldeg", zeitbindung := .dynamisch }

theorem befund : pruefeErlass register 20261214 nennung = .zielAufgehoben := by decide +kernel

/-- Dieselbe Nennung als statische Fassung wäre nie ein Bruch. -/
theorem statisch_waere_offen :
    pruefeErlass register 20261214 { nennung with zeitbindung := .statisch "vom …" } = .datenlageOffen := by
  decide +kernel

end LeanRecht.Muenchen.Certs.E_muc_0997_8_erlass_baymeldeg_debc91a7
