-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0250:§ 1#erlass:krw_abfg`

ReinhaltungsV § 1 Abs. 3 nennt dynamisch das Kreislaufwirtschafts- und Abfallgesetz (aufgehoben ab 20120601) — Prüfstatus .zielAufgehoben.

* Satzung: Stadtrecht Nr. 250 (ReinhaltungsV) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/250.html
* Kategorie: `AufgehobenesGesetz`, Konfidenz: `Hoch`
* Fundtext: „Kreislaufwirtschafts- und Abfallgesetzes“
* Zitat: „(3) Die Vorschriften des Kreislaufwirtschafts- und Abfallgesetzes bleiben unberührt.“
* Quelle: `data/muenchen/ortsrecht/0250.md` (SHA-256 `37c898aa8ba46df135a8bdcce61bc4563b3562259903466788fc9cb8eceb0e0a`), Bytes [2104, 2144)
* Aufgehoben ab 20120601 — Nachfolger: Kreislaufwirtschaftsgesetz (KrWG) — Beleg: aufgehoben durch Art. 6 Abs. 1 Satz 2 des Gesetzes zur Neuordnung des Kreislaufwirtschafts- und Abfallrechts vom 24.02.2012 (BGBl. I S. 212) mit Wirkung vom 01.06.2012
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/250/version1/0.html): `gegenbeleg`, Nachfolgenorm KrWG — Unberührtheitsklausel: deklaratorisch, das jeweils geltende Bundesabfallrecht gilt ohnehin.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.E_muc_0250_1_erlass_krw_abfg_7959706f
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
  { quelle := { bjnrDoknr := "MUC-250", giiSlug := "muc_0250", eli := none, jurabk := "ReinhaltungsV", fassungStand := "Stadtrecht Nr. 250, Fassung gültig ab 2000-12-11", sourceSha256 := "37c898aa8ba46df135a8bdcce61bc4563b3562259903466788fc9cb8eceb0e0a", einheit := "§ 1", pfad := { absatz := (some "3") }, byteSpan := (2104, 2144) },
    zitat := "(3) Die Vorschriften des Kreislaufwirtschafts- und Abfallgesetzes bleiben unberührt.",
    erlassId := "krw_abfg", zeitbindung := .dynamisch }

theorem befund : pruefeErlass register 20261214 nennung = .zielAufgehoben := by decide +kernel

/-- Dieselbe Nennung als statische Fassung wäre nie ein Bruch. -/
theorem statisch_waere_offen :
    pruefeErlass register 20261214 { nennung with zeitbindung := .statisch "vom …" } = .datenlageOffen := by
  decide +kernel

end LeanRecht.Muenchen.Certs.E_muc_0250_1_erlass_krw_abfg_7959706f
