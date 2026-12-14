-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0852:§ 1#erlass:bshg`

Notquartiere-BenutzungsS § 1 Abs. 2 nennt dynamisch das Bundessozialhilfegesetz (aufgehoben ab 20050101) — Prüfstatus .zielAufgehoben.

* Satzung: Stadtrecht Nr. 852 (Notquartiere-BenutzungsS) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/852.html
* Kategorie: `AufgehobenesGesetz`, Konfidenz: `Hoch`
* Fundtext: „Bundessozialhilfegesetz“
* Zitat: „1 genannten Notquartiere sind keine Unterkünfte im Sinne der Unterkünfte-Benutzungssatzung und auch keine Einrichtung im Sinne von § 4 der Verordnung zur Durchführung des § 72 Bundessozialhilfegesetz (BSHG).“
* Quelle: `data/muenchen/ortsrecht/0852.md` (SHA-256 `a23362672d734c226cdcf49a4afae2f67bc7e9bb9c5006cd4d4a2731c65a41ab`), Bytes [1876, 1899)
* Aufgehoben ab 20050101 — Nachfolger: Zwölftes Buch Sozialgesetzbuch (SGB XII) — Beleg: aufgehoben durch Art. 68 Abs. 1 Nr. 1 des Gesetzes zur Einordnung des Sozialhilferechts in das Sozialgesetzbuch vom 27.12.2003 (BGBl. I S. 3022) mit Wirkung vom 01.01.2005
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/852/version1/0.html): `echter_fehler` — Echter Verweisfehler, aber das unmittelbare Ziel ist § 4 der Durchführungsverordnung zu § 72 BSHG, nicht das BSHG selbst. Die heutige Verordnung (BSHG§72DV 2001, „Verordnung zur Durchführung der Hilfe zur Überwindung besonderer sozialer Schwierigkeiten“) regelt in § 4 die Erhaltung und Beschaffung einer Wohnung, keine Einrichtungen.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.E_muc_0852_1_erlass_bshg_17ddbd41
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
  { quelle := { bjnrDoknr := "MUC-852", giiSlug := "muc_0852", eli := none, jurabk := "Notquartiere-BenutzungsS", fassungStand := "Stadtrecht Nr. 852, Fassung gültig ab 2014-04-15", sourceSha256 := "a23362672d734c226cdcf49a4afae2f67bc7e9bb9c5006cd4d4a2731c65a41ab", einheit := "§ 1", pfad := { absatz := (some "2") }, byteSpan := (1876, 1899) },
    zitat := "1 genannten Notquartiere sind keine Unterkünfte im Sinne der Unterkünfte-Benutzungssatzung und auch keine Einrichtung im Sinne von § 4 der Verordnung zur Durchführung des § 72 Bundessozialhilfegesetz (BSHG).",
    erlassId := "bshg", zeitbindung := .dynamisch }

theorem befund : pruefeErlass register 20261214 nennung = .zielAufgehoben := by decide +kernel

/-- Dieselbe Nennung als statische Fassung wäre nie ein Bruch. -/
theorem statisch_waere_offen :
    pruefeErlass register 20261214 { nennung with zeitbindung := .statisch "vom …" } = .datenlageOffen := by
  decide +kernel

end LeanRecht.Muenchen.Certs.E_muc_0852_1_erlass_bshg_17ddbd41
