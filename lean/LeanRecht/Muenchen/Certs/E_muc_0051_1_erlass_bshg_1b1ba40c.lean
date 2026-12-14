-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0051:§ 1#erlass:bshg`

SozialhilfeausschussS § 1 Abs. 2 Nr. 1 nennt dynamisch das Bundessozialhilfegesetz (aufgehoben ab 20050101) — Prüfstatus .zielAufgehoben.

* Satzung: Stadtrecht Nr. 51 (SozialhilfeausschussS) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/51.html
* Kategorie: `AufgehobenesGesetz`, Konfidenz: `Hoch`
* Fundtext: „BSHG“
* Zitat: „Vorbereitung des Einzelplanes 4 – Teil Sozialhilfe im Sinne der §§ 1, 8 und 10 BSHG – des Kommunalen Haushaltsplanes;“
* Quelle: `data/muenchen/ortsrecht/0051.md` (SHA-256 `4297a0fa5e3aa854a8aabfdee57ad03e9e3a9fa96a5cc8480f0e7eab8547da8a`), Bytes [1474, 1478)
* Aufgehoben ab 20050101 — Nachfolger: Zwölftes Buch Sozialgesetzbuch (SGB XII) — Beleg: aufgehoben durch Art. 68 Abs. 1 Nr. 1 des Gesetzes zur Einordnung des Sozialhilferechts in das Sozialgesetzbuch vom 27.12.2003 (BGBl. I S. 3022) mit Wirkung vom 01.01.2005
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/51/version1/0.html): `echter_fehler`, Nachfolgenorm SGB XII — Der alte Verweis steht im Aufgabenkatalog; für die heutige Zuständigkeit ist das SGB XII maßgeblich.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.E_muc_0051_1_erlass_bshg_1b1ba40c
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
  { quelle := { bjnrDoknr := "MUC-51", giiSlug := "muc_0051", eli := none, jurabk := "SozialhilfeausschussS", fassungStand := "Stadtrecht Nr. 51, Fassung gültig ab 1990-07-18", sourceSha256 := "4297a0fa5e3aa854a8aabfdee57ad03e9e3a9fa96a5cc8480f0e7eab8547da8a", einheit := "§ 1", pfad := { absatz := (some "2"), nummer := (some "1") }, byteSpan := (1474, 1478) },
    zitat := "Vorbereitung des Einzelplanes 4 – Teil Sozialhilfe im Sinne der §§ 1, 8 und 10 BSHG – des Kommunalen Haushaltsplanes;",
    erlassId := "bshg", zeitbindung := .dynamisch }

theorem befund : pruefeErlass register 20261214 nennung = .zielAufgehoben := by decide +kernel

/-- Dieselbe Nennung als statische Fassung wäre nie ein Bruch. -/
theorem statisch_waere_offen :
    pruefeErlass register 20261214 { nennung with zeitbindung := .statisch "vom …" } = .datenlageOffen := by
  decide +kernel

end LeanRecht.Muenchen.Certs.E_muc_0051_1_erlass_bshg_1b1ba40c
