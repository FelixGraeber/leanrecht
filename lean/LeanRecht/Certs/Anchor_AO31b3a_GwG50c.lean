-- leanrecht:generated (anchor-check) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Anker: AO § 31b Abs. 3a → GwG § 50c (BR-Drs. 692/26)

Hinweis: Arbeitsmodell nach Plan B v2: Artikelzuordnung, Inkrafttreten und Wortlaut sind modelliert und NICHT gegen den Originaltext der Drucksache geprüft. Der Text von § 50a GwG ist ein Platzhalter; geprüft wird nur die Verweisstruktur.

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

def art10 : Aenderungsartikel :=
  { bezeichnung := "Art. 10", zielSlug := "ao_1977", inkrafttreten := .stichtag "Tag nach der Verkündung",
    ops := [.replaceWords "§ 31b" (some "3a") "§ 50c" "§ 50a"] }

def art19 : Aenderungsartikel :=
  { bezeichnung := "Art. 19", zielSlug := "gwg_2017", inkrafttreten := .stichtag "Tag nach der Verkündung",
    ops := [.insertParagraf { enbez := "§ 50a", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2" }] }] }

def art26 : Aenderungsartikel :=
  { bezeichnung := "Art. 26", zielSlug := "gwg_2017", inkrafttreten := .ereignisabhaengig "an dem Tag, an dem die Voraussetzungen nach Bekanntmachung des Bundesministeriums der Finanzen im Bundesgesetzblatt vorliegen",
    ops := [.eventDependentUndecidable "Folgeänderung, deren Inkrafttreten von einem bekanntzumachenden Ereignis abhängt"] }

set_option maxRecDepth 200000 in
/-- Geltende Fassung: der Verweis auf § 50c GwG geht ins Leere. -/
theorem ist_stand : pruefeAlle stand = [.zielFehltInVollstaendigemDokument, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden] := by decide

set_option maxRecDepth 200000 in
/-- Art. 10 allein: der umgestellte Verweis zeigt auf das noch fehlende § 50a GwG. -/
theorem naiv_nur_art10 : pruefeAlle (anwendeBatch stand [art10] tag) = [.zielFehltInVollstaendigemDokument, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden] := by decide

set_option maxRecDepth 200000 in
/-- Stichtags-atomar (Art. 10 + Art. 19; Art. 26 nicht angewendet): alle Ziele vorhanden. -/
theorem atomar : pruefeAlle (anwendeBatch stand [art10, art19, art26] tag) = [.zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden] := by decide

set_option maxRecDepth 200000 in
theorem atomar_reihenfolgeunabhaengig :
    pruefeAlle (anwendeBatch stand [art26, art19, art10] tag) =
      pruefeAlle (anwendeBatch stand [art10, art19, art26] tag) := by decide

theorem art26_unentscheidbar : unentscheidbareArtikel [art10, art19, art26] tag = ["Art. 26"] := by decide

theorem art26_allein_wirkungslos : anwendeBatch stand [art26] tag = stand :=
  anwendeBatch_ereignis_noop stand [art26] tag (by
    intro a h
    simp only [List.mem_singleton] at h
    subst h
    exact ⟨_, rfl⟩)

set_option maxRecDepth 200000 in
/-- Teilimport: ohne Vollständigkeitsnachweis bleibt jeder Verweis offen. -/
theorem teilimport : pruefeAlle { stand with dokumente := [gwgTeil] } = [.datenlageOffen, .datenlageOffen, .datenlageOffen, .datenlageOffen, .datenlageOffen, .datenlageOffen] := by decide

theorem teilimport_jeder_pfad (enbez : String) (p : Pfad) : pruefePfad gwgTeil enbez p = .datenlageOffen :=
  partial_import_pfad_open gwgTeil enbez p rfl

end LeanRecht.Certs.Anchor_AO31b3a_GwG50c
