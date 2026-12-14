-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0591:§ 3#erlass:bshg`

Heilpädagogische TagesstätteS (Allescherstraße) § 3 Abs. 1 nennt dynamisch das Bundessozialhilfegesetz (aufgehoben ab 20050101) — Prüfstatus .zielAufgehoben.

* Satzung: Stadtrecht Nr. 591 (Heilpädagogische TagesstätteS (Allescherstraße)) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/591.html
* Kategorie: `AufgehobenesGesetz`, Konfidenz: `Hoch`
* Fundtext: „Bundessozialhilfegesetzes“
* Zitat: „1 Bayerisches Kinder- und Jugendhilfegesetz, §§ 39, 40 des Bundessozialhilfegesetzes Eingliederungshilfe gewährt wird.“
* Quelle: `data/muenchen/ortsrecht/0591.md` (SHA-256 `b3cb79b10e225c7088cd7790876663549b31bf2f89e490b255d0b098f55d4821`), Bytes [2782, 2807)
* Aufgehoben ab 20050101 — Nachfolger: Zwölftes Buch Sozialgesetzbuch (SGB XII) — Beleg: aufgehoben durch Art. 68 Abs. 1 Nr. 1 des Gesetzes zur Einordnung des Sozialhilferechts in das Sozialgesetzbuch vom 27.12.2003 (BGBl. I S. 3022) mit Wirkung vom 01.01.2005
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/591/version1/0.html): `echter_fehler`, Nachfolgenorm § 99 SGB IX — Die Aufnahme knüpft an die Eingliederungshilfe des BSHG an; heute ist das Eingliederungshilferecht des SGB IX einschlägig.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.E_muc_0591_3_erlass_bshg_68b88ed1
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
  { quelle := { bjnrDoknr := "MUC-591", giiSlug := "muc_0591", eli := none, jurabk := "Heilpädagogische TagesstätteS (Allescherstraße)", fassungStand := "Stadtrecht Nr. 591, Fassung gültig ab 1996-05-10", sourceSha256 := "b3cb79b10e225c7088cd7790876663549b31bf2f89e490b255d0b098f55d4821", einheit := "§ 3", pfad := { absatz := (some "1") }, byteSpan := (2782, 2807) },
    zitat := "1 Bayerisches Kinder- und Jugendhilfegesetz, §§ 39, 40 des Bundessozialhilfegesetzes Eingliederungshilfe gewährt wird.",
    erlassId := "bshg", zeitbindung := .dynamisch }

theorem befund : pruefeErlass register 20261214 nennung = .zielAufgehoben := by decide +kernel

/-- Dieselbe Nennung als statische Fassung wäre nie ein Bruch. -/
theorem statisch_waere_offen :
    pruefeErlass register 20261214 { nennung with zeitbindung := .statisch "vom …" } = .datenlageOffen := by
  decide +kernel

end LeanRecht.Muenchen.Certs.E_muc_0591_3_erlass_bshg_68b88ed1
