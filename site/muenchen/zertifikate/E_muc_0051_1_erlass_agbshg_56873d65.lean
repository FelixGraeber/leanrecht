-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0051:§ 1#erlass:agbshg`

SozialhilfeausschussS § 1 Abs. 2 Nr. 2 nennt dynamisch das Gesetz zur Ausführung des Bundessozialhilfegesetzes (AGBSHG) (aufgehoben ab 20070101) — Prüfstatus .zielAufgehoben.

* Satzung: Stadtrecht Nr. 51 (SozialhilfeausschussS) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/51.html
* Kategorie: `AufgehobenesGesetz`, Konfidenz: `Hoch`
* Fundtext: „AGBSHG“
* Zitat: „16 AGBSHG;“
* Quelle: `data/muenchen/ortsrecht/0051.md` (SHA-256 `4297a0fa5e3aa854a8aabfdee57ad03e9e3a9fa96a5cc8480f0e7eab8547da8a`), Bytes [1560, 1566)
* Aufgehoben ab 20070101 — Nachfolger: Gesetz zur Ausführung der Sozialgesetze (AGSG) vom 08.12.2006 — Beleg: abgelöst durch das Gesetz zur Ausführung der Sozialgesetze (AGSG) vom 08.12.2006 (GVBl. S. 942), in Kraft seit 01.01.2007
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/51/version1/0.html): `echter_fehler`, Nachfolgenorm AGSG, Teil 10 — Das bayerische Ausführungsrecht zur Sozialhilfe steht heute im AGSG (Teil 10).
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.E_muc_0051_1_erlass_agbshg_56873d65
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
  { quelle := { bjnrDoknr := "MUC-51", giiSlug := "muc_0051", eli := none, jurabk := "SozialhilfeausschussS", fassungStand := "Stadtrecht Nr. 51, Fassung gültig ab 1990-07-18", sourceSha256 := "4297a0fa5e3aa854a8aabfdee57ad03e9e3a9fa96a5cc8480f0e7eab8547da8a", einheit := "§ 1", pfad := { absatz := (some "2"), nummer := (some "2") }, byteSpan := (1560, 1566) },
    zitat := "16 AGBSHG;",
    erlassId := "agbshg", zeitbindung := .dynamisch }

theorem befund : pruefeErlass register 20261214 nennung = .zielAufgehoben := by decide +kernel

/-- Dieselbe Nennung als statische Fassung wäre nie ein Bruch. -/
theorem statisch_waere_offen :
    pruefeErlass register 20261214 { nennung with zeitbindung := .statisch "vom …" } = .datenlageOffen := by
  decide +kernel

end LeanRecht.Muenchen.Certs.E_muc_0051_1_erlass_agbshg_56873d65
