-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_A19:§ 4#erlass:bshg`

Geschäftsordnung des Stadtrats § 4 Nr. 26 nennt dynamisch das Bundessozialhilfegesetz (aufgehoben ab 20050101) — Prüfstatus .zielAufgehoben.

* Satzung: Stadtrecht Nr. A19 (Geschäftsordnung des Stadtrats) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/A19.html
* Kategorie: `AufgehobenesGesetz`, Konfidenz: `Hoch`
* Fundtext: „Bundessozialhilfegesetz“
* Zitat: „Ausreichung von Darlehen (ausgenommen Personalbaudarlehen, Umzugsdarlehen, Darlehen nach dem Bundessozialhilfegesetz und dem Bundesversorgungsgesetz);“
* Quelle: `data/muenchen/ortsrecht/A19.md` (SHA-256 `3e406904eb6e9e8dac8b452c4d977402538075776b70a19f5a0dc962d4ea17de`), Bytes [14734, 14757)
* Aufgehoben ab 20050101 — Nachfolger: Zwölftes Buch Sozialgesetzbuch (SGB XII) — Beleg: aufgehoben durch Art. 68 Abs. 1 Nr. 1 des Gesetzes zur Einordnung des Sozialhilferechts in das Sozialgesetzbuch vom 27.12.2003 (BGBl. I S. 3022) mit Wirkung vom 01.01.2005
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/A19/version32/0.html): `echter_fehler`, Nachfolgenorm SGB XII — Der Wortlaut begründet Prüfbedarf für neue Darlehen; für einen konkreten Zuständigkeitsfehler fehlt ein Vollzugsfall.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.E_muc_A19_4_erlass_bshg_2e59b9af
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
  { quelle := { bjnrDoknr := "MUC-A19", giiSlug := "muc_a19", eli := none, jurabk := "Geschäftsordnung des Stadtrats", fassungStand := "Stadtrecht Nr. A19, Fassung gültig ab 2026-09-30", sourceSha256 := "3e406904eb6e9e8dac8b452c4d977402538075776b70a19f5a0dc962d4ea17de", einheit := "§ 4", pfad := { nummer := (some "26") }, byteSpan := (14734, 14757) },
    zitat := "Ausreichung von Darlehen (ausgenommen Personalbaudarlehen, Umzugsdarlehen, Darlehen nach dem Bundessozialhilfegesetz und dem Bundesversorgungsgesetz);",
    erlassId := "bshg", zeitbindung := .dynamisch }

theorem befund : pruefeErlass register 20261214 nennung = .zielAufgehoben := by decide +kernel

/-- Dieselbe Nennung als statische Fassung wäre nie ein Bruch. -/
theorem statisch_waere_offen :
    pruefeErlass register 20261214 { nennung with zeitbindung := .statisch "vom …" } = .datenlageOffen := by
  decide +kernel

end LeanRecht.Muenchen.Certs.E_muc_A19_4_erlass_bshg_2e59b9af
