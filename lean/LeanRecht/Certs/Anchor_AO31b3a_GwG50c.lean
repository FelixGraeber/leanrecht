-- leanrecht:generated (anchor-check) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Anker: AO § 31b Abs. 3a → GwG § 50c (BR-Drs. 692/26)

Gesetz für mehr Gerechtigkeit durch die Stärkung der Zollverwaltung und die Bekämpfung der Finanzkriminalität (Gesetzesbeschluss des Deutschen Bundestages vom 12. November 2026)

Quelle: https://dserver.bundestag.de/brd/2026/0692-26.pdf (SHA-256 `6810cb23dc066047737877eac7b67894a398979d10c016793c853c287fe68380`, abgerufen 2026-12-09)

Hinweis: Wortlaut von Art. 10 (S. 68), Art. 19 Nr. 30 (S. 104) und Art. 26 (S. 206–207) wörtlich aus der amtlichen PDF übernommen. Modelliert sind nur die Befehle, die AO § 31b Abs. 3a und GwG § 50a betreffen; die übrigen Nummern von Art. 19, die weitere Änderung von AO § 31b durch Art. 11 (Grundtermin 1. Januar 2027) und alle übrigen Artikel sind nicht modelliert. Art. 9, Art. 13 und Art. 23 Abs. 9 tragen nur ihren Inkrafttretenszeitpunkt nach Art. 26.

Inkrafttreten (Art. 26, S. 206–207):
* (1) Dieses Gesetz tritt vorbehaltlich der Absätze 2 bis 6 am 1. Januar 2027 in Kraft.
* (2) Die Artikel 10, 17, 19 und 23 Absatz 10 treten am Tag nach der Verkündung in Kraft.
* (3) Artikel 13 Nummer 1 Buchstabe b tritt an dem Tag in Kraft, an dem die Generalzolldirektion ihre innerorganisatorische Zielstruktur eingenommen hat. Das Bundesministerium der Finanzen gibt diesen Tag im Bundesanzeiger bekannt.
* (4) Artikel 13 Nummer 2 bis 4 tritt am 1. Januar 2028 in Kraft.
* (5) Artikel 23 Absatz 9 tritt an dem Tag in Kraft, an dem die technischen Voraussetzungen zur Speicherung der Daten nach § 3 Absatz 1 Nummer 11 und § 29 Nummer 4 des AZR-Gesetzes im Ausländerzentralregister vorliegen. Das Bundesministerium des Innern gibt den Tag des Inkrafttretens im Bundesgesetzblatt bekannt.
* (6) Artikel 9 tritt am Tag der Inbetriebnahme des Europäischen Reiseinformations- und -genehmigungssystems, das durch Beschluss der Kommission gemäß Artikel 88 Absatz 1 der Verordnung (EU) 2018/1240 festgelegt wird, in Kraft. Das Bundesministerium des Innern gibt den Tag des Inkrafttretens im Bundesgesetzblatt bekannt.

* Zitierende Stelle: `data/gii/xml/ao_1977/BJNR006130976.xml` (SHA-256 `01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597`), Bytes [172307, 173046)
* Wortlaut: „(3a) Die Finanzbehörden übermitteln einer Koordinierenden Stelle eines Landes nach § 50c des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder Nummer 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden an die zuständigen Koordinierenden Stellen nach § 50c des Geldwäschegesetzes übermittelten Daten können von diesen an die zuständigen Aufsichtsbehörden nach § 50 Nummer 9 des Geldwäschegesetzes zur Erfüllung ihrer Aufgaben nach dem Geldwäschegesetz weitergegeben werden.“
* Ziel: `data/gii/xml/gwg_2017/BJNR182210017.xml` (SHA-256 `e6c3dda080da5cbf6a3b3657feb8184380c09542c154e3bad8828dc2230f3d2f`, Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197)
* Teilimport: `data/gii/xml/gwg_2017/BJNR182210017.xml [abgeschnitten bei Byte 304235]` (SHA-256 `f6ee7d4fea7f46126b7bf380ad351f57998cc58e6727d720c1928629845ea212`)
-/

namespace LeanRecht.Certs.Anchor_AO31b3a_GwG50c
open LeanRecht

def tag : String := "Tag nach der Verkündung"

def gwgIst : DokumentIndex :=
  { bjnrDoknr := "BJNR182210017"
    giiSlug := "gwg_2017"
    sourceSha256 := "e6c3dda080da5cbf6a3b3657feb8184380c09542c154e3bad8828dc2230f3d2f"
    fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht", status := .unbekannt },
      { enbez := "§ 1" },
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
      { enbez := "§ 28" },
      { enbez := "§ 28a" },
      { enbez := "§ 29" },
      { enbez := "§ 30" },
      { enbez := "§ 31" },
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
      { enbez := "§ 45" },
      { enbez := "§ 46" },
      { enbez := "§ 47" },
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
      { enbez := "§ 51" },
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
      { enbez := "§ 56" },
      { enbez := "§ 57" },
      { enbez := "§ 58", status := .weggefallen },
      { enbez := "§ 59" },
      { enbez := "Anlage 1" },
      { enbez := "Anlage 2" }] }

/-- Real abgeschnittener GwG-Import (alle Einheiten vor § 50). -/
def gwgTeil : DokumentIndex :=
  { bjnrDoknr := "BJNR182210017"
    giiSlug := "gwg_2017"
    sourceSha256 := "f6ee7d4fea7f46126b7bf380ad351f57998cc58e6727d720c1928629845ea212"
    fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197"
    vollstaendig := false
    einheiten := [
      { enbez := "Inhaltsübersicht", status := .unbekannt },
      { enbez := "§ 1" },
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
      { enbez := "§ 28" },
      { enbez := "§ 28a" },
      { enbez := "§ 29" },
      { enbez := "§ 30" },
      { enbez := "§ 31" },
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
      { enbez := "§ 45" },
      { enbez := "§ 46" },
      { enbez := "§ 47" },
      { enbez := "§ 48" },
      { enbez := "§ 49" }] }

/-- § 50c Geldwäschegesetzes -/
def v0 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (172307, 173046) },
    zitat := "(3a) Die Finanzbehörden übermitteln einer Koordinierenden Stelle eines Landes nach § 50c des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder Nummer 16 des Geldwäschegesetzes nach Maßgabe des § 55 …",
    zielSlug := "gwg_2017", zielEinheit := "§ 50c", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- § 2 Abs. 1 Nr. 13 Geldwäschegesetzes -/
def v1 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (172307, 173046) },
    zitat := "… übermitteln einer Koordinierenden Stelle eines Landes nach § 50c des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder Nummer 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden…",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "13") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- § 2 Abs. 1 Nr. 14 Geldwäschegesetzes -/
def v2 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (172307, 173046) },
    zitat := "… übermitteln einer Koordinierenden Stelle eines Landes nach § 50c des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder Nummer 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden…",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "14") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- § 2 Abs. 1 Nr. 16 Geldwäschegesetzes -/
def v3 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (172307, 173046) },
    zitat := "… übermitteln einer Koordinierenden Stelle eines Landes nach § 50c des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder Nummer 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden…",
    zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "16") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- § 55 Abs. 3b Geldwäschegesetzes -/
def v4 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (172307, 173046) },
    zitat := "…setzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder Nummer 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden an die zuständigen Koordinierenden Stellen nach § 50c d…",
    zielSlug := "gwg_2017", zielEinheit := "§ 55", zielPfad := { absatz := (some "3b") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- § 50 Nr. 9 Geldwäschegesetzes -/
def v5 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (172307, 173046) },
    zitat := "…Finanzbehörden an die zuständigen Koordinierenden Stellen nach § 50c des Geldwäschegesetzes übermittelten Daten können von diesen an die zuständigen Aufsichtsbehörden nach § 50 Nummer 9 des Geldwäschegesetzes zur Erfüllung ihrer Aufgaben nach dem Geldwäschegesetz weitergegeben werden.",
    zielSlug := "gwg_2017", zielEinheit := "§ 50", zielPfad := { nummer := (some "9") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

def stand : Rechtsstand :=
  { dokumente := [gwgIst], verweise := [v0, v1, v2, v3, v4, v5] }

def art9 : Aenderungsartikel :=
  { bezeichnung := "Art. 9", zielSlug := "schwarzarbg_2004", inkrafttreten := .ereignisabhaengig "Tag der Inbetriebnahme des Europäischen Reiseinformations- und -genehmigungssystems (Beschluss der Kommission gemäß Artikel 88 Absatz 1 der Verordnung (EU) 2018/1240); Bekanntgabe durch das Bundesministerium des Innern im Bundesgesetzblatt",
    ops := [.eventDependentUndecidable "Weitere Änderung des Schwarzarbeitsbekämpfungsgesetzes (Wortlaut nicht modelliert)"] }

def art10 : Aenderungsartikel :=
  { bezeichnung := "Art. 10", zielSlug := "ao_1977", inkrafttreten := .stichtag "Tag nach der Verkündung",
    ops := [.replaceAbsatz "§ 31b" { label := "3a" }
        [{ quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (0, 0) },
              zitat := "(3a) Die Finanzbehörden übermitteln einer Aufsichtsbehörde der Länder nach § 50 Nummer 9 des Geldwäschegesetzes oder einer Koordinierenden Stelle eines Landes nach § 50a des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Abs…",
              zielSlug := "gwg_2017", zielEinheit := "§ 50", zielPfad := { nummer := (some "9") },
              zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig },
         { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (0, 0) },
              zitat := "(3a) Die Finanzbehörden übermitteln einer Aufsichtsbehörde der Länder nach § 50 Nummer 9 des Geldwäschegesetzes oder einer Koordinierenden Stelle eines Landes nach § 50a des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz …",
              zielSlug := "gwg_2017", zielEinheit := "§ 50a", zielPfad := {},
              zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig },
         { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (0, 0) },
              zitat := "…gesetzes oder einer Koordinierenden Stelle eines Landes nach § 50a des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden…",
              zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "13") },
              zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung },
         { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (0, 0) },
              zitat := "…gesetzes oder einer Koordinierenden Stelle eines Landes nach § 50a des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden…",
              zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "14") },
              zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung },
         { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (0, 0) },
              zitat := "…gesetzes oder einer Koordinierenden Stelle eines Landes nach § 50a des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden…",
              zielSlug := "gwg_2017", zielEinheit := "§ 2", zielPfad := { absatz := (some "1"), nummer := (some "16") },
              zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung },
         { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 31b", pfad := { absatz := (some "3a") }, byteSpan := (0, 0) },
              zitat := "…schegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden an die zuständigen Koordinierenden Stellen nach § 50a d…",
              zielSlug := "gwg_2017", zielEinheit := "§ 55", zielPfad := { absatz := (some "3b") },
              zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }]] }

def art13_nr_1_buchst_b : Aenderungsartikel :=
  { bezeichnung := "Art. 13 Nr. 1 Buchst. b", zielSlug := "bbesg", inkrafttreten := .ereignisabhaengig "Tag, an dem die Generalzolldirektion ihre innerorganisatorische Zielstruktur eingenommen hat; Bekanntgabe durch das Bundesministerium der Finanzen im Bundesanzeiger",
    ops := [.eventDependentUndecidable "Änderung des Bundesbesoldungsgesetzes (Wortlaut nicht modelliert)"] }

def art13_nr_2_4 : Aenderungsartikel :=
  { bezeichnung := "Art. 13 Nr. 2–4", zielSlug := "bbesg", inkrafttreten := .stichtag "1. Januar 2028",
    ops := [] }

def art19 : Aenderungsartikel :=
  { bezeichnung := "Art. 19", zielSlug := "gwg_2017", inkrafttreten := .stichtag "Tag nach der Verkündung",
    ops := [.insertParagraf { enbez := "§ 50a", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" }] },
        { label := "3" }] }] }

def art23_abs_9 : Aenderungsartikel :=
  { bezeichnung := "Art. 23 Abs. 9", zielSlug := "azrg-dv", inkrafttreten := .ereignisabhaengig "Tag, an dem die technischen Voraussetzungen zur Speicherung der Daten nach § 3 Absatz 1 Nummer 11 und § 29 Nummer 4 des AZR-Gesetzes im Ausländerzentralregister vorliegen; Bekanntgabe durch das Bundesministerium des Innern im Bundesgesetzblatt",
    ops := [.eventDependentUndecidable "Änderung der AZRG-Durchführungsverordnung (Wortlaut nicht modelliert)"] }

def alle : List Aenderungsartikel := [art9, art10, art13_nr_1_buchst_b, art13_nr_2_4, art19, art23_abs_9]

def alleUmgekehrt : List Aenderungsartikel := [art23_abs_9, art19, art13_nr_2_4, art13_nr_1_buchst_b, art10, art9]

set_option maxRecDepth 200000 in
/-- Geltende Fassung: der Verweis auf § 50c GwG geht ins Leere. -/
theorem ist_stand : pruefeAlle stand = [.zielFehltInVollstaendigemDokument, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden] := by decide

set_option maxRecDepth 200000 in
/-- Art. 10 allein: AO § 31b Abs. 3a nennt danach § 50a statt § 50c GwG; § 50a fehlt
noch, bis Art. 19 es am selben Stichtag einfügt. -/
theorem naiv_nur_art10 :
    "§ 50c" ∈ zieleVon stand "ao_1977" "§ 31b" (some "3a") ∧
    "§ 50a" ∉ zieleVon stand "ao_1977" "§ 31b" (some "3a") ∧
    "§ 50a" ∈ zieleVon (anwendeBatch stand [art10] tag) "ao_1977" "§ 31b" (some "3a") ∧
    "§ 50c" ∉ zieleVon (anwendeBatch stand [art10] tag) "ao_1977" "§ 31b" (some "3a") ∧
    statusFuer (anwendeBatch stand [art10] tag) "§ 50a" = [.zielFehltInVollstaendigemDokument] ∧
    statusFuer (anwendeBatch stand [art10, art19] tag) "§ 50a" = [.zielVorhanden] ∧
    pruefeAlle (anwendeBatch stand [art10] tag) = [.zielVorhanden, .zielFehltInVollstaendigemDokument, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden] := by decide

set_option maxRecDepth 200000 in
/-- Stichtags-atomar (Art. 26 Abs. 2): Art. 10 und Art. 19 gemeinsam – alle Ziele vorhanden. -/
theorem atomar : pruefeAlle (anwendeBatch stand [art10, art19] tag) = [.zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden] := by decide

set_option maxRecDepth 200000 in
/-- Alle modellierten Artikel am Stichtag (ereignisabhängige bleiben unangewendet). -/
theorem stichtag_alle : pruefeAlle (anwendeBatch stand alle tag) = [.zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden] := by decide

set_option maxRecDepth 200000 in
theorem atomar_reihenfolgeunabhaengig :
    pruefeAlle (anwendeBatch stand alleUmgekehrt tag) =
      pruefeAlle (anwendeBatch stand alle tag) := by decide

theorem ereignisabhaengig_unentscheidbar : unentscheidbareArtikel alle tag = ["Art. 9", "Art. 13 Nr. 1 Buchst. b", "Art. 23 Abs. 9"] := by decide

theorem ereignisabhaengige_wirkungslos : anwendeBatch stand [art9, art13_nr_1_buchst_b, art23_abs_9] tag = stand :=
  anwendeBatch_ereignis_noop stand [art9, art13_nr_1_buchst_b, art23_abs_9] tag (by
    intro a h
    simp only [List.mem_cons, List.not_mem_nil, or_false] at h
    rcases h with h | h | h
    all_goals (subst h; exact ⟨_, rfl⟩))

set_option maxRecDepth 200000 in
/-- Teilimport: ohne Vollständigkeitsnachweis bleibt jeder Verweis offen. -/
theorem teilimport : pruefeAlle { stand with dokumente := [gwgTeil] } = [.datenlageOffen, .datenlageOffen, .datenlageOffen, .datenlageOffen, .datenlageOffen, .datenlageOffen] := by decide

theorem teilimport_jeder_pfad (enbez : String) (p : Pfad) : pruefePfad gwgTeil enbez p = .datenlageOffen :=
  partial_import_pfad_open gwgTeil enbez p rfl

end LeanRecht.Certs.Anchor_AO31b3a_GwG50c
