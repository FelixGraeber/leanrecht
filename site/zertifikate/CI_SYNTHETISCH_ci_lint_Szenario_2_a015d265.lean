-- leanrecht:generated (ci-lint) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# CI-Lint: SYNTHETISCH ci-lint Szenario 2

Synthetischer Testentwurf (kein amtlicher Text): Aufhebung von § 36 OWiG

* Entwurf: `fixtures/ci_synthetisch_owig36_hdr.txt` (hdr-prosa, SHA-256 `90b1c6a6674c811dd5e222ca3d0230818cf0ab23575ac1d7a3023de3592a9db9`)
* Hinweis: Aus HdR-Prosa kompiliert (leanrecht hdr): 2 Artikel, 1 Befehle, davon 0 nicht unterstützt; 0 Auslassungen im Auszug. Auszug: SYNTHETISCH – von Hand geschriebener Demonstrationsentwurf für die Rückwärtsprüfung (ci-lint Szenario 2); weder Gesetzentwurf noch Drucksache von Bundestag oder Bundesrat
* Korpus: 6153 Dokumente; Lean-Stand: 1 Gesetze, 320 verfolgte Verweise
* Ergebnis ci-lint: 0 behobene Bestandsfehler, 297 neu eingeführte Fehler, 0 unentscheidbar → fehlgeschlagen
* Annahme: Stichtage: „Tag nach der Verkündung“ zuerst, dann weitere verkündungsabhängige Tage in Textreihenfolge, dann feste Daten chronologisch (Annahme: Verkündung vor dem ersten festen Datum).
* Annahme: Alle Artikel desselben Stichtags werden gemeinsam angewendet, bevor geprüft wird; ereignisabhängige oder unlesbare Inkrafttretensregeln werden nie angewendet (unentscheidbar).
* Annahme: Fehler sind Verweise mit Status ZielFehlt oder ZielAufgehoben; Datenlage offen (unvollständige Dokumente, statische Verweise, Satzebene) zählt nie als Fehler.
* Annahme: Rückwärtsprüfung: Vorfilter über alle Namen und Abkürzungen der Zielgesetze aus der Registry; Einheiten ohne Treffer können die Zielgesetze nicht zitieren.

Die Sätze `stichtagN_behoben` / `stichtagN_neu` lässt Lean selbst ausrechnen: `anwendeBatch` wendet die Befehle stichtagsweise an, `behoben`/`neuGebrochen` vergleichen die gebrochenen Verweise vor und nach dem Stichtag. `decide +kernel` lässt allein den Lean-Kernel auswerten (keine Compiler-Auswertung, keine zusätzlichen Axiome).
-/

namespace LeanRecht.Certs.CI_SYNTHETISCH_ci_lint_Szenario_2_a015d265
open LeanRecht

def tag1 : String := "Tag nach der Verkündung"

/-- OWiG 1968 (data/gii/xml/owig_1968/BJNR004810968.xml, SHA-256 `35ff3c067e04e0eb6adeb7d468b60faf31ffed7d6ecbf9634b757e529ce5a6cc`, Stand: Neuf: Neugefasst durch Bek. v. 19.2.1987 I 602;) -/
def dok_owig_1968 : DokumentIndex :=
  { bjnrDoknr := "BJNR004810968"
    giiSlug := "owig_1968"
    sourceSha256 := "35ff3c067e04e0eb6adeb7d468b60faf31ffed7d6ecbf9634b757e529ce5a6cc"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 19.2.1987 I 602;"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht" },
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 3" },
      { enbez := "§ 4" },
      { enbez := "§ 5" },
      { enbez := "§ 6" },
      { enbez := "§ 7" },
      { enbez := "§ 8" },
      { enbez := "§ 9" },
      { enbez := "§ 10" },
      { enbez := "§ 11" },
      { enbez := "§ 12" },
      { enbez := "§ 13" },
      { enbez := "§ 14" },
      { enbez := "§ 15" },
      { enbez := "§ 16" },
      { enbez := "§ 17" },
      { enbez := "§ 18" },
      { enbez := "§ 19" },
      { enbez := "§ 20" },
      { enbez := "§ 21" },
      { enbez := "§ 22" },
      { enbez := "§ 23" },
      { enbez := "§ 24" },
      { enbez := "§ 25" },
      { enbez := "§ 26" },
      { enbez := "§ 27" },
      { enbez := "§ 28" },
      { enbez := "§ 29" },
      { enbez := "§ 29a" },
      { enbez := "§ 30" },
      { enbez := "§ 31" },
      { enbez := "§ 32" },
      { enbez := "§ 33" },
      { enbez := "§ 34" },
      { enbez := "§ 35" },
      { enbez := "§ 36", gliederungBekannt := true, absaetze := [
        { label := "1", nummern := [
          { label := "1" },
          { label := "2", buchstaben := [{ label := "a" }, { label := "b" }] }] },
        { label := "2" },
        { label := "3" }] },
      { enbez := "§ 37" },
      { enbez := "§ 38" },
      { enbez := "§ 39" },
      { enbez := "§ 40" },
      { enbez := "§ 41" },
      { enbez := "§ 42" },
      { enbez := "§ 43" },
      { enbez := "§ 44" },
      { enbez := "§ 45" },
      { enbez := "§ 46" },
      { enbez := "§ 47" },
      { enbez := "§ 48", status := .weggefallen },
      { enbez := "§ 49" },
      { enbez := "§ 49a" },
      { enbez := "§ 49b" },
      { enbez := "§ 49c" },
      { enbez := "§ 49d" },
      { enbez := "§ 50" },
      { enbez := "§ 51" },
      { enbez := "§ 52" },
      { enbez := "§ 53" },
      { enbez := "§ 54", status := .weggefallen },
      { enbez := "§ 55" },
      { enbez := "§ 56" },
      { enbez := "§ 57" },
      { enbez := "§ 58" },
      { enbez := "§ 59" },
      { enbez := "§ 60" },
      { enbez := "§ 61" },
      { enbez := "§ 62" },
      { enbez := "§ 63" },
      { enbez := "§ 64" },
      { enbez := "§ 65" },
      { enbez := "§ 66" },
      { enbez := "§ 67" },
      { enbez := "§ 68" },
      { enbez := "§ 69" },
      { enbez := "§ 70" },
      { enbez := "§ 71" },
      { enbez := "§ 72" },
      { enbez := "§ 73" },
      { enbez := "§ 74" },
      { enbez := "§ 75" },
      { enbez := "§ 76" },
      { enbez := "§ 77" },
      { enbez := "§ 77a" },
      { enbez := "§ 77b" },
      { enbez := "§ 78" },
      { enbez := "§ 79" },
      { enbez := "§ 80" },
      { enbez := "§ 80a" },
      { enbez := "§ 81" },
      { enbez := "§ 82" },
      { enbez := "§ 83" },
      { enbez := "§ 84" },
      { enbez := "§ 85" },
      { enbez := "§ 86" },
      { enbez := "§ 87" },
      { enbez := "§ 88" },
      { enbez := "§ 89" },
      { enbez := "§ 90" },
      { enbez := "§ 91" },
      { enbez := "§ 92" },
      { enbez := "§ 93" },
      { enbez := "§ 94" },
      { enbez := "§ 95" },
      { enbez := "§ 96" },
      { enbez := "§ 97" },
      { enbez := "§ 98" },
      { enbez := "§ 99" },
      { enbez := "§ 100" },
      { enbez := "§ 101" },
      { enbez := "§ 102" },
      { enbez := "§ 103" },
      { enbez := "§ 104" },
      { enbez := "§ 105" },
      { enbez := "§ 106" },
      { enbez := "§ 107" },
      { enbez := "§ 108" },
      { enbez := "§ 108a" },
      { enbez := "§ 109" },
      { enbez := "§ 109a" },
      { enbez := "§ 110" },
      { enbez := "§ 110a" },
      { enbez := "§ 110b" },
      { enbez := "§ 110c" },
      { enbez := "§ 111" },
      { enbez := "§ 112" },
      { enbez := "§ 113" },
      { enbez := "§ 114" },
      { enbez := "§ 115" },
      { enbez := "§ 116" },
      { enbez := "§ 117" },
      { enbez := "§ 118" },
      { enbez := "§ 119" },
      { enbez := "§ 120" },
      { enbez := "§ 121" },
      { enbez := "§ 122" },
      { enbez := "§ 123" },
      { enbez := "§ 124" },
      { enbez := "§ 125" },
      { enbez := "§ 126" },
      { enbez := "§ 127" },
      { enbez := "§ 128" },
      { enbez := "§ 129" },
      { enbez := "§ 130" },
      { enbez := "§ 131" },
      { enbez := "§ 132" },
      { enbez := "§ 133" },
      { enbez := "§ 134" },
      { enbez := "§ 135" }] }

/-- ÖlSG § 9 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v0 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR017700988", giiSlug := "_lsg", eli := none, jurabk := "ÖlSG", fassungStand := "Stand: Zuletzt geändert durch Art. 18 G v. 22.2.2023 I Nr 51", sourceSha256 := "15890068ed0ac5d9c4701505771f9a8c4e24e7d62fee35a25e1eb688f2c125c2", einheit := "§ 9", pfad := { absatz := (some "4") }, byteSpan := (17820, 18291) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AÜG § 16 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v1 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR113930972", giiSlug := "a_g", eli := none, jurabk := "AÜG", fassungStand := "Neuf: Neugefasst durch Bek. v. 3.2.1995 I 158;", sourceSha256 := "89dc7314f6d26c4dd94cce30586aff26583d5c78cf1067760549408a4dc11a23", einheit := "§ 16", pfad := { absatz := (some "3") }, byteSpan := (59589, 59958) },
    zitat := "(3) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind in den Fällen des Absatzes 1 Nummer 1, 1a, 1c, 1d, 1f, 2, 2a und 7b sowie 11 bis 19 die Behörden der Zollverwaltung jeweils für ihren Geschäftsbereich, in den Fällen des Absatzes 1 Nummer 1b, 1e, 3 bis 7a sowie 8 bis 10 die Bundesagentur für Arbeit.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AAÜG § 18 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v2 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR016770991", giiSlug := "aa_g", eli := none, jurabk := "AAÜG", fassungStand := "Stand: Zuletzt geändert durch Art. 2 G v. 24.7.2026 I Nr. 227", sourceSha256 := "1432c4c62279a119b2fe04ba9911b3313d063fbcf1c3dcf26466e6641ddef6cb", einheit := "§ 18", pfad := { absatz := (some "3") }, byteSpan := (50270, 50601) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist der Versorgungsträger. Abweichend von Satz 1 ist für den Versorgungsträger nach § 8 Abs. 4 Nr. 3 Verwaltungsbehörde im Sinne des § 36 Abs. 1 des Gesetzes über Ordnungswidrigkeiten das Bundesamt für Soziale Sicherung.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AAÜG § 18 Abs. 3 → § 36 Abs. 1 Gesetzes über Ordnungswidrigkeiten -/
def v3 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR016770991", giiSlug := "aa_g", eli := none, jurabk := "AAÜG", fassungStand := "Stand: Zuletzt geändert durch Art. 2 G v. 24.7.2026 I Nr. 227", sourceSha256 := "1432c4c62279a119b2fe04ba9911b3313d063fbcf1c3dcf26466e6641ddef6cb", einheit := "§ 18", pfad := { absatz := (some "3") }, byteSpan := (50270, 50601) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist der Versorgungsträger. Abweichend von Satz 1 ist für den Versorgungsträger nach § 8 Abs. 4 Nr. 3 Verwaltungsbehörde im Sinne des § 36 Abs. 1 des Gesetzes über Ordnungswidrigkeiten das Bundesamt für Soziale Sicherung.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AbfVerbrG 2007 § 18 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v4 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR146210007", giiSlug := "abfverbrg_2007", eli := none, jurabk := "AbfVerbrG 2007", fassungStand := "Stand: Zuletzt geändert durch Art. 4 G v. 2.3.2023 I Nr. 56", sourceSha256 := "39da60f388e4fb4c85e80e60d0f7143f15c089d642b2ab75fca514b38cd87e6d", einheit := "§ 18", pfad := { absatz := (some "5") }, byteSpan := (52214, 52613) },
    zitat := "(5) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Logistik und Mobilität bei Transporten von Abfällen auf der Straße, soweit die Zuwiderhandlung in einem Unternehmen begangen wird, das im Inland weder seinen Sitz noch eine geschäftliche Niederlassung hat, und soweit die betroffene Person im Inland keinen Wohnsitz hat.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AbsFinAG § 8 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v5 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR08B0B0026", giiSlug := "absfinag", eli := none, jurabk := "AbsFinAG", fassungStand := "builddate 20261124215509", sourceSha256 := "01ec15fdfeafb9f98dc505d4f0d5094b23dc8855477cc63f73278619f3598317", einheit := "§ 8", pfad := { absatz := (some "3") }, byteSpan := (15426, 15556) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AEG 1994 § 29 Abs. 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v6 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR239600993", giiSlug := "aeg_1994", eli := none, jurabk := "AEG 1994", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 17.7.2025 I Nr. 164", sourceSha256 := "408581edf8faff301dcf8245f7edc7aeaf95c92639f4316d86228d387e2bbfb1", einheit := "§ 29", pfad := { absatz := (some "1") }, byteSpan := (196912, 197615) },
    zitat := "(1) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Eisenbahn-Bundesamt § 64b Absatz 3 der Eisenbahn-Bau- und Betriebsordnung und § 49 Absatz 3 der Eisenbahn-Bau-und Betriebsordnung für Schmalspurbahnen bleiben unberührt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AEntG 2009 § 23 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v7 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR079900009", giiSlug := "aentg_2009", eli := none, jurabk := "AEntG 2009", fassungStand := "Stand: Zuletzt geändert durch Art. 8 Abs. 4 G v. 12.5.2026 I Nr. 137", sourceSha256 := "1bce6334c2f653ae65af033499dc00bae6b07282942a33c9e007c60459ac6c79", einheit := "§ 23", pfad := { absatz := (some "4") }, byteSpan := (86676, 86855) },
    zitat := "(4) Verwaltungsbehörden im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten sind die in § 16 genannten Behörden jeweils für ihren Geschäftsbereich.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AFSG Art. 2 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v8 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR052020008", giiSlug := "afsg", eli := none, jurabk := "AFSG", fassungStand := "Stand: Zuletzt geändert durch Art. 112 V v. 31.8.2015 I 1474", sourceSha256 := "d061ed025f8bcaa737340dd63368fbd6ddc4f3990876ab7d0d7a3f9b5e9961fa", einheit := "Art. 2", pfad := { absatz := (some "3") }, byteSpan := (2824, 2973) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die nach Landesrecht zuständige Behörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AFuG 1997 § 9 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v9 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR149400997", giiSlug := "afug_1997", eli := none, jurabk := "AFuG 1997", fassungStand := "Stand: Zuletzt geändert durch Art. 53 G v. 23.6.2021 I 1858", sourceSha256 := "849a635e184f39921da6c98486c98259898e82ff3670fd423dffb488038ef898", einheit := "§ 9", pfad := { absatz := (some "3") }, byteSpan := (13623, 13817) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesnetzagentur für Elektrizität, Gas, Telekommunikation, Post und Eisenbahnen.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AgrarAbsFDG § 5 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v10 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR268800002", giiSlug := "agrarabsfdg", eli := none, jurabk := "AgrarAbsFDG", fassungStand := "Stand: Zuletzt geändert durch Art. 405 V v. 31.8.2015 I 1474", sourceSha256 := "96e0e08db854faed18083a2b4d39bbfb6427fb450b181f0ee26ddd8646ab9440", einheit := "§ 5", pfad := { absatz := (some "3") }, byteSpan := (6628, 6753) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AgrarMSG § 55 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v11 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR091710013", giiSlug := "agrarmsg", eli := none, jurabk := "AgrarMSG", fassungStand := "Neuf: Neugefasst durch Bek. v. 24.8.2021 I 4036;", sourceSha256 := "bc9527019924ebdf6c6bb55163d5f320459d7dd759810a6f37086809c59cb3c5", einheit := "§ 55", pfad := { absatz := (some "4") }, byteSpan := (112861, 113047) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1 Nummer 1a und 1b die Durchsetzungsbehörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AktG § 405 Abs. 5 → § 36 Abs. 1 Satz 1 Gesetzes über Ordnungswidrigkeiten -/
def v12 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR010890965", giiSlug := "aktg", eli := none, jurabk := "AktG", fassungStand := "Stand: Zuletzt geändert durch Art. 4 G v. 30.11.2026 I Nr. 361", sourceSha256 := "e0f7c614e975f2359f99ce98a47785bd9a09806b0726c777762ab4de0f560ca6", einheit := "§ 405", pfad := { absatz := (some "5") }, byteSpan := (695250, 696213) },
    zitat := "(5) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Satz 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), satzHeuristik := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AltTZG 1996 § 14 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v13 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR107810996", giiSlug := "alttzg_1996", eli := none, jurabk := "AltTZG 1996", fassungStand := "Stand: Zuletzt geändert durch Art. 11 Abs. 10 G v. 16.4.2026 I Nr. 107", sourceSha256 := "7c3e5b39892d5793fb7227147f8840120322af943a65f307f4cff2810dbab86c", einheit := "§ 14", pfad := { absatz := (some "3") }, byteSpan := (34333, 34468) },
    zitat := "(3) Verwaltungsbehörden im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten sind die Agenturen für Arbeit.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AltZertG § 13 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v14 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR132200001", giiSlug := "altzertg", eli := none, jurabk := "AltZertG", fassungStand := "Stand: Zuletzt geändert durch Art. 7 G v. 26.5.2026 I Nr. 156", sourceSha256 := "ca4082795af054704e7dbfd30a9ec3ad019b9cf9dfcad3919027e9e3d12fe0f7", einheit := "§ 13", pfad := { absatz := (some "3") }, byteSpan := (74127, 74260) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Zertifizierungsstelle.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AMbG § 13 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v15 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR101900996", giiSlug := "ambg", eli := none, jurabk := "AMbG", fassungStand := "Stand: Zuletzt geändert durch Art. 4 Abs. 115 G v. 18.7.2016 I 1666", sourceSha256 := "53ae295581d511ceb5b4e197b6c29c5cb16d73dd68821b5f42b1ff24c3d66f73", einheit := "§ 13", pfad := {}, byteSpan := (18957, 19084) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Eisenbahn-Bundesamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AMG 1976 § 97 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v16 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR024480976", giiSlug := "amg_1976", eli := none, jurabk := "AMG 1976", fassungStand := "Neuf: Neugefasst durch Bek. v. 12.12.2005 I 3394;", sourceSha256 := "160247f297fc504da1e3366672ab0ee2556a00681e77117c775d15532eeeb5f0", einheit := "§ 97", pfad := { absatz := (some "4") }, byteSpan := (601952, 602830) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen die nach § 77 zuständige Bundesoberbehörde. In den Fällen des Absatzes 2 Nummer 6 Buchstabe c, Nummer 16a und 16b ist das Bundesinstitut für Arzneimittel und Medizinprodukte Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AntarktUmwSchProtAG § 36 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v17 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR259300994", giiSlug := "antarktumwschprotag", eli := none, jurabk := "AntarktUmwSchProtAG", fassungStand := "Stand: Zuletzt geändert durch Art. 16 G v. 10.8.2021 I 3436", sourceSha256 := "a78afd3298cbb163dbc5b1af21d192e8bd5306157424329b15dde7f33b78cbad", einheit := "§ 36", pfad := { absatz := (some "4") }, byteSpan := (67928, 68191) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1 Nr. 1, 3 bis 20 das Umweltbundesamt und in den Fällen des Absatzes 1 Nr. 2 das Bundesamt für Seeschiffahrt und Hydrographie.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AO 1977 § 409 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v18 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006130976", giiSlug := "ao_1977", eli := none, jurabk := "AO 1977", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;", sourceSha256 := "01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597", einheit := "§ 409", pfad := {}, byteSpan := (1052917, 1053164) },
    zitat := "Bei Steuerordnungswidrigkeiten ist zuständige Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten die nach § 387 Absatz 1 sachlich zuständige Finanzbehörde. § 387 Absatz 2 gilt entsprechend.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- ASG § 32 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v19 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR007870968", giiSlug := "asg", eli := none, jurabk := "ASG", fassungStand := "Stand: Zuletzt geändert durch Art. 13 G v. 22.12.2025 I Nr. 370", sourceSha256 := "1d8c05f664cfaf525d53303a345fd61930cc1412bf9c16edffab57eb7ec8e304", einheit := "§ 32", pfad := { absatz := (some "4") }, byteSpan := (78461, 78592) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Agentur für Arbeit.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AtG § 46 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v20 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR008140959", giiSlug := "atg", eli := none, jurabk := "AtG", fassungStand := "Neuf: Neugefasst durch Bek. v. 15.7.1985 I 1565", sourceSha256 := "827c9809072ccf76a499b965f865cd7ea87b3a1234f5c7adae68b7c0e65e14e0", einheit := "§ 46", pfad := { absatz := (some "3") }, byteSpan := (216122, 216796) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AufenthG 2004 § 71a Abs. 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v21 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR195010004", giiSlug := "aufenthg_2004", eli := none, jurabk := "AufenthG 2004", fassungStand := "Neuf: Neugefasst durch Bek. v. 25.2.2008 I 162;", sourceSha256 := "10c7246cd575d364e1eea85556a7f468f5a28b2408ca5b7a7007c223182fdb90", einheit := "§ 71a", pfad := { absatz := (some "1") }, byteSpan := (556642, 556988) },
    zitat := "(1) Verwaltungsbehörden im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten sind in den Fällen des § 98 Absatz 2a Nummer 1 und Absatz 3 Nummer 1 die Behörden der Zollverwaltung. Sie arbeiten bei der Verfolgung und Ahndung mit den in § 2 Absatz 4 des Schwarzarbeitsbekämpfungsgesetzes genannten Behörden zusammen.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AuswSG § 5 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v22 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR007740975", giiSlug := "auswsg", eli := none, jurabk := "AuswSG", fassungStand := "Neuf: Neufassung durch Bek. v. 12.3.2013 I 443", sourceSha256 := "99621b69d3ef601c5050d8fc82a841da507bdcc9f3b6599f2654d104d557cec9", einheit := "§ 5", pfad := { absatz := (some "3") }, byteSpan := (10080, 10217) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesverwaltungsamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- AWG 2013 § 22 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v23 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR148210013", giiSlug := "awg_2013", eli := none, jurabk := "AWG 2013", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 3.2.2026 I Nr. 27", sourceSha256 := "351949f748baf3b81e39975f4e30573ad1c3ef84108cf1f9c364529517e65833", einheit := "§ 22", pfad := { absatz := (some "3") }, byteSpan := (115285, 116050) },
    zitat := "(3) Verwaltungsbehörde im Sinne dieses Gesetzes und des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Hauptzollamt. Das Bundesministerium der Finanzen kann durch Rechtsverordnung, die nicht der Zustimmung des Bundesrates bedarf, die örtliche Zuständigkeit des Hauptzollam…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- BAföG § 58 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v24 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR014090971", giiSlug := "baf_g", eli := none, jurabk := "BAföG", fassungStand := "Neuf: Neugefasst durch Bek. v. 7.12.2010 I 1952; 2012 I 197;", sourceSha256 := "3310197a295c335f5bdf8de44ffdcb1e19a87a6ac5316547bb5c511a03dd997b", einheit := "§ 58", pfad := { absatz := (some "3") }, byteSpan := (167492, 167875) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1 Nummer 1, 2 und 2a das Amt für Ausbildungsförderung oder die auf Grund einer Rechtsverordnung nach § 56 Absatz 4 mit der Durchführung der Studienstarthilfe betraute Stelle, in den Fällen des Absatzes 1 Nummer 3 das Bundesverwaltungsamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BAIUDBwOWiZustV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v25 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR168500013", giiSlug := "baiudbwowizustv", eli := none, jurabk := "BAIUDBwOWiZustV", fassungStand := "Stand: Zuletzt geändert durch Art. 4 Abs. 4 V v. 20.6.2023 I Nr. 159", sourceSha256 := "56fc4fd96cdcca606cef1e9fc476cee2d1c5c7431cbd131577e42a6b0b9e30b3", einheit := "Eingangsformel", pfad := {}, byteSpan := (1203, 1510) },
    zitat := "Auf Grund des § 36 Absatz 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602), der zuletzt durch Artikel 1 Nummer 5 des Gesetzes vom 26. Januar 1998 (BGBl. I S. 156) geändert worden ist, verordnet das Bundesministerium der Verteidigung:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .rechtsgrund }

/-- BArchG 2017 § 18 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v26 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR041010017", giiSlug := "barchg_2017", eli := none, jurabk := "BArchG 2017", fassungStand := "Neuf: Neugefasst durch Bek. v. 6.9.2021 I 4122;", sourceSha256 := "e1f3c39fc6966ff4943e1e77a69884003c3a575269e6c276f4bbabac96990cca", einheit := "§ 18", pfad := { absatz := (some "4") }, byteSpan := (38310, 38439) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesarchiv.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BattDG § 61 Abs. 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v27 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR0E90B0025", giiSlug := "battdg", eli := none, jurabk := "BattDG", fassungStand := "Stand: Geändert durch Art. 2 G v. 25.11.2025 I Nr. 286", sourceSha256 := "cb6064987b9f259f78421ff0265f33a402c70da1bc0ea66c1b6b69d525c393f6", einheit := "§ 61", pfad := { absatz := (some "1") }, byteSpan := (168452, 168992) },
    zitat := "(1) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BBankG § 36 Abs. 6 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v28 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR007450957", giiSlug := "bbankg", eli := none, jurabk := "BBankG", fassungStand := "Neuf: Neugefasst durch Bek. v. 22.10.1992 I 1782;", sourceSha256 := "31836465fbbe0e8af05b07c25d27c2839958e7a5e558601473a401a5bbf9413f", einheit := "§ 36", pfad := { absatz := (some "6") }, byteSpan := (42613, 42744) },
    zitat := "(6) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Deutsche Bundesbank.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BBergG § 145 Abs. 6 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v29 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR013100980", giiSlug := "bbergg", eli := none, jurabk := "BBergG", fassungStand := "Stand: Zuletzt geändert durch Art. 4 G v 13.10.2026 I Nr. 304", sourceSha256 := "511783689400ecc7d8b10218ccce1c205052425ac4aadbaf9506fa8b8d0d143e", einheit := "§ 145", pfad := { absatz := (some "6") }, byteSpan := (421601, 422046) },
    zitat := "(6) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist für Ordnungswidrigkeiten im Bereich des Festlandsockels im Zusammenhang mit Forschungshandlungen (§ 132) und mit der Überwachungstätigkeit der in § 134 Abs. 1 bezeichneten Behörden des Bundes die vom Bundesministerium für Verkehr und digitale Infrastruktur durch Rechtsverordnung ohne Zustimmung des Bundesrates bestimmte Behörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BDSG 2018 § 41 Abs. 1 → § 36 Gesetzes über Ordnungswidrigkeiten -/
def v30 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR209710017", giiSlug := "bdsg_2018", eli := none, jurabk := "BDSG 2018", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 12.5.2026 I Nr. 139", sourceSha256 := "960781d78dd8b0704931099fd1d8e4f5c3a53748ca28efca7aaf35d4aab1c010", einheit := "§ 41", pfad := { absatz := (some "1") }, byteSpan := (137154, 137649) },
    zitat := "…ikel 83 Absatz 4 bis 6 der Verordnung (EU) 2016/679 gelten, soweit dieses Gesetz nichts anderes bestimmt, die Vorschriften des Gesetzes über Ordnungswidrigkeiten sinngemäß. Die §§ 17, 35 und 36 des Gesetzes über Ordnungswidrigkeiten finden keine Anwendung. § 68 des Gesetzes über Ordnungswidrigkeiten findet mit der Maßgabe Anwendung, dass das Landgericht entscheidet, wenn die festgesetzte Geldbuße den Betr…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- BEEG § 14 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v31 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR274810006", giiSlug := "beeg", eli := none, jurabk := "BEEG", fassungStand := "Neuf: Neugefasst durch Bek. v. 27.01.2015 I 33;", sourceSha256 := "4b4f14b75f9b03433133aa4fc348f1ae753aeb5f92c3fbc44a8b8c857f2bad55", einheit := "§ 14", pfad := { absatz := (some "3") }, byteSpan := (64055, 64211) },
    zitat := "(3) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind die in § 12 Absatz 1 genannten Behörden.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BeschG § 21 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v32 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR400300002", giiSlug := "beschg", eli := none, jurabk := "BeschG", fassungStand := "Stand: Zuletzt geändert durch Art. 234 V v. 19.6.2020 I 1328", sourceSha256 := "e1e04e56e7d7ac065c0dff0d8589e934f113b9222d671519f9ee822a7789fef8", einheit := "§ 21", pfad := { absatz := (some "3") }, byteSpan := (61123, 61292) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die nach § 48 Abs. 1 des Waffengesetzes zuständige Behörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BetrAVG § 12 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v33 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR036100974", giiSlug := "betravg", eli := none, jurabk := "BetrAVG", fassungStand := "Stand: Zuletzt geändert durch Art. 9 Abs. 2 G v. 25.9.2026 I Nr. 275", sourceSha256 := "d9fb83aae0b3890ebf65389e93256b9632363e9ef0a57dfec8b838f6d3078df5", einheit := "§ 12", pfad := { absatz := (some "3") }, byteSpan := (66306, 66466) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt für Finanzdienstleistungsaufsicht.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BetrPrämDurchfV § 20 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v34 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR320400004", giiSlug := "betrpr_mdurchfv", eli := none, jurabk := "BetrPrämDurchfV", fassungStand := "Neuf: Neugefasst durch Bek. v. 26.10.2006 I 2376;", sourceSha256 := "c920a13cb56624a747fed58cc0cfc04fbce6c9b1d8f5c31b51db597d3745140b", einheit := "§ 20", pfad := {}, byteSpan := (27688, 28115) },
    zitat := "Verwaltungsbehörde im Sinne des Marktorganisationsgesetzes und des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist soweit im Rahmen dieser Verordnung die in § 1 genannten Rechtsakte, das Marktorganisationsgesetz und diese Verordnung von den Ländern durchgeführt werden, vorbehaltlich einer Regelung nach § 38 Absatz 3 Satz 4 des Marktorganisationsgesetzes die zuständige oberste Landesbehörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- BFStrMG § 10 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v35 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR137810011", giiSlug := "bfstrmg", eli := none, jurabk := "BFStrMG", fassungStand := "Stand: Zuletzt geändert durch Art. 3 Abs. 3 G v. 15.5.2026 I Nr. 148", sourceSha256 := "0bc042565a3b5fe40e4a3c9ce41b6308ef49d7036f3ab62cd54c5a674102404c", einheit := "§ 10", pfad := { absatz := (some "3") }, byteSpan := (62503, 62658) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Logistik und Mobilität.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BGBEG § 2 Abs. 6 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v36 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006049896", giiSlug := "bgbeg", eli := none, jurabk := "BGBEG", fassungStand := "Neuf: Neugefasst durch Bek. v. 21.9.1994 I 2494; 1997, 1061;", sourceSha256 := "624854c58decfc3959898e4c8eea7c18c77a536647d88d64fddf9eaea24987f6", einheit := "§ 2", pfad := { absatz := (some "6") }, byteSpan := (520252, 520390) },
    zitat := "(6) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Justiz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BGSG § 61 Abs. 3 → § 36 Gesetzes über Ordnungswidrigkeiten -/
def v37 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR118340972", giiSlug := "bgsg", eli := none, jurabk := "BGSG", fassungStand := "Stand: Zuletzt geändert durch Art. 4 Abs. 1 G v. 17.12.2024 I Nr. 424", sourceSha256 := "f1ee03336b9a06af77e907ebf5f84e0dcef4b5f1e6a694f84cb846028649a9ca", einheit := "§ 61", pfad := { absatz := (some "3") }, byteSpan := (19682, 19799) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 des Gesetzes über Ordnungswidrigkeiten ist das Kreiswehrersatzamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BImSchG § 62 Abs. 6 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v38 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR007210974", giiSlug := "bimschg", eli := none, jurabk := "BImSchG", fassungStand := "Neuf: Neugefasst durch Bek. v. 17.5.2013 I 1274; 2021, 123;", sourceSha256 := "6aafe9f4c40b53ec13d1b6d7875c3a36a6d390dd32da63d22d983f3839869b48", einheit := "§ 62", pfad := { absatz := (some "6") }, byteSpan := (403015, 403252) },
    zitat := "(6) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind in den Fällen des Absatzes 1 Nummer 9 bis 11 die Stellen nach § 37d Absatz 1 Satz 1 jeweils für ihren Geschäftsbereich.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BImSchG § 62a Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v39 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR007210974", giiSlug := "bimschg", eli := none, jurabk := "BImSchG", fassungStand := "Neuf: Neugefasst durch Bek. v. 17.5.2013 I 1274; 2021, 123;", sourceSha256 := "6aafe9f4c40b53ec13d1b6d7875c3a36a6d390dd32da63d22d983f3839869b48", einheit := "§ 62a", pfad := { absatz := (some "3") }, byteSpan := (404477, 404668) },
    zitat := "(3) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind die Stellen nach § 37m Absatz 1 Satz 1 jeweils für ihren Geschäftsbereich.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BImSchV 28 2021 Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v40 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR312500021", giiSlug := "bimschv_28_2021", eli := none, jurabk := "BImSchV 28 2021", fassungStand := "builddate 20211129213023", sourceSha256 := "abb5a86098b071cfd7f21477a677eb4c56a543c222f7650ec9e4eb470d0c3e7d", einheit := "Eingangsformel", pfad := {}, byteSpan := (2208, 3752) },
    zitat := "…m 16. August 2002 (BGBl. I S. 3165) und dem Organisationserlass vom 14. März 2018 (BGBl. I S. 374) das Bundesministerium für Umwelt, Naturschutz und nukleare Sicherheit, – des § 36 Absatz 3 des Gesetzes über Ordnungswidrigkeiten, der durch Artikel 1 Nummer 5 Buchstabe b des Gesetzes vom 26. Januar 1998 (BGBl. I S. 156) geändert worden ist, das Bundesministerium für Umwelt, Naturschutz und nukleare Siche…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- BinSchAbfÜbkAG § 22 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v41 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR013000021", giiSlug := "binschabf_bkag", eli := none, jurabk := "BinSchAbfÜbkAG", fassungStand := "builddate 20260506174921", sourceSha256 := "f7460a1a59e8be9fe627070b489e7585cf4a55ab3682b8d9d3c6c414d397ab28", einheit := "§ 22", pfad := { absatz := (some "5") }, byteSpan := (60057, 60279) },
    zitat := "(5) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist für die Bundeswasserstraßen im Sinne des § 14 Absatz 5 die Generaldirektion Wasserstraßen und Schifffahrt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BinSchAbkGEORG Art. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v42 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR104220996", giiSlug := "binschabkgeorg", eli := none, jurabk := "BinSchAbkGEORG", fassungStand := "Stand: Zuletzt geändert durch Art. 19 g v. 24.5.2016 I 1217", sourceSha256 := "2de463ac0598c78393c80bdb6d70bc2c96b08a2c3dcc03b1e59c9c03a6b64674", einheit := "Art. 5", pfad := {}, byteSpan := (3310, 3465) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Generaldirektion Wasserstraßen und Schifffahrt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BinSchG § 7 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v43 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR203170956", giiSlug := "binschg", eli := none, jurabk := "BinSchG", fassungStand := "Neuf: Neugefasst durch Bek. v. 20.3.2023 I Nr. 82; 2023 I Nr. 126;", sourceSha256 := "c1ad7f092db261e54529a2fe195d97d47ca72f1215820fe6ae7e7024e5945bc8", einheit := "§ 7", pfad := { absatz := (some "5") }, byteSpan := (38942, 39106) },
    zitat := "(5) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Generaldirektion Wasserstraßen und Schifffahrt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BinSchOWiZustV 1974 Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v44 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR037090974", giiSlug := "binschowizustv_1974", eli := none, jurabk := "BinSchOWiZustV 1974", fassungStand := "Stand: Zuletzt geändert durch Art. 6 V v. 2.6.2016 I 1257", sourceSha256 := "7b1255966ca789c61584af4fbb4fc134bb349fc1a47fd3a2f76be736b1585e38", einheit := "Eingangsformel", pfad := {}, byteSpan := (1218, 1478) },
    zitat := "Auf Grund des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten vom 24. Mai 1968 (Bundesgesetzbl. I S. 481), zuletzt geändert durch Artikel 29 des Einführungsgesetzes zum Strafgesetzbuch vom 2. März 1974 (Bundesgesetzbl. I S. 469), wird verordnet:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := .unbekannt, funktion := .rechtsgrund }

/-- BinSchUkrAbkG Art. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v45 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR025820994", giiSlug := "binschukrabkg", eli := none, jurabk := "BinSchUkrAbkG", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 24.5.2016 I 1217", sourceSha256 := "bc0773146649baf795e34344c7dae3b5293efd737ef04f1749cd8ad6741eac12", einheit := "Art. 5", pfad := {}, byteSpan := (3283, 3438) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Generaldirektion Wasserstraßen und Schifffahrt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BKAG 2018 § 87a Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v46 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR135410017", giiSlug := "bkag_2018", eli := none, jurabk := "BKAG 2018", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 30.11.2026 I Nr. 364", sourceSha256 := "e9a04faadced491b6b43fc75fa1049a6678cddaa19442db72af28b81abb1bab6", einheit := "§ 87a", pfad := { absatz := (some "3") }, byteSpan := (353071, 353205) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundeskriminalamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BKGG 1996 § 16 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v47 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR137800995", giiSlug := "bkgg_1996", eli := none, jurabk := "BKGG 1996", fassungStand := "Neuf: Neugefasst durch Bek. v. 28.1.2009 I 142, 3177;", sourceSha256 := "5df8172355832dfd4b418f8bb1ef4848aff29bd5b0135cba60b6fd663a2be8b8", einheit := "§ 16", pfad := { absatz := (some "4") }, byteSpan := (47263, 47550) },
    zitat := "(4) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind die nach § 409 der Abgabenordnung bei Steuerordnungswidrigkeiten wegen des Kindergeldes nach dem X. Abschnitt des Einkommensteuergesetzes zuständigen Verwaltungsbehörden.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BKrFQG 2020 § 28 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v48 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR257510020", giiSlug := "bkrfqg_2020", eli := none, jurabk := "BKrFQG 2020", fassungStand := "Stand: Zuletzt geändert durch Art. 3 Abs. 1 G v. 23.2.2026 I Nr. 47", sourceSha256 := "635e3a68ae65caedb183f92d87e12d07ab2c1b4bd340d3cc86c7dd955191a33a", einheit := "§ 28", pfad := { absatz := (some "4") }, byteSpan := (70951, 71342) },
    zitat := "(4) Soweit eine Ordnungswidrigkeit nach Absatz 1 oder nach Absatz 2 Nummer 1 oder 2 bei einer Kontrolle des Bundesamtes für Logistik und Mobilität festgestellt wird oder in einem Unternehmen begangen wird, das seinen Sitz im Ausland hat, ist das Bundesamt für Logistik und Mobilität Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BLG § 84 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v49 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR008150956", giiSlug := "blg", eli := none, jurabk := "BLG", fassungStand := "Stand: Zuletzt geändert durch Art. 19 G v. 15.7.2024 I Nr. 236", sourceSha256 := "359e6850e6880dadee16d278809578c3adeb73b1220130486d0fe376d783d563", einheit := "§ 84", pfad := { absatz := (some "5") }, byteSpan := (102645, 102828) },
    zitat := "(5) Anforderungsbehörden, die Bundesbehörden sind, nehmen die Befugnisse der Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten wahr.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BMVBSBNichtrSchGZustV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v50 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR234700007", giiSlug := "bmvbsbnichtrschgzustv", eli := none, jurabk := "BMVBSBNichtrSchGZustV", fassungStand := "Stand: Zuletzt geändert durch Art. 8 G v. 2.3.2023 I Nr. 56", sourceSha256 := "7a1474355857c738e6d0ee863d974344599c86dc430bd98c3da59b9bd85ce79f", einheit := "Eingangsformel", pfad := {}, byteSpan := (1339, 1802) },
    zitat := "Auf Grund des § 5 Abs. 3 Halbsatz 2 des Bundesnichtraucherschutzgesetzes vom 20. Juli 2007 (BGBl. I S. 1595) in Verbindung mit § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602), der durch Artikel 1 Nr. 5 Buchstabe b des Gesetzes vom 26. Januar 1998 (BGBl. I S. 156, 340, 1999 I S. 1237) geändert worden ist, verordnet das Bundesministerium für Verkehr, Bau und Stadtentwicklung:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .sonstig }

/-- BNatSchG 2009 § 70 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v51 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR254210009", giiSlug := "bnatschg_2009", eli := none, jurabk := "BNatSchG 2009", fassungStand := "Stand: Zuletzt geändert durch Art. 2 G v. 30.9.2026 I Nr. 286", sourceSha256 := "f501e3cd600126bdd19afc7fbee74ca9b2a5d555f82830eced33d84e9a4e3b9c", einheit := "§ 70", pfad := {}, byteSpan := (363287, 364780) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BNDG § 67 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v52 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR029790990", giiSlug := "bndg", eli := none, jurabk := "BNDG", fassungStand := "Stand: Zuletzt geändert durch Art. 2 G v. 2.12.2025 I Nr. 301", sourceSha256 := "070957ccb42c75497027d08805370e710276ed0e1cbbf624f24833dd348e0605", einheit := "§ 67", pfad := { absatz := (some "3") }, byteSpan := (236906, 237068) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesministerium für Wirtschaft und Energie.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BNichtrSchG § 5 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v53 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR159510007", giiSlug := "bnichtrschg", eli := none, jurabk := "BNichtrSchG", fassungStand := "Stand: Geändert durch Art. 8 G v. 27.3.2024 I Nr. 109", sourceSha256 := "1e9f93e486f041676650c1bf9ce44677d5fa51d6afd0515563f28fb4aeb94e4f", einheit := "§ 5", pfad := { absatz := (some "3") }, byteSpan := (6577, 6980) },
    zitat := "(3) Verwaltungsbehörden im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten sind, soweit dieses Gesetz vom Bund ausgeführt wird, die obersten Bundesbehörden jeweils für sich und ihren Geschäftsbereich sowie für die Verfassungsorgane des Bundes die jeweils zur Ausübung des Hausrechts Berechtigten; § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten gilt entsprechend.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BNichtrSchG § 5 Abs. 3 → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v54 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR159510007", giiSlug := "bnichtrschg", eli := none, jurabk := "BNichtrSchG", fassungStand := "Stand: Geändert durch Art. 8 G v. 27.3.2024 I Nr. 109", sourceSha256 := "1e9f93e486f041676650c1bf9ce44677d5fa51d6afd0515563f28fb4aeb94e4f", einheit := "§ 5", pfad := { absatz := (some "3") }, byteSpan := (6577, 6980) },
    zitat := "(3) Verwaltungsbehörden im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten sind, soweit dieses Gesetz vom Bund ausgeführt wird, die obersten Bundesbehörden jeweils für sich und ihren Geschäftsbereich sowie für die Verfassungsorgane des Bundes die jeweils zur Ausübung des Hausrechts Berechtigten; § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten gilt entsprechend.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .entsprechendeAnwendung }

/-- BPolG § 14 Abs. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v55 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR13E0B0026", giiSlug := "bpolg", eli := none, jurabk := "BPolG", fassungStand := "Stand: Geändert durch Art. 1 G v. 30.11.2026 I Nr. 364", sourceSha256 := "4678fda3e18c3d5d8df9b5a68d2cd5c0f35a44e12dcbf0f24606330a743a94e6", einheit := "§ 14", pfad := { absatz := (some "2") }, byteSpan := (45200, 45543) },
    zitat := "(2) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist für Ordnungswidrigkeiten nach den §§ 111 und 113 des Gesetzes über Ordnungswidrigkeiten, die im Aufgabenbereich der Bundespolizei begangen wurden, die in der Rechtsverordnung nach § 93 Absatz 1 bestimmte Bundespolizeibehörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BPolG § 14 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v56 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR13E0B0026", giiSlug := "bpolg", eli := none, jurabk := "BPolG", fassungStand := "Stand: Geändert durch Art. 1 G v. 30.11.2026 I Nr. 364", sourceSha256 := "4678fda3e18c3d5d8df9b5a68d2cd5c0f35a44e12dcbf0f24606330a743a94e6", einheit := "§ 14", pfad := { absatz := (some "3") }, byteSpan := (45543, 45833) },
    zitat := "(3) Die durch oder auf Grund anderer Bundesgesetze übertragene Zuständigkeit von Bundespolizeibehörden für die Verfolgung und Ahndung von Ordnungswidrigkeiten als Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten bleibt unberührt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BPolG § 104 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v57 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR13E0B0026", giiSlug := "bpolg", eli := none, jurabk := "BPolG", fassungStand := "Stand: Geändert durch Art. 1 G v. 30.11.2026 I Nr. 364", sourceSha256 := "4678fda3e18c3d5d8df9b5a68d2cd5c0f35a44e12dcbf0f24606330a743a94e6", einheit := "§ 104", pfad := { absatz := (some "4") }, byteSpan := (297815, 298101) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die in der Rechtsverordnung nach § 93 Absatz 1 bestimmte Bundespolizeibehörde. Sie teilt dem Luftfahrt-Bundesamt die Verhängung einer Geldbuße nach Absatz 2 Nummer 3 mit.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BRAO § 73b Abs. 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v58 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR005650959", giiSlug := "brao", eli := none, jurabk := "BRAO", fassungStand := "Stand: Zuletzt geändert durch Art. 4 G v. 22.12.2025 I Nr. 349", sourceSha256 := "4ca7a0c28059d4293ca26492e2d5a30c53a4c683e7cd63cfff00144826796cf1", einheit := "§ 73b", pfad := { absatz := (some "1") }, byteSpan := (218187, 218494) },
    zitat := "(1) Die Rechtsanwaltskammer ist im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten Verwaltungsbehörde für Ordnungswidrigkeiten nach § 6 der Dienstleistungs-Informationspflichten-Verordnung und nach § 56 des Geldwäschegesetzes, die durch ihre Mitglieder begangen werden.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BSeeSchG § 6 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v59 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR208330965", giiSlug := "bseeschg", eli := none, jurabk := "BSeeSchG", fassungStand := "Neuf: Neugefasst durch Bek. v. 17.6.2016 I 1489;", sourceSha256 := "89aaa85f033702e27190570321498cd6cae1fa64dfce1100b6e78a9f4f8fcf5f", einheit := "§ 6", pfad := { absatz := (some "5") }, byteSpan := (32211, 32858) },
    zitat := "…ommunikation erhobenen Gebühren sowie die von der Berufsgenossenschaft Verkehrswirtschaft Post-Logistik Telekommunikation als Verwaltungsbehörde im Sinne dieses Gesetzes und des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten verhängten Geldbußen. Sie werden zur Kasse der Berufsgenossenschaft Verkehrswirtschaft Post-Logistik Telekommunikation vereinnahmt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- BSeeSchG § 15 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v60 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR208330965", giiSlug := "bseeschg", eli := none, jurabk := "BSeeSchG", fassungStand := "Neuf: Neugefasst durch Bek. v. 17.6.2016 I 1489;", sourceSha256 := "89aaa85f033702e27190570321498cd6cae1fa64dfce1100b6e78a9f4f8fcf5f", einheit := "§ 15", pfad := { absatz := (some "3") }, byteSpan := (88686, 89300) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BSIG 2025 § 65 Abs. 10 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v61 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR12D0B0025", giiSlug := "bsig_2025", eli := none, jurabk := "BSIG 2025", fassungStand := "Stand: Zuletzt geändert durch Art. 2 G v. 30.11.2026 I Nr. 364", sourceSha256 := "7d8da2eb12be3c94e6174030e025c86767ca7ce61bbda61402236703a9b78c86", einheit := "§ 65", pfad := { absatz := (some "10") }, byteSpan := (243796, 244262) },
    zitat := "(10) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BStatG 1987 § 24 → § 36 Abs. 1 Gesetzes über Ordnungswidrigkeiten -/
def v62 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR004620987", giiSlug := "bstatg_1987", eli := none, jurabk := "BStatG 1987", fassungStand := "Neuf: Neugefasst durch Bek. v. 20.10.2016 I 2394", sourceSha256 := "5be464e0e09d3caf80f227fe60c1a3568c39be58cadb61a9f320901c30ab372c", einheit := "§ 24", pfad := {}, byteSpan := (52262, 52997) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Absatz 1 des Gesetzes über Ordnungswidrigkeiten ist das Statistische Bundesamt, soweit es Bundesstatistiken Das Gleiche gilt, soweit dem Statistischen Bundesamt entsprechende Aufgaben bei der Durchführung der Erhebungen nach § 18 obliegen.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BtMG 1981 § 32 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v63 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR106810981", giiSlug := "btmg_1981", eli := none, jurabk := "BtMG 1981", fassungStand := "Neuf: Neugefasst durch Bek. v. 1.3.1994 I 358;", sourceSha256 := "510985421eea06dfbd16be929f7bac4065ad39dfe57c2af5cc4af3343efe24b2", einheit := "§ 32", pfad := { absatz := (some "3") }, byteSpan := (108734, 108942) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesinstitut für Arzneimittel und Medizinprodukte, soweit das Gesetz von ihm ausgeführt wird.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BWahlG § 49a Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v64 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR003830956", giiSlug := "bwahlg", eli := none, jurabk := "BWahlG", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.7.1993 I 1288, 1594;", sourceSha256 := "e25c85a29373425a6ca7ae19d3b092e03927c1ce82da19f5949c710f02bfda7c", einheit := "§ 49a", pfad := { absatz := (some "3") }, byteSpan := (94993, 96069) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- BwBDSGOWiZustV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v65 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR171100008", giiSlug := "bwbdsgowizustv", eli := none, jurabk := "BwBDSGOWiZustV", fassungStand := "Stand: Geändert durch Art. 1 V v. 9.3.2015 I 299", sourceSha256 := "28134bcdf45c5ac9e3ab3bc4ccf80c612d4cc597de6fc8f715b3057a6745908d", einheit := "Eingangsformel", pfad := {}, byteSpan := (1155, 1461) },
    zitat := "Auf Grund des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602), der durch Artikel 1 Nr. 5 Buchstabe b des Gesetzes vom 26. Januar 1998 (BGBl. I S. 156) geändert worden ist, verordnet das Bundesministerium der Verteidigung:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .rechtsgrund }

/-- ChemG § 26 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v66 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR017180980", giiSlug := "chemg", eli := none, jurabk := "ChemG", fassungStand := "Neuf: Neugefasst durch Bek. v. 28.8.2013 I 3498, 3991;", sourceSha256 := "e000fd03336c5938c40d362d58e60d3b2c9374128d4d20df6249e0bb49b80b3d", einheit := "§ 26", pfad := { absatz := (some "4") }, byteSpan := (189242, 190105) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- CSCG Art. 7 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v67 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR202530976", giiSlug := "cscg", eli := none, jurabk := "CSCG", fassungStand := "Stand: Zuletzt geändert durch Art. 2 G v. 2.3.2023 I Nr. 56", sourceSha256 := "ee2d0a447d8f7008e236bb1cdca8b3948b09052b10a12f415a33596a5413db47", einheit := "Art. 7", pfad := { absatz := (some "3") }, byteSpan := (22002, 22287) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Behörde, die von der Landesregierung durch Rechtsverordnung bestimmt wird. Die Landesregierung kann die Ermächtigung auf die zuständige oberste Landesbehörde übertragen.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- CSCG Art. 7 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v68 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR202530976", giiSlug := "cscg", eli := none, jurabk := "CSCG", fassungStand := "Stand: Zuletzt geändert durch Art. 2 G v. 2.3.2023 I Nr. 56", sourceSha256 := "ee2d0a447d8f7008e236bb1cdca8b3948b09052b10a12f415a33596a5413db47", einheit := "Art. 7", pfad := { absatz := (some "4") }, byteSpan := (22287, 22740) },
    zitat := "(4) Wird eine Zuwiderhandlung nach Absatz 1 bei der Beförderung eines Containers auf der Straße in einem Unternehmen begangen, das im Geltungsbereich des Gesetzes weder seinen Sitz noch eine geschäftliche Niederlassung hat, und hat auch der Betroffene im Geltungsbereich des Gesetzes keinen Wohnsitz, so ist Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten das Bundesamt für Logistik und Mobilität.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- CWÜAG § 15 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v69 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR195400994", giiSlug := "cw_ag", eli := none, jurabk := "CWÜAG", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 27.2.2024 I Nr. 71", sourceSha256 := "5d068aaa903dddd3e2e0adefce9b1e7f404ffb3b9168f70b53df1246009e402a", einheit := "§ 15", pfad := { absatz := (some "3") }, byteSpan := (57780, 58087) },
    zitat := "(3) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind das Bundesamt für Wirtschaft und Ausfuhrkontrolle, das örtlich zuständige Landeskriminalamt und das Zentrum für Verifikationsaufgaben der Bundeswehr jeweils für ihren Geschäftsbereich.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- DADG § 15 Abs. 7 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v70 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR09D0B0026", giiSlug := "dadg", eli := none, jurabk := "DADG", fassungStand := "builddate 20260903215502", sourceSha256 := "f91ab917ffb2c9dd9a51372a41e0b393689bce55544cbcdf18a153360b8ec90b", einheit := "§ 15", pfad := { absatz := (some "7") }, byteSpan := (31882, 32016) },
    zitat := "(7) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesnetzagentur.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- DDG § 33 Abs. 10 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v71 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR0950B0024", giiSlug := "ddg", eli := none, jurabk := "DDG", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 12.5.2026 I Nr. 138", sourceSha256 := "edc1229dd80a36dd4a4aac983d41dc41b28beb66ce5a34bfb8cb0ece789c7f73", einheit := "§ 33", pfad := { absatz := (some "10") }, byteSpan := (116451, 117500) },
    zitat := "(10) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- De-Mail-G § 23 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v72 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR066610011", giiSlug := "de-mail-g", eli := none, jurabk := "De-Mail-G", fassungStand := "Stand: Zuletzt geändert durch Art. 4 G v. 3.7.2026 I Nr. 199", sourceSha256 := "0437f18d07ab76512be6f892525ff3571a53431bce436529253c4046e7170fbc", einheit := "§ 23", pfad := { absatz := (some "3") }, byteSpan := (60451, 60620) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Sicherheit in der Informationstechnik.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- DGG § 10 Abs. 6 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v73 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR08D0A0026", giiSlug := "dgg", eli := none, jurabk := "DGG", fassungStand := "builddate 20260806215503", sourceSha256 := "419b54f2e474c50d75bedc169dc1987ea584db16c48523c09d1d49007c0a7f8d", einheit := "§ 10", pfad := { absatz := (some "6") }, byteSpan := (23799, 23933) },
    zitat := "(6) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesnetzagentur.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- DMBilG § 48 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v74 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR211690990", giiSlug := "dmbilg", eli := none, jurabk := "DMBilG", fassungStand := "Neuf: Neugefasst durch Bek. v. 28.7.1994 I 1842;", sourceSha256 := "2ac4e7d6cef83e81a20407cdf7bf4d843ff2f480937e99a9756a24c0aa80a9e5", einheit := "§ 48", pfad := { absatz := (some "4") }, byteSpan := (146224, 146392) },
    zitat := "(4) Verwaltungsbehörde im Sinn des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen der Absätze 1 und 2 das Bundesamt für Justiz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- DNBG § 19 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v75 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR133800006", giiSlug := "dnbg", eli := none, jurabk := "DNBG", fassungStand := "Stand: Zuletzt geändert durch Art. 2 G v. 1.9.2017 I 3346", sourceSha256 := "04dc3117bcbf54adc431577a66ea0714b146b2c8e0ce47cc1b7f20c722e8a4b8", einheit := "§ 19", pfad := { absatz := (some "4") }, byteSpan := (19742, 19864) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Bibliothek.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EAEG § 15 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v76 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR184210998", giiSlug := "eaeg", eli := none, jurabk := "EAEG", fassungStand := "Stand: Zuletzt geändert durch Art. 8 G v. 9.4.2026 I Nr. 97", sourceSha256 := "2e57447dd121cd51ea317c4493f33feab476551952ba3d34ddcaca29c216ef0b", einheit := "§ 15", pfad := { absatz := (some "4") }, byteSpan := (52401, 52531) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EBewMG § 18 Abs. 8 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v77 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR0400B0026", giiSlug := "ebewmg", eli := none, jurabk := "EBewMG", fassungStand := "builddate 20261124215504", sourceSha256 := "32d48832a4e0c216e45f41c4949f5fe2274c7de5c77e985fca6a4dd37787d4d4", einheit := "§ 18", pfad := { absatz := (some "8") }, byteSpan := (40329, 40683) },
    zitat := "(8) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EBIG § 5 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v78 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR044610012", giiSlug := "ebig", eli := none, jurabk := "EBIG", fassungStand := "Stand: Geändert durch Art. 1 G v. 9.11.2022 I 2015", sourceSha256 := "eb0702da4338f7dda8a5c95de531a9b27a597b01dcc3bb3917ae6e75d9ed44aa", einheit := "§ 5", pfad := { absatz := (some "4") }, byteSpan := (10219, 10356) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesverwaltungsamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EDL-G § 12 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v79 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR148310010", giiSlug := "edl-g", eli := none, jurabk := "EDL-G", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 27.2.2025 I Nr. 70", sourceSha256 := "d3bfe43fdb44df5a81f8e0cbaffcd558e10df7a9b200f058a873013821bca6f0", einheit := "§ 12", pfad := { absatz := (some "3") }, byteSpan := (47862, 48025) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Wirtschaft und Ausfuhrkontrolle.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EEG 2014 § 86 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v80 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR106610014", giiSlug := "eeg_2014", eli := none, jurabk := "EEG 2014", fassungStand := "Stand: Zuletzt geändert durch Art. 23 G v. 18.12.2025 I Nr. 347", sourceSha256 := "6b475e8d427c0aff111472ee6f74dc96eb628a4d2513e230bc100a0a08380c83", einheit := "§ 86", pfad := { absatz := (some "3") }, byteSpan := (535969, 536560) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EiMarktV § 7 Abs. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v81 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR031380977", giiSlug := "eimarktv", eli := none, jurabk := "EiMarktV", fassungStand := "Neuf: Neugefasst durch Bek. v. 18.1.1995 I 46", sourceSha256 := "43d873ddca040ca3803798d2bb443dbab18161d07332ec1ace0b46712365a559", einheit := "§ 7", pfad := { absatz := (some "2") }, byteSpan := (22952, 23618) },
    zitat := "(2) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten und",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EinSiG § 60 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v82 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR078610015", giiSlug := "einsig", eli := none, jurabk := "EinSiG", fassungStand := "Stand: Zuletzt geändert durch Art. 26 Abs. 5 G v. 25.3.2026 I Nr. 81", sourceSha256 := "648529d66c6a3e5f44dcba11d7d5ab6944de014447210ae70cb0834d3dd8d99a", einheit := "§ 60", pfad := { absatz := (some "4") }, byteSpan := (134962, 135092) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- ElektroG 2015 § 45 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v83 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR173910015", giiSlug := "elektrog_2015", eli := none, jurabk := "ElektroG 2015", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 25.11.2025 I Nr. 286", sourceSha256 := "ecb875c059ea6046fe27c3188077a47ded7f004365d2250cb9af84c602cc806a", einheit := "§ 45", pfad := { absatz := (some "3") }, byteSpan := (174016, 174826) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1 Nummer 1 bis 5, 7, 10, 13 und 15 das Umweltbundesamt. Für die Zusammenarbeit und den Informationsaustausch mit anderen Behörden, die Sanktionen…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EmsSchEV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v84 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR015830989", giiSlug := "emsschev", eli := none, jurabk := "EmsSchEV", fassungStand := "Stand: Zuletzt geändert durch Art. 4 V v. 18.9.2024 I Nr. 286", sourceSha256 := "eb2cc2a3c7718bce79cd0c95c6fad2b9012ac4f27e25e78dc20db9b04b7467d0", einheit := "Eingangsformel", pfad := {}, byteSpan := (1060, 1538) },
    zitat := "Auf Grund der §§ 7, 9 Abs. 1 Satz 1 Nr. 2, 3, 4 und 6, Satz 2, Abs. 2 Satz 1 Nr. 1 und Abs. 6 des Seeaufgabengesetzes in der Fassung der Bekanntmachung vom 21. Januar 1987 (BGBl. I S. 541), des § 3 Abs. 1 Nr. 2 des Binnenschiffahrtsaufgabengesetzes in der Fassung der Bekanntmachung vom 4. August 1986 (BGBl. I S. 1270) und des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602) wird verordnet:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .sonstig }

/-- EMVG 2016 § 33 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v85 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR287910016", giiSlug := "emvg_2016", eli := none, jurabk := "EMVG 2016", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 20.7.2026 I Nr. 214", sourceSha256 := "3cde3384878b0fba7d21131d7e080ee9ceb5cca168f123105e3428be0828ede7", einheit := "§ 33", pfad := { absatz := (some "4") }, byteSpan := (88323, 88457) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesnetzagentur.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EnEfG § 19 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v86 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR1350B0023", giiSlug := "enefg", eli := none, jurabk := "EnEfG", fassungStand := "builddate 20260506175431", sourceSha256 := "d8da24fa6c8cf6cf3a8d125e2cb9322e4f6ef40254fa01077fb8ede486085391", einheit := "§ 19", pfad := { absatz := (some "3") }, byteSpan := (63777, 63983) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Wirtschaft und Ausfuhrkontrolle, ausgenommen hiervon ist Absatz 1 Nummer 7.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EnergieStG § 66c Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v87 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR153410006", giiSlug := "energiestg", eli := none, jurabk := "EnergieStG", fassungStand := "Stand: Zuletzt geändert durch Art. 11 G v. 25.9.2026 I Nr. 275", sourceSha256 := "a4e14815ed3baad8a36d494089efe85a8a642f70abdf3166ac6f3c4d1b61a2f4", einheit := "§ 66c", pfad := { absatz := (some "3") }, byteSpan := (279741, 279869) },
    zitat := "(3) Verwaltungsbehörde im Sinn des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Hauptzollamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- EnFG § 63 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v88 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR127200022", giiSlug := "enfg", eli := none, jurabk := "EnFG", fassungStand := "Stand: Zuletzt geändert durch Art. 25 G v. 18.12.2025 I Nr. 347", sourceSha256 := "b135db09bb1b4a9e3e0f3c59ac380bfbf677156f876722119a9af316c06c4aca", einheit := "§ 63", pfad := { absatz := (some "3") }, byteSpan := (172518, 172892) },
    zitat := "(3) Verwaltungsbehörde im Sinn des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- EnSiG 1975 § 16 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v89 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR036810974", giiSlug := "ensig_1975", eli := none, jurabk := "EnSiG 1975", fassungStand := "Stand: Zuletzt geändert durch Art. 7 G v. 11.3.2026 I Nr. 66", sourceSha256 := "44c6e74aba76de9ca0d5bf7d91f32d7f3b75f5d72ca94747c055e7b096778c4f", einheit := "§ 16", pfad := {}, byteSpan := (53481, 54726) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EnWG 2005 § 95 Abs. 11 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v90 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR197010005", giiSlug := "enwg_2005", eli := none, jurabk := "EnWG 2005", fassungStand := "Stand: Zuletzt geändert durch Art. 5 G v. 30.11.2026 I Nr. 364", sourceSha256 := "4131a44c8c841975adf5da6695f3b32e43ebb327c55b78a71d55916c71695612", einheit := "§ 95", pfad := { absatz := (some "11") }, byteSpan := (1192269, 1192528) },
    zitat := "(11) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1 Nummer 3e das Bundesamt für Sicherheit in der Informationstechnik, im Übrigen die nach § 54 zuständige Behörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- ErdölBevG 2012 § 40 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v91 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR007410012", giiSlug := "erd_lbevg_2012", eli := none, jurabk := "ErdölBevG 2012", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 9.12.2019 I 2101", sourceSha256 := "84ff7927181f1a693ff8c0796b1a344395823f79fd72193eb0fe6bd1c7dc5b88", einheit := "§ 40", pfad := { absatz := (some "3") }, byteSpan := (101663, 101826) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Wirtschaft und Ausfuhrkontrolle.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- ErsDiG § 57 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v92 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR000100960", giiSlug := "ersdig", eli := none, jurabk := "ErsDiG", fassungStand := "Neuf: Neugefasst durch Bek. v. 17.5.2005 I 1346;", sourceSha256 := "56edfa42a887e50243594a5d86386f901182462a96ef336a0221119f3bada265", einheit := "§ 57", pfad := { absatz := (some "3") }, byteSpan := (127819, 127940) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EStG § 50e Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v93 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR010050934", giiSlug := "estg", eli := none, jurabk := "EStG", fassungStand := "Neuf: Neugefasst durch Bek. v. 8.10.2009 I 3366, 3862;", sourceSha256 := "4fe840484ba536a3fc53c61333ad1e92b96d0c3e739d9f1cf6ed3e256638cb51", einheit := "§ 50e", pfad := { absatz := (some "5") }, byteSpan := (1135802, 1135948) },
    zitat := "(5) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundeszentralamt für Steuern.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EStG § 50f Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v94 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR010050934", giiSlug := "estg", eli := none, jurabk := "EStG", fassungStand := "Neuf: Neugefasst durch Bek. v. 8.10.2009 I 3366, 3862;", sourceSha256 := "4fe840484ba536a3fc53c61333ad1e92b96d0c3e739d9f1cf6ed3e256638cb51", einheit := "§ 50f", pfad := { absatz := (some "3") }, byteSpan := (1137856, 1137999) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die zentrale Stelle nach § 81.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EU-FahrgRBusG § 9 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v95 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR254710013", giiSlug := "eu-fahrgrbusg", eli := none, jurabk := "EU-FahrgRBusG", fassungStand := "Stand: Zuletzt geändert durch Art. 8 G v. 30.11.2019 I 1942", sourceSha256 := "429c4eed452e97b8a118c3b3abc54c13c4b2ab28d5ad84ebba84535c02a1790b", einheit := "§ 9", pfad := { absatz := (some "3") }, byteSpan := (13191, 13347) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die nach § 3 Absatz 1 zuständige Behörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EU-FahrgRSchG § 9 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v96 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR245410012", giiSlug := "eu-fahrgrschg", eli := none, jurabk := "EU-FahrgRSchG", fassungStand := "Stand: Zuletzt geändert Art. 10 G v. 30.11.2019 I 1942", sourceSha256 := "c1b4dddeba84db865b8cf961e945dc375e4891bba41e90cc29be42e949069464", einheit := "§ 9", pfad := { absatz := (some "3") }, byteSpan := (11889, 12109) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die vom Bundesministerium für Verkehr und digitale Infrastruktur durch Rechtsverordnung bestimmte Behörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EU-FahrgRSchV § 4 Abs. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v97 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR257100012", giiSlug := "eu-fahrgrschv", eli := none, jurabk := "EU-FahrgRSchV", fassungStand := "Stand: Geändert durch Art. 3 V v. 15.3.2022 I 485", sourceSha256 := "edc42c54134467058a1bcb7061f18e794d206f0452810781d4bb1dbd58521132", einheit := "§ 4", pfad := { absatz := (some "2") }, byteSpan := (7732, 7868) },
    zitat := "(2) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Eisenbahn-Bundesamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EuLRaumÜbkG Art. 4 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v98 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR206180984", giiSlug := "eulraum_bkg", eli := none, jurabk := "EuLRaumÜbkG", fassungStand := "Stand: Zuletzt geändert durch Art. 285 V v. 19.6.2020 I 1328", sourceSha256 := "67f1b659eef98f19b88ee4b6e9c9fe4a73e1d24f119bdb6232f71df46fe6d53d", einheit := "Art. 4", pfad := { absatz := (some "4") }, byteSpan := (5134, 5272) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Naturschutz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EuWG § 5 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v99 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR007090978", giiSlug := "euwg", eli := none, jurabk := "EuWG", fassungStand := "Neuf: Neugefasst durch Bek. v. 8.3.1994 I 423, 555, 852;", sourceSha256 := "62bdd256f4d24c26788b3ce0af97fe221ee73030025dd8d0205cfa20069181ae", einheit := "§ 5", pfad := { absatz := (some "4") }, byteSpan := (9456, 9946) },
    zitat := "(4) § 49 a Abs. 3 des Bundeswahlgesetzes gilt entsprechend mit der Maßgabe, daß Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten der Stadtwahlleiter ist, wenn ein Wahlberechtigter das Amt eines Wahlvorstehers, stellvertretenden Wahlvorstehers oder eines Beisitzers im Wahlvorstand oder im Stadtwahlausschuß …",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EWGV1349/72DV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v100 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR002730973", giiSlug := "ewgv1349_72dv", eli := none, jurabk := "EWGV1349/72DV", fassungStand := "Stand: Zuletzt geändert durch Art. 10 V v. 10.3.2022 I 428", sourceSha256 := "f4f64c5967354689894072d1271fef025b0c96d9b64eb5cc8c32f65ea96df1f5", einheit := "Eingangsformel", pfad := {}, byteSpan := (1539, 2590) },
    zitat := "…aft und der Finanzen mit Zustimmung des Bundesrates sowie hinsichtlich des § 3 auf Grund des § 5 Abs. 1 Satz 2 des Handelsklassengesetzes und hinsichtlich des § 5 auf Grund des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten vom 24. Mai 1968 (Bundesgesetzbl. I S. 481), zuletzt geändert durch das Gesetz über die Entschädigung für Strafverfolgungsmaßnahmen (StrEG) vom 8. März 1971 (Bundesgesetzbl.…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := .unbekannt, funktion := .rechtsgrund }

/-- EWGV1349/72DV § 4 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v101 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR002730973", giiSlug := "ewgv1349_72dv", eli := none, jurabk := "EWGV1349/72DV", fassungStand := "Stand: Zuletzt geändert durch Art. 10 V v. 10.3.2022 I 428", sourceSha256 := "f4f64c5967354689894072d1271fef025b0c96d9b64eb5cc8c32f65ea96df1f5", einheit := "§ 4", pfad := { absatz := (some "3") }, byteSpan := (10922, 11146) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt für Ernährung und Landwirtschaft, soweit sie nach § 3 für die Überwachung zuständig ist.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EWKFondsG § 26 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v102 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR07C0B0023", giiSlug := "ewkfondsg", eli := none, jurabk := "EWKFondsG", fassungStand := "Stand: Zuletzt geändert durch Art. 5 G v. 13.7.2026 I Nr. 207", sourceSha256 := "de4cb0bc67fc70e7bdf74cc7abf3e9d7eff0439fcebf6c9759fdb0b3f5505d14", einheit := "§ 26", pfad := { absatz := (some "3") }, byteSpan := (56300, 56432) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Umweltbundesamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- EWPBG § 38 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v103 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR256010022", giiSlug := "ewpbg", eli := none, jurabk := "EWPBG", fassungStand := "Stand: Zuletzt geändert durch Art. 20 G v. 18.12.2025 I Nr. 347", sourceSha256 := "7f4ac9f67b822b7183511c240806468c750f59ccdda37905bfe37bbf3b4f322a", einheit := "§ 38", pfad := { absatz := (some "4") }, byteSpan := (180892, 181256) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1 Nummer 3 und 5 die Prüfbehörde oder die durch Rechtsverordnung nach § 48 Absatz 1 Nummer 1a des Strompreisbremsegesetzes hierfür bestimmte Bundesbehörde und in den übrigen Fällen des Absatzes 1 das Bundeskartellamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- eWpG § 31 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v104 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR142310021", giiSlug := "ewpg", eli := none, jurabk := "eWpG", fassungStand := "Stand: zuletzt geändert durch Art. 26 G v. 4.2.2026 I Nr. 33", sourceSha256 := "fecc70b7d01484b917b61a3aeb499c8ffe219f2343a52e4b34aaf4ae78a9c189", einheit := "§ 31", pfad := { absatz := (some "4") }, byteSpan := (59455, 59620) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt für Finanzdienstleistungsaufsicht.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- FahrpersStG § 9 Abs. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v105 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR002770971", giiSlug := "fahrpersstg", eli := none, jurabk := "FahrpersStG", fassungStand := "Neuf: Neugefasst durch Bek. 19.2.1987 I 640;", sourceSha256 := "5b8c76b8c851099cc2f01ee92476369c33c20a5662effd237d4aaab14d126e03", einheit := "§ 9", pfad := { absatz := (some "2") }, byteSpan := (35546, 35923) },
    zitat := "(2) Wird ein Verstoß in einem Unternehmen begangen, das im Geltungsbereich des Gesetzes weder seinen Sitz noch eine geschäftliche Niederlassung hat, und hat auch der Betroffene im Geltungsbereich des Gesetzes keinen Wohnsitz, so ist Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten das Bundesamt für Logistik und Mobilität.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- FahrpersStG § 10 Abs. 2 Nr. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v106 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR002770971", giiSlug := "fahrpersstg", eli := none, jurabk := "FahrpersStG", fassungStand := "Neuf: Neugefasst durch Bek. 19.2.1987 I 640;", sourceSha256 := "5b8c76b8c851099cc2f01ee92476369c33c20a5662effd237d4aaab14d126e03", einheit := "§ 10", pfad := { absatz := (some "2"), nummer := (some "2") }, byteSpan := (37885, 38117) },
    zitat := "auf Ersuchen an Gerichte und die Behörden, die in Bezug auf die Aufgaben nach diesem Gesetz Verwaltungsbehörde nach § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten sind oder",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- FischEtikettV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v107 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR336300002", giiSlug := "fischetikettv", eli := none, jurabk := "FischEtikettV", fassungStand := "Stand: Zuletzt geändert durch Art. 1 V v. 5.11.2015 I 1926", sourceSha256 := "b26b582411ad3ebad5ff18c4130ecfac6af6248d61348c122262125d5ddd5276", einheit := "Eingangsformel", pfad := {}, byteSpan := (928, 2068) },
    zitat := "…n mit dem Bundesministerium für Wirtschaft und Technologie, - auf Grund des § 8 Abs. 3 des Fischetikettierungsgesetzes vom 1. August 2002 (BGBl. I S. 2980) sowie - auf Grund des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602), der durch Artikel 1 Nr. 5 des Gesetzes vom 26. Januar 1998 (BGBl. I S. 165) geändert worden ist:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .rechtsgrund }

/-- FischNATÜbkG Art. 6 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v108 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR200010976", giiSlug := "fischnat_bkg", eli := none, jurabk := "FischNATÜbkG", fassungStand := "Stand: Zuletzt geändert durch Art. 13 G v. 24.5.2016 I 1217", sourceSha256 := "e39ff538518c5bb0234cac40fb41610ec4fbcbe72f2f4be3e934f388c6b4021a", einheit := "Art. 6", pfad := { absatz := (some "3") }, byteSpan := (9615, 10349) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten sind",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- FischRDV 1998 Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v109 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR135500998", giiSlug := "fischrdv_1998", eli := none, jurabk := "FischRDV 1998", fassungStand := "Stand: Zuletzt geändert durch Art. 1 V v. 23.4.2024 I Nr. 136", sourceSha256 := "d7ffe94d95ffeb969917fa2c4b14e5d4fb81422a96833c8b8cfe75e7f1ab4789", einheit := "Eingangsformel", pfad := {}, byteSpan := (3092, 3598) },
    zitat := "…§ 9 Abs. 4 des Seefischereigesetzes vom 12. Juli 1984 (BGBl. I S. 876), der durch Artikel 23 Nr. 5 des Gesetzes vom 2. August 1994 (BGBl. I S. 2018) geändert worden ist, und des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602), der durch Artikel 1 Nr. 5 des Gesetzes vom 26. Januar 1998 (BGBl. I S. 156, 340) geändert worden ist, verordnet das Bundesministerium für Ernährung, Landwirts…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .sonstig }

/-- FKAustG § 28 Abs. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v110 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR253110015", giiSlug := "fkaustg", eli := none, jurabk := "FKAustG", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 22.12.2025 I Nr. 352", sourceSha256 := "328e6a961fe7e4a22321bac7175f10436a08f02a8fccd50467b50ed42a72351e", einheit := "§ 28", pfad := { absatz := (some "2") }, byteSpan := (159840, 159986) },
    zitat := "(2) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundeszentralamt für Steuern.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- FlaggRG § 17 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v111 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR000790951", giiSlug := "flaggrg", eli := none, jurabk := "FlaggRG", fassungStand := "Neuf: Neugefasst durch Bek. v. 26.10.1994 I 3140;", sourceSha256 := "c35c5a3cf3ebf3d42a910adacf12248ff84d2e16d85caef943fdc7d27127573e", einheit := "§ 17", pfad := { absatz := (some "4") }, byteSpan := (36306, 36438) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Flaggenbehörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- FlG § 16 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v112 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR071400008", giiSlug := "flg", eli := none, jurabk := "FlG", fassungStand := "Stand: Zuletzt geändert durch Art. 102 G v. 20.11.2019 I 1626", sourceSha256 := "cf4069b057a74d00c2c944c755e9bb70929f420e4f418fb976c73e9f075f55de", einheit := "§ 16", pfad := { absatz := (some "3") }, byteSpan := (36785, 36950) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt für Landwirtschaft und Ernährung.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- FlugDaG § 18 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v113 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR148410017", giiSlug := "flugdag", eli := none, jurabk := "FlugDaG", fassungStand := "Stand: Zuletzt geändert durch Art. 2 Abs. 3 G v. 20.3.2026 I Nr. 95", sourceSha256 := "79a7bebca8d14b5fff12776acf0f48ac8b0856d37e95fd79813f2f53cc54debb", einheit := "§ 18", pfad := { absatz := (some "3") }, byteSpan := (41052, 41189) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesverwaltungsamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- FlUUG § 30 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v114 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR247010998", giiSlug := "fluug", eli := none, jurabk := "FlUUG", fassungStand := "Stand: Zuletzt geändert durch Art. 153 G v. 20.11.2019 I 1626", sourceSha256 := "6b1fee7549f280e5af7089d2e7d09d7b88ab05db8e8e46add292947937ff412a", einheit := "§ 30", pfad := { absatz := (some "3") }, byteSpan := (66679, 66810) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Luftfahrt-Bundesamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- FoVG § 23 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v115 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR165800002", giiSlug := "fovg", eli := none, jurabk := "FoVG", fassungStand := "Stand: Zuletzt geändert durch Art. 414 V v. 31.8.2015 I 1474", sourceSha256 := "05ea4af2c5badaf77b8c2a92054d8941d665adc42b778c7e0d88bc221bda9cd4", einheit := "§ 23", pfad := { absatz := (some "4") }, byteSpan := (58161, 58849) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- FPfZG § 12 Abs. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v116 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR256410011", giiSlug := "fpfzg", eli := none, jurabk := "FPfZG", fassungStand := "Stand: Zuletzt geändert durch Art. 69 G v. 23.10.2024 I Nr. 323", sourceSha256 := "7659a9c50a5ce69c7b410865fbffb7891f0281692a86374185624a1d6d7f1c1c", einheit := "§ 12", pfad := { absatz := (some "2") }, byteSpan := (26569, 26744) },
    zitat := "(2) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Familie und zivilgesellschaftliche Aufgaben.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- FPKV § 4 Abs. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v117 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR126200994", giiSlug := "fpkv", eli := none, jurabk := "FPKV", fassungStand := "Stand: Zuletzt geändert durch Art. 1 V v. 24.2.2026 I Nr. 48", sourceSha256 := "07466dc3bbba6a0e0da340ffb60bca11bd4f0632ce76b829448f621b308aca05", einheit := "§ 4", pfad := { absatz := (some "2") }, byteSpan := (9379, 9528) },
    zitat := "(2) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesaufsichtsamt für Flugsicherung.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- FreizügG/EU 2004 § 10 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v118 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR198600004", giiSlug := "freiz_gg_eu_2004", eli := none, jurabk := "FreizügG/EU 2004", fassungStand := "Stand: Zuletzt geändert durch Art. 10 G v. 22.10.2026 I Nr. 318", sourceSha256 := "c4b8dff84cf341f4c9fbf2615506d89649f4e4d5671d7badf99688ae05cd0431", einheit := "§ 10", pfad := { absatz := (some "5") }, byteSpan := (42041, 42290) },
    zitat := "(5) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen der Absätze 1 und 3 die in der Rechtsverordnung nach § 93 Absatz 1 des Bundespolizeigesetzes bestimmte Bundespolizeibehörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- FSBetrV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v119 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR020680992", giiSlug := "fsbetrv", eli := none, jurabk := "FSBetrV", fassungStand := "Stand: Zuletzt geändert Art. 2 V v. 19.12.2025 I Nr. 378", sourceSha256 := "37f8f52e1808991c6e55de3e659e1562636f7362be0c2007fc5b0c837e7e4a0c", einheit := "Eingangsformel", pfad := {}, byteSpan := (1117, 1770) },
    zitat := "…sung der Bekanntmachung vom 14. Januar 1981 (BGBl. I S. 61), der durch Artikel 1 Nr. 16 Buchstabe c des Gesetzes vom 30. Juli 1992 (BGBl. I S. 1370) eingefügt worden ist, und des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602), zuletzt geändert durch das Gesetz vom 28. Februar 1992 (BGBl. I S. 372), in Verbindung mit § 63 Nr. 2 des Luftverkehrsgesetzes in der vorgenannten Fassung, zul…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .sonstig }

/-- FSBetrV § 26 → § 36 Gesetzes über Ordnungswidrigkeiten -/
def v120 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR020680992", giiSlug := "fsbetrv", eli := none, jurabk := "FSBetrV", fassungStand := "Stand: Zuletzt geändert Art. 2 V v. 19.12.2025 I Nr. 378", sourceSha256 := "37f8f52e1808991c6e55de3e659e1562636f7362be0c2007fc5b0c837e7e4a0c", einheit := "§ 26", pfad := {}, byteSpan := (27969, 28152) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 des Gesetzes über Ordnungswidrigkeiten ist das Luftfahrt-Bundesamt für die Flugsicherungsaufgaben nach § 27c des Luftverkehrsgesetzes.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- FStrG § 22 Abs. 2 → § 36 Gesetzes über Ordnungswidrigkeiten -/
def v121 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR009030953", giiSlug := "fstrg", eli := none, jurabk := "FStrG", fassungStand := "Neuf: Neugefasst durch Bek. v. 28.6.2007 I 1206;", sourceSha256 := "ceee271502d51967b9e4eb2adc2e0b3dc742132842540cbe5f4f3e8895c7378b", einheit := "§ 22", pfad := { absatz := (some "2") }, byteSpan := (101967, 102402) },
    zitat := "(2) Im Fall des Artikels 90 Absatz 4 oder des Artikels 143e Absatz 2 des Grundgesetzes treten an die Stelle der im Gesetz genannten Straßenbaubehörden der Länder die vom Bundesministerium für Verkehr bestimmten Bundesbehörden oder die Gesellschaft privaten Rechts im Sinne des Infrastrukturgesellschaftserrichtungsgesetzes. Dies gilt auch für die nach § 36 des Gesetzes über Ordnungswidrigkeiten zu bestimmende Behörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- FStrG § 23 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v122 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR009030953", giiSlug := "fstrg", eli := none, jurabk := "FStrG", fassungStand := "Neuf: Neugefasst durch Bek. v. 28.6.2007 I 1206;", sourceSha256 := "ceee271502d51967b9e4eb2adc2e0b3dc742132842540cbe5f4f3e8895c7378b", einheit := "§ 23", pfad := { absatz := (some "3") }, byteSpan := (106639, 106913) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Fernstraßen-Bundesamt für Ordnungswidrigkeiten nach Absatz 1 auf oder an Bundesfernstraßen, soweit dem Bund die Verwaltung einer Bundesfernstraße zusteht.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- FStrPrivFinG § 12 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v123 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR224300994", giiSlug := "fstrprivfing", eli := none, jurabk := "FStrPrivFinG", fassungStand := "Neuf: Neugefasst durch Bek. v. 6.1.2006 I 49;", sourceSha256 := "4b0d2462b51d5e5fa7143a9c133a55d48a8b3451b6da075011fc6ccbabd58ea3", einheit := "§ 12", pfad := { absatz := (some "3") }, byteSpan := (27999, 28544) },
    zitat := "(3) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind für die in einer Rechtsverordnung nach § 3 Absatz 1 Satz 2 jeweils festgelegte Strecke im Zuge einer Bundesfernstraße, für die dem Bund die Verwaltung der Bundesfernstra…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- FuAG § 37 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v124 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR194710017", giiSlug := "fuag", eli := none, jurabk := "FuAG", fassungStand := "Stand: Zuletzt geändert durch Art. 2 G v. 20.7.2026 I Nr. 214", sourceSha256 := "139f3102d036740efbb52a89758e9631723a35e17ac7ed58e825fdc9d5ae61de", einheit := "§ 37", pfad := { absatz := (some "3") }, byteSpan := (111706, 111840) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesnetzagentur.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- G10 2001 § 19 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v125 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR125410001", giiSlug := "g10_2001", eli := none, jurabk := "G10 2001", fassungStand := "Stand: Zuletzt geändert durch Art. 2 Abs. 5 G v. 20.3.2026 I Nr. 95", sourceSha256 := "61208ce20e64c1ddd76734e7433dd99f40d72f2ce20baebbeb0d662cb1967acd", einheit := "§ 19", pfad := { absatz := (some "3") }, byteSpan := (70661, 70816) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die nach § 10 Absatz 1 zuständige Stelle.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GÜG 2008 § 20 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v126 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR030610008", giiSlug := "g_g_2008", eli := none, jurabk := "GÜG 2008", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 3 G v. 22.10.2026 I Nr. 318", sourceSha256 := "9be45ab0e38b52d69b7dd47170168bab994a5b56bfb08955246beeaed36f1a75", einheit := "§ 20", pfad := { absatz := (some "3") }, byteSpan := (43392, 43556) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesinstitut für Arzneimittel und Medizinprodukte.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GüKG 1998 § 12 Abs. 6 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v127 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR148510998", giiSlug := "g_kg_1998", eli := none, jurabk := "GüKG 1998", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 23.2.2026 I Nr. 47", sourceSha256 := "02b806ee5b20abfb17e9cea36e5181639085cc249c971ec5aa99c0b645afdcd2", einheit := "§ 12", pfad := { absatz := (some "6") }, byteSpan := (60561, 62547) },
    zitat := "…n Absätzen 1 und 2 genannten Befugnisse Tatsachen fest, die die Annahme rechtfertigen, dass Zuwiderhandlungen gegen bei denen das Bundesamt nicht Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist, begangen wurden, übermittelt es derartige Feststellungen den zuständigen Behörden. Bei Durchführung der Überwachung nach den Absätzen 4 und 5 gilt Gleiches für schwerw…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GüKG 1998 § 16 Abs. 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v128 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR148510998", giiSlug := "g_kg_1998", eli := none, jurabk := "GüKG 1998", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 23.2.2026 I Nr. 47", sourceSha256 := "02b806ee5b20abfb17e9cea36e5181639085cc249c971ec5aa99c0b645afdcd2", einheit := "§ 16", pfad := { absatz := (some "1") }, byteSpan := (81933, 83456) },
    zitat := "…der Zuverlässigkeit des Unternehmers und der Verkehrsleiter folgende personenbezogenen Daten über abgeschlossene Bußgeldverfahren, bei denen es Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist, speichern und verändern: Das Bundesamt darf diese Daten verwenden, soweit es für die in Satz 1 genannten Zwecke erforderlich ist.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GüKG 1998 § 16 Abs. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v129 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR148510998", giiSlug := "g_kg_1998", eli := none, jurabk := "GüKG 1998", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 23.2.2026 I Nr. 47", sourceSha256 := "02b806ee5b20abfb17e9cea36e5181639085cc249c971ec5aa99c0b645afdcd2", einheit := "§ 16", pfad := { absatz := (some "2") }, byteSpan := (83456, 83988) },
    zitat := "…en Zuwiderhandlungen nach § 19, die in einem Unternehmen mit Sitz im Inland begangen wurden. Über diese Verfahren übermitteln die zuständigen Verwaltungsbehörden im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten dem Bundesamt die Daten nach Absatz 1 Satz 1.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GüKG 1998 § 16 Abs. 2a → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v130 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR148510998", giiSlug := "g_kg_1998", eli := none, jurabk := "GüKG 1998", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 23.2.2026 I Nr. 47", sourceSha256 := "02b806ee5b20abfb17e9cea36e5181639085cc249c971ec5aa99c0b645afdcd2", einheit := "§ 16", pfad := { absatz := (some "2a") }, byteSpan := (83988, 84618) },
    zitat := "…lungen, die aufgeführt sind in Anhang I der Verordnung (EU) 2016/403 in der Fassung vom 2. Mai 2022. Über diese Verfahren übermitteln die zuständigen Verwaltungsbehörden nach § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten dem Bundesamt die Daten nach Absatz 1 Satz 1.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- GüKG 1998 § 16 Abs. 4 Nr. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v131 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR148510998", giiSlug := "g_kg_1998", eli := none, jurabk := "GüKG 1998", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 23.2.2026 I Nr. 47", sourceSha256 := "02b806ee5b20abfb17e9cea36e5181639085cc249c971ec5aa99c0b645afdcd2", einheit := "§ 16", pfad := { absatz := (some "4"), nummer := (some "2") }, byteSpan := (85664, 85974) },
    zitat := "auf Ersuchen an Gerichte und die Behörden, die hinsichtlich der in § 11 genannten Aufgaben Verwaltungsbehörde nach § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten sind, soweit dies zur Verfolgung und Ahndung von Ordnungswidrigkeiten erforderlich ist.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- GüKG 1998 § 17 Abs. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v132 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR148510998", giiSlug := "g_kg_1998", eli := none, jurabk := "GüKG 1998", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 23.2.2026 I Nr. 47", sourceSha256 := "02b806ee5b20abfb17e9cea36e5181639085cc249c971ec5aa99c0b645afdcd2", einheit := "§ 17", pfad := { absatz := (some "2") }, byteSpan := (92781, 94737) },
    zitat := "…er Schweiz begangen wurden, von Amts wegen an die nationale Kontaktstelle des Niederlassungsstaates. Hierzu übermitteln Staatsanwaltschaften und Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten dem Bundesamt nach Eintritt der Rechtskraft der gerichtlichen Entscheidung oder des Bußgeldbescheides die erforderlichen Informationen einschließlich personenbezogener Daten. Da…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GüKG 1998 § 21 Abs. 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v133 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR148510998", giiSlug := "g_kg_1998", eli := none, jurabk := "GüKG 1998", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 23.2.2026 I Nr. 47", sourceSha256 := "02b806ee5b20abfb17e9cea36e5181639085cc249c971ec5aa99c0b645afdcd2", einheit := "§ 21", pfad := { absatz := (some "1") }, byteSpan := (120210, 120551) },
    zitat := "(1) Wird eine Zuwiderhandlung in einem Unternehmen begangen, das seinen Sitz im Inland hat, ist Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten die von der Landesregierung bestimmte Behörde. Die Landesregierung kann die Ermächtigung auf die zuständige oberste Landesbehörde übertragen.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GüKG 1998 § 21 Abs. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v134 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR148510998", giiSlug := "g_kg_1998", eli := none, jurabk := "GüKG 1998", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 23.2.2026 I Nr. 47", sourceSha256 := "02b806ee5b20abfb17e9cea36e5181639085cc249c971ec5aa99c0b645afdcd2", einheit := "§ 21", pfad := { absatz := (some "2") }, byteSpan := (120551, 120761) },
    zitat := "(2) Wird eine Zuwiderhandlung in einem Unternehmen begangen, das seinen Sitz im Ausland hat, ist Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten das Bundesamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GüKG 1998 § 21 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v135 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR148510998", giiSlug := "g_kg_1998", eli := none, jurabk := "GüKG 1998", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 23.2.2026 I Nr. 47", sourceSha256 := "02b806ee5b20abfb17e9cea36e5181639085cc249c971ec5aa99c0b645afdcd2", einheit := "§ 21", pfad := { absatz := (some "3") }, byteSpan := (120761, 121138) },
    zitat := "(3) Abweichend von Absatz 1 ist das Bundesamt Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten für Zuwiderhandlungen nach § 19 Absatz 1 Nummer 2 Buchstabe b, Nummer 5 Buchstabe b, Nummer 6c, 6d, 6e, Absatz 1a, 2 Nummer 2, 3 und Absatz 4 Nummer 1, die in einem Unternehmen, das seinen Sitz im Inland hat, begangen wurden.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GefahrgutG § 9a Abs. 6 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v136 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR021210975", giiSlug := "gefahrgutg", eli := none, jurabk := "GefahrgutG", fassungStand := "Stand: Neugefasst durch Bek. v. 7.7.2009 I 1774, 3975", sourceSha256 := "0fefb031e0178ae530bfe19ac8e89b133979aeae84b404558c9cbd8ce0b3f02f", einheit := "§ 9a", pfad := { absatz := (some "6") }, byteSpan := (33840, 35579) },
    zitat := "…lung von wiederholten Verstößen nach den Absätzen 2 und 3 folgende personenbezogene Daten über abgeschlossene Bußgeldverfahren, bei denen sie Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten sind, oder die ihnen von einer anderen zuständigen Verwaltungsbehörde übermittelt wurden, speichern und verändern: Die in Absatz 5 bestimmten Stellen dürfen diese Daten verwe…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GefahrgutG § 9a Abs. 7 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v137 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR021210975", giiSlug := "gefahrgutg", eli := none, jurabk := "GefahrgutG", fassungStand := "Stand: Neugefasst durch Bek. v. 7.7.2009 I 1774, 3975", sourceSha256 := "0fefb031e0178ae530bfe19ac8e89b133979aeae84b404558c9cbd8ce0b3f02f", einheit := "§ 9a", pfad := { absatz := (some "7") }, byteSpan := (35579, 35910) },
    zitat := "(7) Die zuständigen Verwaltungsbehörden im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten übermitteln den in Absatz 5 bestimmten Stellen nach Eintritt der Rechtskraft des Bußgeldbescheides oder nach dem Eintritt der Rechtskraft der gerichtlichen Entscheidung die in Absatz 6 Satz 1 genannten Daten.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GefahrgutG § 10 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v138 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR021210975", giiSlug := "gefahrgutg", eli := none, jurabk := "GefahrgutG", fassungStand := "Stand: Neugefasst durch Bek. v. 7.7.2009 I 1774, 3975", sourceSha256 := "0fefb031e0178ae530bfe19ac8e89b133979aeae84b404558c9cbd8ce0b3f02f", einheit := "§ 10", pfad := { absatz := (some "3") }, byteSpan := (39210, 39714) },
    zitat := "…inen Sitz noch eine geschäftliche Niederlassung hat, und hat auch die betroffene Person im Geltungsbereich des Gesetzes keinen Wohnsitz, so sind Verwaltungsbehörden im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten die in § 9a Abs. 5 genannten Stellen.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GenG § 152 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v139 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR000550889", giiSlug := "geng", eli := none, jurabk := "GenG", fassungStand := "Neuf: Neugefasst durch Bek. v. 16.10.2006 I 2230;", sourceSha256 := "5da78d65b237047a09ffb725ad3eb71be5ce883b254e29fb44fda77c35bfdfbd", einheit := "§ 152", pfad := { absatz := (some "3") }, byteSpan := (252719, 253113) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1a bei einer Genossenschaft, die ein Unternehmen von öffentlichem Interesse nach § 316a Satz 2 Nummer 2 des Handelsgesetzbuchs ist, die Bundesanstalt für Finanzdienstleistungsaufsicht, in den übrigen Fällen des Absatzes 1a das Bundesamt für Justiz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GenTG § 38 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v140 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR110800990", giiSlug := "gentg", eli := none, jurabk := "GenTG", fassungStand := "Neuf: Neugefasst durch Bek. v. 16.12.1993 I 2066;", sourceSha256 := "f0212ce1f9d6a371add5afc4e643fa42b4e4022559e7655db826ed12237826cd", einheit := "§ 38", pfad := { absatz := (some "3") }, byteSpan := (166382, 166590) },
    zitat := "(3) Soweit dieses Gesetz von Bundesbehörden ausgeführt wird, ist Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten die nach Landesrecht zuständige Behörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GewO § 144 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v141 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR002450869", giiSlug := "gewo", eli := none, jurabk := "GewO", fassungStand := "Neuf: Neugefasst durch Bek. v. 22.2.1999 I 202", sourceSha256 := "7fc53f8e2dedec00f9f43c8b71e0d043615d0e2be20463c56d5b360846f64bdb", einheit := "§ 144", pfad := { absatz := (some "5") }, byteSpan := (363377, 363613) },
    zitat := "(5) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1 Nummer 2 und 3 und des Absatzes 2 Nummer 1 das Bundesamt für Wirtschaft und Ausfuhrkontrolle.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GmbHG § 87 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v142 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR004770892", giiSlug := "gmbhg", eli := none, jurabk := "GmbHG", fassungStand := "Stand: Zuletzt geändert durch Art. 5 G v. 30.11.2026 I Nr. 361", sourceSha256 := "506385b8e03e170cb4dc10078ebb2a1aba05b37fdb2b8b66c5bffc22f41f1d90", einheit := "§ 87", pfad := { absatz := (some "5") }, byteSpan := (175324, 175657) },
    zitat := "(5) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist bei einer Gesellschaft, die ein Unternehmen von öffentlichem Interesse nach § 316a Satz 2 Nummer 2 des Handelsgesetzbuchs ist, die Bundesanstalt für Finanzdienstleistungsaufsicht, im Übrigen das Bundesamt für Justiz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GWB § 82 Abs. 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v143 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR252110998", giiSlug := "gwb", eli := none, jurabk := "GWB", fassungStand := "Neuf: Neugefasst durch Bek. v. 26.6.2013 I 1750, 3245;", sourceSha256 := "c197e700268b91dbe191816de80c48f706e419856015be92454aeae6f29fa4cb", einheit := "§ 82", pfad := { absatz := (some "1") }, byteSpan := (385421, 386588) },
    zitat := "(1) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GWB § 82 Abs. 1a → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v144 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR252110998", giiSlug := "gwb", eli := none, jurabk := "GWB", fassungStand := "Neuf: Neugefasst durch Bek. v. 26.6.2013 I 1750, 3245;", sourceSha256 := "c197e700268b91dbe191816de80c48f706e419856015be92454aeae6f29fa4cb", einheit := "§ 82", pfad := { absatz := (some "1a") }, byteSpan := (386588, 387089) },
    zitat := "(1a) Abweichend von Absatz 1 Nummer 2 ist Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten in den Fällen des § 81 Absatz 2 Nummer 5b dieses Gesetzes, soweit die Ordnungswidrigkeit im Zusammenhang mit einer Ordnungswidrigkeit nach § 3 Absatz 1 des Kraftstoffpreisanpas…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- GwG 2017 § 56 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v145 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR182210017", giiSlug := "gwg_2017", eli := none, jurabk := "GwG 2017", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 29.6.2026 I Nr. 197", sourceSha256 := "e6c3dda080da5cbf6a3b3657feb8184380c09542c154e3bad8828dc2230f3d2f", einheit := "§ 56", pfad := { absatz := (some "5") }, byteSpan := (371162, 371533) },
    zitat := "(5) Die jeweils nach § 50 Nummer 1, 5a und 7a bis 9 zuständige Aufsichtsbehörde ist auch Verwaltungsbehörde nach § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten. Für Ordnungswidrigkeiten nach Absatz 1 Satz 1 Nummer 54 bis 66 ist Verwaltungsbehörde nach § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten das Bundesverwaltungsamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- HGB § 104a Abs. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v146 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR002190897", giiSlug := "hgb", eli := none, jurabk := "HGB", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 3011.2026 I Nr. 361", sourceSha256 := "244e928a89182f45c378dfa3daa4f808617f92262ca72b3aa37f60d36f6a7ed1", einheit := "§ 104a", pfad := { absatz := (some "2") }, byteSpan := (147095, 147255) },
    zitat := "(2) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt für Finanzdienstleistungsaufsicht.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- HGB § 334 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v147 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR002190897", giiSlug := "hgb", eli := none, jurabk := "HGB", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 3011.2026 I Nr. 361", sourceSha256 := "244e928a89182f45c378dfa3daa4f808617f92262ca72b3aa37f60d36f6a7ed1", einheit := "§ 334", pfad := { absatz := (some "4") }, byteSpan := (561325, 562337) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- HGB § 340n Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v148 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR002190897", giiSlug := "hgb", eli := none, jurabk := "HGB", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 3011.2026 I Nr. 361", sourceSha256 := "244e928a89182f45c378dfa3daa4f808617f92262ca72b3aa37f60d36f6a7ed1", einheit := "§ 340n", pfad := { absatz := (some "4") }, byteSpan := (655149, 655464) },
    zitat := "(4) Verwaltungsbehörde im Sinn des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen der Absätze 1 und 2a die Bundesanstalt für Finanzdienstleistungsaufsicht, in den Fällen des Absatzes 2 die Abschlussprüferaufsichtsstelle beim Bundesamt für Wirtschaft und Ausfuhrkontrolle.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- HGB § 341n Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v149 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR002190897", giiSlug := "hgb", eli := none, jurabk := "HGB", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 3011.2026 I Nr. 361", sourceSha256 := "244e928a89182f45c378dfa3daa4f808617f92262ca72b3aa37f60d36f6a7ed1", einheit := "§ 341n", pfad := { absatz := (some "4") }, byteSpan := (703756, 704324) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen der Absätze 1 und 2a die Bundesanstalt für Finanzdienstleistungsaufsicht für die ihrer Aufsicht unterliegenden Versicherungsunternehmen und Pensionsfonds. Un…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- HGB § 341x Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v150 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR002190897", giiSlug := "hgb", eli := none, jurabk := "HGB", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 3011.2026 I Nr. 361", sourceSha256 := "244e928a89182f45c378dfa3daa4f808617f92262ca72b3aa37f60d36f6a7ed1", einheit := "§ 341x", pfad := { absatz := (some "3") }, byteSpan := (726977, 727145) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1 das Bundesamt für Justiz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- HGB § 342o Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v151 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR002190897", giiSlug := "hgb", eli := none, jurabk := "HGB", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 3011.2026 I Nr. 361", sourceSha256 := "244e928a89182f45c378dfa3daa4f808617f92262ca72b3aa37f60d36f6a7ed1", einheit := "§ 342o", pfad := { absatz := (some "3") }, byteSpan := (773835, 773973) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Justiz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- HinSchGOWiZustV Eingangsformel → § 36 Abs. 1 Nr. 2 Buchst. b Gesetzes über Ordnungswidrigkeiten -/
def v152 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR06F0A0025", giiSlug := "hinschgowizustv", eli := none, jurabk := "HinSchGOWiZustV", fassungStand := "builddate 20260506175213", sourceSha256 := "bd8857418b05b73c298ed63655cd8092dbc0f70731312493a47b34d2526a152f", einheit := "Eingangsformel", pfad := {}, byteSpan := (1120, 1449) },
    zitat := "Das Bundesministerium der Justiz verordnet aufgrund des § 36 Absatz 1 Nummer 2 Buchstabe b und Absatz 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602), das zuletzt durch Artikel 10 des Gesetzes vom 12. Juli 2024 (BGBl. 2024 I Nr. 234) geändert worden ist:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "2"), buchstabe := (some "b") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .rechtsgrund }

/-- HinSchGOWiZustV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v153 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR06F0A0025", giiSlug := "hinschgowizustv", eli := none, jurabk := "HinSchGOWiZustV", fassungStand := "builddate 20260506175213", sourceSha256 := "bd8857418b05b73c298ed63655cd8092dbc0f70731312493a47b34d2526a152f", einheit := "Eingangsformel", pfad := {}, byteSpan := (1120, 1449) },
    zitat := "Das Bundesministerium der Justiz verordnet aufgrund des § 36 Absatz 1 Nummer 2 Buchstabe b und Absatz 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602), das zuletzt durch Artikel 10 des Gesetzes vom 12. Juli 2024 (BGBl. 2024 I Nr. 234) geändert worden ist:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .rechtsgrund }

/-- HkNRG § 8 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v154 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR0090B0023", giiSlug := "hknrg", eli := none, jurabk := "HkNRG", fassungStand := "Stand: Geändert durch Art. 2 G v. 5.2.2024 I Nr. 32", sourceSha256 := "60d4a8aa2039f9c7c7dd3f72f7295e5aacf4e5b4de7bb0d27ccd2dddebe76ea0", einheit := "§ 8", pfad := { absatz := (some "3") }, byteSpan := (35892, 36108) },
    zitat := "(3) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind die zuständigen Stellen nach § 5 Absatz 1 Nummer 7 Buchstabe a jeweils für ihren Geschäftsbereich.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- HNSG § 12 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v155 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR307910021", giiSlug := "hnsg", eli := none, jurabk := "HNSG", fassungStand := "builddate 20231128213556", sourceSha256 := "14e771cdecb56b0dd935a263723ee2f1681fd02b7fdcd0cd56fe80f1d931a25d", einheit := "§ 12", pfad := { absatz := (some "3") }, byteSpan := (13020, 13472) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- HochseeSchG § 22 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v156 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR0750A0026", giiSlug := "hochseeschg", eli := none, jurabk := "HochseeSchG", fassungStand := "builddate 20261022215511", sourceSha256 := "6abf2dbc21cd9a308424573a89a0f8770950327ef3d460e6f6826f63b4f8cb0d", einheit := "§ 22", pfad := { absatz := (some "3") }, byteSpan := (67122, 67265) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Naturschutz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- HoheSeeEinbrG § 10 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v157 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR245510998", giiSlug := "hoheseeeinbrg", eli := none, jurabk := "HoheSeeEinbrG", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 13.3.2026 I Nr. 70", sourceSha256 := "b201745a7b31b09648c321fbbd670b2cbb09568a117fefa64cfda18391043b21", einheit := "§ 10", pfad := { absatz := (some "3") }, byteSpan := (26245, 26736) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- HohSeeEinbrV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v158 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR024780977", giiSlug := "hohseeeinbrv", eli := none, jurabk := "HohSeeEinbrV", fassungStand := "Stand: Zuletzt geändert durch Art. 10 G v. 27.9.1994 I 2705", sourceSha256 := "89c0d698eb0165107c9b59e49c1a3cc9811e614e99dfeb180c080a051af7d78a", einheit := "Eingangsformel", pfad := {}, byteSpan := (1193, 1841) },
    zitat := "…n mit dem Bundesminister der Finanzen und im übrigen im Einvernehmen mit den Bundesministerien des Innern und für Wirtschaft - mit Zustimmung des Bundesrates sowie auf Grund des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten verordnet:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rechtsgrund }

/-- HolzSiG § 7 Abs. 6 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v159 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR134500011", giiSlug := "holzsig", eli := none, jurabk := "HolzSiG", fassungStand := "Stand: Zuletzt geändert durch Art. 113 G v. 10.8.2021 I 3436", sourceSha256 := "5aceeda3472010ab346b807c68a721a0f0a6058278d8704a4720284137275fec", einheit := "§ 7", pfad := { absatz := (some "6") }, byteSpan := (23287, 23465) },
    zitat := "(6) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt, soweit das Gesetz durch diese ausgeführt wird.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- HSeeZG § 9 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v160 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR209510015", giiSlug := "hseezg", eli := none, jurabk := "HSeeZG", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 19 G v. 22.10.2026 I Nr. 318", sourceSha256 := "5ff1ead6a0fcdfba0847b7368b0b937bd9df6698efd3671cfbda8e18c43509ad", einheit := "§ 9", pfad := { absatz := (some "3") }, byteSpan := (19643, 19806) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Seeschifffahrt und Hydrographie.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- IntZLuftAbkProtG Art. 2 Abs. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v161 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR021020996", giiSlug := "intzluftabkprotg", eli := none, jurabk := "IntZLuftAbkProtG", fassungStand := "builddate 20120625150049", sourceSha256 := "4cf1004db3447502b5d326caf739dec00ba86d20a08fa57d062a7bbaa1c7257a", einheit := "Art. 2", pfad := { absatz := (some "2") }, byteSpan := (1904, 2247) },
    zitat := "(2) Ordnungswidrig handelt, wer entgegen Absatz 1 eine Anweisung nicht, nicht richtig oder nicht rechtzeitig befolgt. Die Ordnungswidrigkeit kann mit einer Geldbuße bis zu zehntausend Deutsche Mark geahndet werden. Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Luftfahrt-Bundesamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- InVeKoSV 2015 § 34 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v162 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR016610015", giiSlug := "invekosv_2015", eli := none, jurabk := "InVeKoSV 2015", fassungStand := "Stand: Zuletzt geändert durch Art. 15 Abs. 10 G v. 3.7.2026 I Nr. 199", sourceSha256 := "ee103863994aa09e3f2f98120845faa80bfc7d69029b7c2957e1e8e5e7ff12b5", einheit := "§ 34", pfad := {}, byteSpan := (89206, 89842) },
    zitat := "Verwaltungsbehörde im Sinne des Marktorganisationsgesetzes und des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist bei Stützungsregelungen nach soweit im Rahmen dieser Verordnung die in § 1 Absatz 1 Nummer 1 bis 6 genannten Rechtsakte, das Marktorganisationsgesetz und diese Verordnung von den Ländern durchgeführt werden, vorbehaltlich einer Regelung nach § 38 Absatz 3 Satz 4 des Marktorganisationsgesetzes die zuständige oberste Landesbehörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- InvStG 2018 § 55 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v163 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR173010016", giiSlug := "invstg_2018", eli := none, jurabk := "InvStG 2018", fassungStand := "Stand: Zuletzt geändert durch Art. 28 G v. 4.2.2026 I Nr. 33", sourceSha256 := "26e468a75bf1be3ddd072f409ffc05a7b51828b0e55e270e1a199dca6d033900", einheit := "§ 55", pfad := { absatz := (some "3") }, byteSpan := (179859, 180007) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die in § 4 genannte Finanzbehörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- JuSchG § 28 Abs. 7 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v164 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR273000002", giiSlug := "juschg", eli := none, jurabk := "JuSchG", fassungStand := "Stand: Zuletzt geändert durch Art. 4 G v. 6.10.2026 I Nr. 589", sourceSha256 := "ef60ad8d94663e934cb44c874f5f81ade7ae33e56aaea15604014c165f5a9d45", einheit := "§ 28", pfad := { absatz := (some "7") }, byteSpan := (91151, 91363) },
    zitat := "(7) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 3 Nummer 2 und 4 die Bundeszentrale für Kinder- und Jugendmedienschutz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- KAGB § 340 Abs. 10 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v165 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR198110013", giiSlug := "kagb", eli := none, jurabk := "KAGB", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 9.4.2026 I Nr. 97", sourceSha256 := "34e8b51e7eb71d4f0ff91aef63ff57074c0b0d89fa79d1bd6bbe48d060d03ab4", einheit := "§ 340", pfad := { absatz := (some "10") }, byteSpan := (1434552, 1434683) },
    zitat := "(10) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- KCanG § 36 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v166 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR06D0B0024", giiSlug := "kcang", eli := none, jurabk := "KCanG", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 2 G v. 22.10.2026 I Nr. 318", sourceSha256 := "b310947377caf4e070645088468613fe9d1d0bf0378835a9a951444e06f3dfef", einheit := "§ 36", pfad := { absatz := (some "3") }, byteSpan := (128375, 128571) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist im Fall von Absatz 1 Nummer 37 die Bundesanstalt für Landwirtschaft und Ernährung.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- KfSachvG § 20 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v167 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR020860971", giiSlug := "kfsachvg", eli := none, jurabk := "KfSachvG", fassungStand := "Stand: Zuletzt geändert durch Art. 6 G v. 12.7.2021 I 3091", sourceSha256 := "e60b760b5e3fcda60b670a16d6f2d089f8e7f391ebf5ec2408b8210d905eceb0", einheit := "§ 20", pfad := { absatz := (some "3") }, byteSpan := (35311, 35457) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Anerkennungsbehörde (§ 15 Nr. 1).",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- KHfEVerbG § 7 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v168 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR239400008", giiSlug := "khfeverbg", eli := none, jurabk := "KHfEVerbG", fassungStand := "Stand: Zuletzt geändert durch Art. 2 Abs. 24 G v. 20.12.2022 I 2752", sourceSha256 := "c4ecc0f73c92b3109e12e2c95e96e267eaf1dd2fbd590b7aa76de17581e43924", einheit := "§ 7", pfad := { absatz := (some "5") }, byteSpan := (19891, 20064) },
    zitat := "(5) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt, soweit das Gesetz durch diese ausgeführt wird.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- KI-MIG § 17 Abs. 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v169 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR0DF0B0026", giiSlug := "ki-mig", eli := none, jurabk := "KI-MIG", fassungStand := "builddate 20261028220005", sourceSha256 := "f1a6d789f0b68009fa321c7f2edbe632f238acdb82ea6c3cb7c8ebfcd9666287", einheit := "§ 17", pfad := { absatz := (some "1") }, byteSpan := (55303, 55729) },
    zitat := "(1) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind in den Fällen des § 15 Absatz 1 und 2 sowie des Artikels 99 Absatz 3 bis 5 der Verordnung (EU) 2024/1689 die Marktüberwachungsbehörden nach § 2 Absatz 1 bis 8, die notifizierenden Behörden nach § 3 Absatz 1 und 2 Satz 1 und die Stellen nach § 3 Absatz 4 Satz 1 und 2 jeweils für ihren Geschäftsbereich.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- KMAG § 47 Abs. 13 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v170 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR1B60B0024", giiSlug := "kmag", eli := none, jurabk := "KMAG", fassungStand := "Stand: Zuletzt geändert durch Art. 21 G v. 25.3.2026 I Nr. 81", sourceSha256 := "f14036d14783ea8a1ba46ad0ac2bc95d97ccd221cf7b068bc23edb35a4faac00", einheit := "§ 47", pfad := { absatz := (some "13") }, byteSpan := (212119, 212250) },
    zitat := "(13) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- KredWG § 60 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v171 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR008810961", giiSlug := "kredwg", eli := none, jurabk := "KredWG", fassungStand := "Neuf: Neugefasst durch Bek. v. 9.9.1998 I 2776", sourceSha256 := "32a7d9c50c40430a02114f0722084784c9cd2e608dbb04b711103d7872d69442", einheit := "§ 60", pfad := {}, byteSpan := (1197562, 1197683) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- KRITISDachG § 24 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v172 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR0420B0026", giiSlug := "kritisdachg", eli := none, jurabk := "KRITISDachG", fassungStand := "builddate 20261124215505", sourceSha256 := "4d6e547a0f324c6a847161f6cedbfcc49bcbbf68c497f0f64ae16d892a519ea3", einheit := "§ 24", pfad := { absatz := (some "3") }, byteSpan := (81931, 82248) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1 Nummer 1 und 2 Buchstabe a das Bundesamt für Bevölkerungsschutz und Katastrophenhilfe und in den übrigen Fällen die jeweils nach § 3 Absatz 2 Satz 1 zuständige Behörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- KrWaffKontrG § 23 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v173 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR004440961", giiSlug := "krwaffkontrg", eli := none, jurabk := "KrWaffKontrG", fassungStand := "Neuf: Neugefasst durch Bek. v. 22.11.1990 I 2506;", sourceSha256 := "80d7e54a5f38a5b43ae7e3b7e66f620758672f46b3136f046b5061c77c2f9d81", einheit := "§ 23", pfad := {}, byteSpan := (71234, 71646) },
    zitat := "Das Bundesministerium für Wirtschaft und Energie, das Bundesministerium für Verkehr und digitale Infrastruktur und das Bundesministerium der Finanzen sind, soweit sie nach § 14 Abs. 1 und 2 für die Überwachung zuständig sind, zugleich Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten. § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten gilt entsprechend.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- KrWaffKontrG § 23 → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v174 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR004440961", giiSlug := "krwaffkontrg", eli := none, jurabk := "KrWaffKontrG", fassungStand := "Neuf: Neugefasst durch Bek. v. 22.11.1990 I 2506;", sourceSha256 := "80d7e54a5f38a5b43ae7e3b7e66f620758672f46b3136f046b5061c77c2f9d81", einheit := "§ 23", pfad := {}, byteSpan := (71234, 71646) },
    zitat := "Das Bundesministerium für Wirtschaft und Energie, das Bundesministerium für Verkehr und digitale Infrastruktur und das Bundesministerium der Finanzen sind, soweit sie nach § 14 Abs. 1 und 2 für die Überwachung zuständig sind, zugleich Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten. § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten gilt entsprechend.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .entsprechendeAnwendung }

/-- KrWaffKontrGDV 3 Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v175 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR008410969", giiSlug := "krwaffkontrgdv_3", eli := none, jurabk := "KrWaffKontrGDV 3", fassungStand := "Stand: Zuletzt geändert durch Art. 32 V v. 31.8.2015 I 1474", sourceSha256 := "c6c6387f4410f1906f1bcd72f782bf64674c4ea4bc4bad2099e97c1fd22a290f", einheit := "Eingangsformel", pfad := {}, byteSpan := (1072, 1448) },
    zitat := "Auf Grund des § 23 des Gesetzes über die Kontrolle von Kriegswaffen vom 20. April 1961 (Bundesgesetzbl. I S. 444), geändert durch das Einführungsgesetz zum Gesetz über Ordnungswidrigkeiten vom 24. Mai 1968 (Bundesgesetzbl. I S. 503), in Verbindung mit § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten vom 24. Mai 1968 (Bundesgesetzbl. I S. 481) wird verordnet:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := .unbekannt, funktion := .sonstig }

/-- KrWaffUnbrUmgV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v176 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR131800018", giiSlug := "krwaffunbrumgv", eli := none, jurabk := "KrWaffUnbrUmgV", fassungStand := "builddate 20260506175426", sourceSha256 := "0754fdf0e8952533de96157640201677181e261d841ce2f682c0aa5dbe822b15", einheit := "Eingangsformel", pfad := {}, byteSpan := (1251, 1869) },
    zitat := "… vom 22. November 1990 (BGBl. I S. 2506), die zuletzt durch Artikel 30 Nummer 2 und 3 der Verordnung vom 31. August 2015 (BGBl. I S. 1474) geändert worden sind, und auf Grund des § 36 Absatz 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602), der zuletzt durch Artikel 1 Nummer 5 Buchstabe b des Gesetzes vom 26. Januar 1998 (BGBl. I S. 156) geändert worden ist, verordnet das Bundesministerium für Wir…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .rechtsgrund }

/-- KrWG § 69 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v177 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR021210012", giiSlug := "krwg", eli := none, jurabk := "KrWG", fassungStand := "Stand: Zuletzt geändert durch Art. 17 G v. 22.7.2026 I Nr. 224", sourceSha256 := "8c1f0c66328a316b42361ebfcc9d89b7c426e3096c941cd4912ef10c21c5b9dc", einheit := "§ 69", pfad := { absatz := (some "4") }, byteSpan := (281001, 281590) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Logistik und Mobilität, soweit es sich um Ordnungswidrigkeiten nach Absatz 1 Nummer 6 bis 8 oder nach Absatz 2 Nummer 1, 7, 8, 10 bis 13 und 15 handelt und…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- KrZwMG § 44 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v178 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR19B0B0023", giiSlug := "krzwmg", eli := none, jurabk := "KrZwMG", fassungStand := "Stand: Geändert durch Art. 20 G v. 25.3.2026 I Nr. 81", sourceSha256 := "b9a0e929a658afa422f48c35fbf4f256dcd95c68a2c1495b219af665ca03f2e1", einheit := "§ 44", pfad := { absatz := (some "3") }, byteSpan := (153021, 153151) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- KStTG § 18 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v179 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR1600B0025", giiSlug := "ksttg", eli := none, jurabk := "KStTG", fassungStand := "builddate 20261124215513", sourceSha256 := "2d293eae75bf674c334b7ac24ae86cedeacaf06c8ff80ea04f954d24e0dcd6bd", einheit := "§ 18", pfad := { absatz := (some "3") }, byteSpan := (61314, 61460) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundeszentralamt für Steuern.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- KSVG § 36 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v180 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR007050981", giiSlug := "ksvg", eli := none, jurabk := "KSVG", fassungStand := "Stand: Zuletzt geändert durch Art. 7c G v. 24.7.2026 I Nr. 228", sourceSha256 := "c7f12c3e6febe6cb4f2168ed716bc91957e8939f20d8295e81e44d263a7ee1ae", einheit := "§ 36", pfad := { absatz := (some "4") }, byteSpan := (69966, 70452) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- KVBG § 65 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v181 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR181810020", giiSlug := "kvbg", eli := none, jurabk := "KVBG", fassungStand := "Stand: Zuletzt geändert durch Art. 2 G v. 25.11.2025 I Nr. 283", sourceSha256 := "1ce15edb73e85eda9963d63433b330938a30feffe36f15ed129321f2102e2ec4", einheit := "§ 65", pfad := { absatz := (some "3") }, byteSpan := (182287, 182421) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesnetzagentur.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- KWMV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v182 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR009200995", giiSlug := "kwmv", eli := none, jurabk := "KWMV", fassungStand := "Stand: Zuletzt geändert durch Art. 33 G v. 21.12.2000 I 1956", sourceSha256 := "47376b453ac3b6dad96c5be748f7bca60036410e9ff4cdc34c982f4c2e333d6f", einheit := "Eingangsformel", pfad := {}, byteSpan := (1120, 1602) },
    zitat := "Auf Grund des § 12a Abs. 1 Satz 1 des Gesetzes über die Kontrolle von Kriegswaffen in der Fassung der Bekanntmachung vom 22. November 1990 (BGBl. I S. 2506), der durch Artikel 2 des Gesetzes vom 9. August 1994 (BGBl. I S. 2068) eingefügt worden ist, verordnet die Bundesregierung, und auf Grund des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602) verordnet das Bundesministerium für Wirtschaft:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .rechtsgrund }

/-- LkSG § 24 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v183 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR295910021", giiSlug := "lksg", eli := none, jurabk := "LkSG", fassungStand := "builddate 20260506175904", sourceSha256 := "aba111dd9a7645d42f1129418e9a2c432cdf299df54db95a5eb05ea7adbb807d", einheit := "§ 24", pfad := { absatz := (some "5") }, byteSpan := (60450, 60701) },
    zitat := "(5) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Wirtschaft und Ausfuhrkontrolle. Für die Rechts- und Fachaufsicht über das Bundesamt gilt § 19 Absatz 1 Satz 2 und 3.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- LobbyRG § 7 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v184 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR081800021", giiSlug := "lobbyrg", eli := none, jurabk := "LobbyRG", fassungStand := "Stand: Zuletzt geändert durch Art. 4 G v. 12.6.2024 I Nr. 190", sourceSha256 := "de834c386091087e160182d296aaa8b4b3bbd11590aebe4074e65ae2bd5fe093", einheit := "§ 7", pfad := { absatz := (some "4") }, byteSpan := (39338, 39488) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist der Direktor beim Deutschen Bundestag.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- LotsO 1987 Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v185 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR012900987", giiSlug := "lotso_1987", eli := none, jurabk := "LotsO 1987", fassungStand := "Stand: Zuletzt geändert durch Art. 68 V v. 2.6.2016 I 1257", sourceSha256 := "7df068e817aaaee3292913ac67bf1810cf35e71d4f39cd9b4808300665ebc638", einheit := "Eingangsformel", pfad := {}, byteSpan := (1416, 1808) },
    zitat := "Auf Grund des § 5 Abs. 1 Nr. 1, 3 und 5, Abs. 2 und § 6 Abs. 2 des Gesetzes über das Seelotswesen in der Fassung der Bekanntmachung vom 13. September 1984 (BGBl. I S. 1213) und des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602) wird nach Anhörung der Küstenländer und der Bundeslotsenkammer verordnet:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .sonstig }

/-- LuftSiG § 18 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v186 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR007810005", giiSlug := "luftsig", eli := none, jurabk := "LuftSiG", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 16 G v. 22.10.2026 I Nr. 318", sourceSha256 := "bfd5582bf2f3a7cfb4cdee1732b0d3807294b9ba15ac724516d4449750afb038", einheit := "§ 18", pfad := { absatz := (some "4") }, byteSpan := (92501, 92641) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Luftsicherheitsbehörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- LuftSiG § 20 Abs. 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v187 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR007810005", giiSlug := "luftsig", eli := none, jurabk := "LuftSiG", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 16 G v. 22.10.2026 I Nr. 318", sourceSha256 := "bfd5582bf2f3a7cfb4cdee1732b0d3807294b9ba15ac724516d4449750afb038", einheit := "§ 20", pfad := { absatz := (some "1") }, byteSpan := (94532, 94936) },
    zitat := "(1) Ordnungswidrig handelt, wer entgegen § 12 Abs. 4 als an Bord befindliche Person den Anordnungen des Luftfahrzeugführers oder seiner Beauftragten nicht Folge leistet. Die Ordnungswidrigkeit kann mit einer Geldbuße bis zu fünfundzwanzigtausend Euro geahndet werden. Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Luftfahrt-Bundesamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- LuftSpZustV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v188 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR301000994", giiSlug := "luftspzustv", eli := none, jurabk := "LuftSpZustV", fassungStand := "builddate 20120625150506", sourceSha256 := "a03b79b806c0dd2686beb6159af4c365f8b81a3bea412a81aedd02e5ef4e1440", einheit := "Eingangsformel", pfad := {}, byteSpan := (964, 1551) },
    zitat := "…assung der Bekanntmachung vom 14. Januar 1981 (BGBl. I S. 61), der durch Artikel 1 Nr. 21 des Gesetzes vom 23. Juli 1992 (BGBl. I S. 1370) eingefügt worden ist, in Verbindung mit § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602) und des § 2 Abs. 2 Satz 1 des Gesetzes über das Luftfahrt-Bundesamt in der im Bundesgesetzblatt Teil III, Gliederungsnummer 96-4, veröffentlichten bereinigten …",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .sonstig }

/-- LuftVG § 63 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v189 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006810922", giiSlug := "luftvg", eli := none, jurabk := "LuftVG", fassungStand := "Neuf: Neugefasst durch Bek. v. 10.5.2007 I 698;", sourceSha256 := "3f2367ca48ec6a495d74dcf06eccc67fe871e47a98663f1039c1fff856c8c2b2", einheit := "§ 63", pfad := {}, byteSpan := (284792, 286303) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist, soweit dieses Gesetz nicht von Landesbehörden ausgeführt wird,",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- LuftVG § 63 Nr. 2 → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v190 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006810922", giiSlug := "luftvg", eli := none, jurabk := "LuftVG", fassungStand := "Neuf: Neugefasst durch Bek. v. 10.5.2007 I 698;", sourceSha256 := "3f2367ca48ec6a495d74dcf06eccc67fe871e47a98663f1039c1fff856c8c2b2", einheit := "§ 63", pfad := { nummer := (some "2") }, byteSpan := (285284, 285590) },
    zitat := "das Bundesministerium für Verkehr im Bereich der Aufgaben, die nach den §§ 31a bis 31c den dort genannten natürlichen oder juristischen Personen des privaten Rechts übertragen sind; § 36 Absatz 3 des Gesetzes über Ordnungswidrigkeiten gilt entsprechend,",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .entsprechendeAnwendung }

/-- LwErzgSchulproG § 2 Nr. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v191 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR285800016", giiSlug := "lwerzgschulprog", eli := none, jurabk := "LwErzgSchulproG", fassungStand := "Stand: Zuletzt geändert durch Art. 2 Abs. 29 G v. 20.12.2022 I 2752", sourceSha256 := "1ea8ec15984d68da9a4d1e4ad06ed25e2ae51bdd28c9d7f592eac0c9b7526d06", einheit := "§ 2", pfad := { nummer := (some "4") }, byteSpan := (5725, 5912) },
    zitat := "Zuständige Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die nach Landesrecht zuständige Behörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- MünzG 2002 § 12 Abs. 6 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v192 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR240230999", giiSlug := "m_nzg_2002", eli := none, jurabk := "MünzG 2002", fassungStand := "Stand: Zuletzt geändert durch Art. 10 G v. 22.12.2011 I 2959", sourceSha256 := "c17f78ab76e71e79ce03476e451886c6c3aefc4850806d26d006ee5d20762df1", einheit := "§ 12", pfad := { absatz := (some "6") }, byteSpan := (13614, 13745) },
    zitat := "(6) Verwaltungsbehörde im Sinne von § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Deutsche Bundesbank.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- MADG 2026 § 55 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v193 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR0070B0026", giiSlug := "madg_2026", eli := none, jurabk := "MADG 2026", fassungStand := "builddate 20261124215502", sourceSha256 := "af9dbdf4ec2dbbc340e3d9bb8e0958bd274a79eb033daa703520a60e6d9156cf", einheit := "§ 55", pfad := { absatz := (some "3") }, byteSpan := (142000, 142151) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesministerium der Verteidigung.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- MarkenG § 145 Abs. 6 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v194 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR308210994", giiSlug := "markeng", eli := none, jurabk := "MarkenG", fassungStand := "Stand: Zuletzt geändert durch Art. 2 G v. 22.10.2026 I Nr. 322", sourceSha256 := "a9445cc09c1274d63d95abf0b5c1ddb3bcfb3f90e5aabab9d3839ed4382e0f51", einheit := "§ 145", pfad := { absatz := (some "6") }, byteSpan := (323169, 323346) },
    zitat := "(6) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1 Nummer 1 das Bundesamt für Justiz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- MarktONOG § 17 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v195 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR016080976", giiSlug := "marktonog", eli := none, jurabk := "MarktONOG", fassungStand := "Neuf: Neugefasst durch Bek. v. 26.11.2008 I 2260;", sourceSha256 := "7c41385d779d6f2986d4d01635da0be5ce617e992230d405fdeecad7fc11559e", einheit := "§ 17", pfad := { absatz := (some "3") }, byteSpan := (12482, 12607) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- MBergG § 11 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v196 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR078200995", giiSlug := "mbergg", eli := none, jurabk := "MBergG", fassungStand := "Stand: Zuletzt geändert durch Art. 238 V v. 19.6.2020 I 1328", sourceSha256 := "ef1ce2d6bfb95d437285f5fe8b92e6090af524b5d32f82d0ccf8f10ad2190dcb", einheit := "§ 11", pfad := { absatz := (some "3") }, byteSpan := (21328, 21449) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Landesamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- MessEG § 60 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v197 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR272300013", giiSlug := "messeg", eli := none, jurabk := "MessEG", fassungStand := "Stand: Zuletzt geändert durch Art. 38 G v. 23.10.2024 I Nr. 323", sourceSha256 := "35b5f2b88eabe07da820daf5e1c0829143bae1f456d9c28293ed2a70cf3c9566", einheit := "§ 60", pfad := { absatz := (some "3") }, byteSpan := (165943, 166157) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1 Nummer 4 die nach § 11 Absatz 1 Satz 1 oder Satz 2 anerkennende Stelle.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- MForschG § 5 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v198 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR078500995", giiSlug := "mforschg", eli := none, jurabk := "MForschG", fassungStand := "Stand: Zuletzt geändert durch Art. 338 V v. 19.6.2020 I 1328", sourceSha256 := "202a0d2baa1acfd11f2e8d2a96a162410c6418c3f5f18c7e83c3a57deacd478c", einheit := "§ 5", pfad := { absatz := (some "3") }, byteSpan := (4969, 5126) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Seeschiffahrt und Hydrographie.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- MilchFettG § 30 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v199 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR001350951", giiSlug := "milchfettg", eli := none, jurabk := "MilchFettG", fassungStand := "Stand: Zuletzt geändert durch Art. 7 G v. 27.7.2021 I 3274", sourceSha256 := "a98d25b8d1ae8797eed2b9fae4281a79fb7a3cab57eac7d1069a162519658e76", einheit := "§ 30", pfad := { absatz := (some "4") }, byteSpan := (35406, 35644) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die vom Bundesministerium durch Rechtsverordnung bestimmte Stelle, soweit dieses Gesetz nicht von Landesbehörden ausgeführt wird.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- MiLoG § 21 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v200 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR134810014", giiSlug := "milog", eli := none, jurabk := "MiLoG", fassungStand := "Stand: Zuletzt geändert durch Art. 8 Abs. 3 G v. 12.5.2026 I Nr. 137", sourceSha256 := "f9133387b010444d85b54e6473e3f5d57aab3553cc2125422aa2da49cbde51f3", einheit := "§ 21", pfad := { absatz := (some "4") }, byteSpan := (49862, 50046) },
    zitat := "(4) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind die in § 14 genannten Behörden jeweils für ihren Geschäftsbereich.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- MinÖlDatG § 6 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v201 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR023530988", giiSlug := "min_ldatg", eli := none, jurabk := "MinÖlDatG", fassungStand := "Stand: Zuletzt geändert durch Art. 6 G v. 22.6.2026 I Nr. 191", sourceSha256 := "7428f908f2aadfabaad9dcaf08248b227cee2269bbabae9088725753b39ca78b", einheit := "§ 6", pfad := { absatz := (some "3") }, byteSpan := (13302, 13467) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Wirtschaft und Ausfuhrkontrolle (BAFA).",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- MinStG § 98 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v202 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR18D0B0023", giiSlug := "minstg", eli := none, jurabk := "MinStG", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 22.12.2025 I Nr. 353", sourceSha256 := "a6d0741b6ec7cf4ac8afc48a56878888ca4bcd01fc7acbc0eb9d68d2ceb28794", einheit := "§ 98", pfad := { absatz := (some "3") }, byteSpan := (361646, 361792) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundeszentralamt für Steuern.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- MOG § 38 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v203 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR016170972", giiSlug := "mog", eli := none, jurabk := "MOG", fassungStand := "Neuf: Neugefasst durch Bek. v. 7.11.2017 I 3746;", sourceSha256 := "8177a50363f901a4640f6e88013fbfb2e620dd0269e2558c1d1ba0c831ca2e03", einheit := "§ 38", pfad := { absatz := (some "3") }, byteSpan := (107796, 110142) },
    zitat := "(3) Verwaltungsbehörde im Sinne dieses Gesetzes und des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Hauptzollamt. Das Bundesministerium der Finanzen kann durch Rechtsverordnung, die nicht der Zustimmung des Bundesrates bedarf, die örtliche Zuständigkeit des Hauptzollam…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- MOG § 38 Abs. 3 Nr. 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v204 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR016170972", giiSlug := "mog", eli := none, jurabk := "MOG", fassungStand := "Neuf: Neugefasst durch Bek. v. 7.11.2017 I 3746;", sourceSha256 := "8177a50363f901a4640f6e88013fbfb2e620dd0269e2558c1d1ba0c831ca2e03", einheit := "§ 38", pfad := { absatz := (some "3"), nummer := (some "1") }, byteSpan := (108474, 108919) },
    zitat := "von den Ländern durchgeführt werden, kann das Bundesministerium im Einvernehmen mit dem Bundesministerium der Finanzen und dem Bundesministerium für Wirtschaft und Energie durch Rechtsverordnung mit Zustimmung des Bundesrates die zuständige oberste Landesbehörde als Verwaltungsbehörde im Sinne dieses Gesetzes und des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten bestimmen,",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- MOG § 38 Abs. 3 Nr. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v205 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR016170972", giiSlug := "mog", eli := none, jurabk := "MOG", fassungStand := "Neuf: Neugefasst durch Bek. v. 7.11.2017 I 3746;", sourceSha256 := "8177a50363f901a4640f6e88013fbfb2e620dd0269e2558c1d1ba0c831ca2e03", einheit := "§ 38", pfad := { absatz := (some "3"), nummer := (some "2") }, byteSpan := (108930, 109329) },
    zitat := "von der Bundesanstalt durchgeführt werden, kann das Bundesministerium im Einvernehmen mit dem Bundesministerium der Finanzen durch Rechtsverordnung, die nicht der Zustimmung des Bundesrates bedarf, die Bundesanstalt auch als Verwaltungsbehörde im Sinne dieses Gesetzes und des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten bestimmen,",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- MOG § 38 Abs. 3 Nr. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v206 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR016170972", giiSlug := "mog", eli := none, jurabk := "MOG", fassungStand := "Neuf: Neugefasst durch Bek. v. 7.11.2017 I 3746;", sourceSha256 := "8177a50363f901a4640f6e88013fbfb2e620dd0269e2558c1d1ba0c831ca2e03", einheit := "§ 38", pfad := { absatz := (some "3"), nummer := (some "3") }, byteSpan := (109340, 109859) },
    zitat := "von dem Bundesamt für Wirtschaft und Ausfuhrkontrolle durchgeführt werden, kann das Bundesministerium für Wirtschaft und Energie im Einvernehmen mit dem Bundesministerium und dem Bundesministerium der Finanzen durch Rechtsverordnung, die nicht der Zustimmung des Bundesrates bedarf, das Bundesamt für Wirtschaft und Ausfuhrkontrolle auch als Verwaltungsbehörde im Sinne dieses Gesetzes und des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten bestimmen.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- MontÜG § 5 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v207 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR055010004", giiSlug := "mont_g", eli := none, jurabk := "MontÜG", fassungStand := "Stand: Zuletzt geändert durch Art. 581 V v. 31.8.2015 I 1474", sourceSha256 := "40f49a3d082601273f825d65ea8f622daf972825c073410f76f8c8aadd1c844b", einheit := "§ 5", pfad := { absatz := (some "3") }, byteSpan := (7658, 7855) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist, soweit dieses Gesetz nicht von Landesbehörden ausgeführt wird, das Luftfahrt-Bundesamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- NABEG § 33 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v208 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR169010011", giiSlug := "nabeg", eli := none, jurabk := "NABEG", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 22.12.2025 I Nr. 351", sourceSha256 := "0cd6d74cd135372f0416f55d93005d8508067b3c2877e768bca847799aa49a42", einheit := "§ 33", pfad := { absatz := (some "3") }, byteSpan := (99162, 99358) },
    zitat := "(3) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind die Bundesnetzagentur und die zuständigen Planfeststellungsbehörden der Länder.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- NagProtUmsG/EUV511/2014DG § 4 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v209 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR209210015", giiSlug := "nagprotumsg_euv511_2014dg", eli := none, jurabk := "NagProtUmsG/EUV511/2014DG", fassungStand := "Stand: Geändert durch Art. 35 V v. 19.6.2020 I 1328", sourceSha256 := "f9e45c9b705d9d248879a3a714b78c33d0297b6090a55fad4532ff5ff353ef76", einheit := "§ 4", pfad := { absatz := (some "4") }, byteSpan := (9151, 9294) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Naturschutz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- NetzDG § 4 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v210 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR335210017", giiSlug := "netzdg", eli := none, jurabk := "NetzDG", fassungStand := "Stand: Zuletzt geändert durch Art. 29 G v. 6.5.2024 I Nr. 149", sourceSha256 := "db6bfc259731d230fb89cff981614893e5314cca62870598bad62c26b8cf1a58", einheit := "§ 4", pfad := { absatz := (some "4") }, byteSpan := (3815, 3953) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Justiz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- OGVermNormDV § 8 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v211 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR15B0A0024", giiSlug := "ogvermnormdv", eli := none, jurabk := "OGVermNormDV", fassungStand := "Stand: geändert durch Art. 2 V v. 21.5.2026 I Nr. 168", sourceSha256 := "356698d07678f9f1f46caae8d8d8e34ad6ac25caf81fb281c9c2b1e5a08792c8", einheit := "§ 8", pfad := { absatz := (some "3") }, byteSpan := (15587, 15785) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt, soweit sie nach § 2 Nummer 1 für die Überwachung zuständig ist.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- OstseeschutzÄndV 1 Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v212 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR295320002", giiSlug := "ostseeschutz_ndv_1", eli := none, jurabk := "OstseeschutzÄndV 1", fassungStand := "Stand: Zuletzt geändert durch Art. 6 V v. 23.1.2014 I 78", sourceSha256 := "5661515eb633e09a429939feb0a1aa46f6236cb75dc14729f1f75e53eaee35a0", einheit := "Eingangsformel", pfad := {}, byteSpan := (1132, 2312) },
    zitat := "…e auf Grund des § 9 Abs. 1 Satz 1 Nr. 2 und 4, Abs. 2 Satz 1 Nr. 1 des Seeaufgabengesetzes in der Fassung der Bekanntmachung vom 26. Juli 2002 (BGBl. I S. 2876) und auf Grund des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602), der zuletzt durch Artikel 1 des Gesetzes vom 26. Januar 1998 (BGBl. I S. 156) geändert worden ist, das Bundesministerium für Verkehr, Bau- und Wohnungswesen:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .rechtsgrund }

/-- OWiG 1968 Inhaltsübersicht → § 36 owig_1968 -/
def v213 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR004810968", giiSlug := "owig_1968", eli := none, jurabk := "OWiG 1968", fassungStand := "Neuf: Neugefasst durch Bek. v. 19.2.1987 I 602;", sourceSha256 := "35ff3c067e04e0eb6adeb7d468b60faf31ffed7d6ecbf9634b757e529ce5a6cc", einheit := "Inhaltsübersicht", pfad := {}, byteSpan := (1832, 82833) },
    zitat := "…nitt Zuständigkeit zur Verfolgung und Ahndung von Ordnungswidrigkeiten Verfolgung und Ahndung durch die Verwaltungsbehörde § 35 Sachliche Zuständigkeit der Verwaltungsbehörde § 36 Örtliche Zuständigkeit der Verwaltungsbehörde § 37 Zusammenhängende Ordnungswidrigkeiten § 38 Mehrfache Zuständigkeit § 39 Verfolgung durch die Staatsanwaltschaft § 40 Ab…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := {},
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .sonstig }

/-- OWiG 1968 § 39 Abs. 1 → § 36 owig_1968 -/
def v214 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR004810968", giiSlug := "owig_1968", eli := none, jurabk := "OWiG 1968", fassungStand := "Neuf: Neugefasst durch Bek. v. 19.2.1987 I 602;", sourceSha256 := "35ff3c067e04e0eb6adeb7d468b60faf31ffed7d6ecbf9634b757e529ce5a6cc", einheit := "§ 39", pfad := { absatz := (some "1") }, byteSpan := (135392, 135849) },
    zitat := "(1) Sind nach den §§ 36 bis 38 mehrere Verwaltungsbehörden zuständig, so gebührt der Vorzug der Verwaltungsbehörde, die wegen der Tat den Betroffenen zuerst vernommen hat, ihn durch die Polizei zuerst hat vernehmen lassen oder der die Akten von der Polizei nach der Vernehmung des Betroffenen zuerst übersandt worden sind. Diese Verwaltungsbehörde kann in den Fällen des § 38 das Verfahren wegen der zusammenhängenden Tat wieder abtrennen.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := {},
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .sonstig }

/-- OWiG 1968 § 131 Abs. 1 → § 36 Abs. 1 Nr. 1 owig_1968 -/
def v215 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR004810968", giiSlug := "owig_1968", eli := none, jurabk := "OWiG 1968", fassungStand := "Neuf: Neugefasst durch Bek. v. 19.2.1987 I 602;", sourceSha256 := "35ff3c067e04e0eb6adeb7d468b60faf31ffed7d6ecbf9634b757e529ce5a6cc", einheit := "§ 131", pfad := { absatz := (some "1") }, byteSpan := (287351, 289217) },
    zitat := "(1) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 ist Satz 1 Nr. 4 Buchstaben a und c gilt auch bei Ordnungswidrigkeiten, die sich auf entsprechende Wertpapiere oder Wertzeichen eines fremden Währungsgebietes beziehen. In den Fällen des Satzes 1 Nr. 3 und 4 Buchstabe c gilt § 36 Abs. 3 entsprechend.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- OWiG 1968 § 131 Abs. 1 → § 36 Abs. 3 owig_1968 -/
def v216 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR004810968", giiSlug := "owig_1968", eli := none, jurabk := "OWiG 1968", fassungStand := "Neuf: Neugefasst durch Bek. v. 19.2.1987 I 602;", sourceSha256 := "35ff3c067e04e0eb6adeb7d468b60faf31ffed7d6ecbf9634b757e529ce5a6cc", einheit := "§ 131", pfad := { absatz := (some "1") }, byteSpan := (287351, 289217) },
    zitat := "(1) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 ist Satz 1 Nr. 4 Buchstaben a und c gilt auch bei Ordnungswidrigkeiten, die sich auf entsprechende Wertpapiere oder Wertzeichen eines fremden Währungsgebietes beziehen. In den Fällen des Satzes 1 Nr. 3 und 4 Buchstabe c gilt § 36 Abs. 3 entsprechend.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .sonstig }

/-- PaßG 1986 § 26 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v217 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR105370986", giiSlug := "pa_g_1986", eli := none, jurabk := "PaßG 1986", fassungStand := "Neuf: Neugefasst durch Bek. v. 30.10.2023 I Nr. 291", sourceSha256 := "938664b2295ea549470a3227d88b95f1de28c85ecf4fac4ecaf79928d67e8c74", einheit := "§ 26", pfad := {}, byteSpan := (68900, 69698) },
    zitat := "Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- PartG § 31e Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v218 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR007730967", giiSlug := "partg", eli := none, jurabk := "PartG", fassungStand := "Neuf: Neugefasst durch Bek. v. 31.1.1994 I 149;", sourceSha256 := "0edcb7901b0d8d389193f4739465a9b1f605efe5d6f6f93026fb1fcb1e18d326", einheit := "§ 31e", pfad := { absatz := (some "3") }, byteSpan := (85687, 85824) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist der Bundestagspräsident.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- PatAnwO § 69a Abs. 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v219 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR005570966", giiSlug := "patanwo", eli := none, jurabk := "PatAnwO", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 3 G v. 29.6.2026 I Nr. 197", sourceSha256 := "e2305c1c9c0c4f39178ece0f68ee3921a30a7e525cd1b02c0fa920e16f1c18d6", einheit := "§ 69a", pfad := { absatz := (some "1") }, byteSpan := (204327, 204634) },
    zitat := "(1) Die Patentanwaltskammer ist im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten Verwaltungsbehörde für Ordnungswidrigkeiten nach § 6 der Dienstleistungs-Informationspflichten-Verordnung und nach § 56 des Geldwäschegesetzes, die durch ihre Mitglieder begangen werden.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- PAuswG § 33 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v220 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR134610009", giiSlug := "pauswg", eli := none, jurabk := "PAuswG", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 16.7.2026 I Nr. 213", sourceSha256 := "45fa0cad46acd845a7553d90dc86a9edf7bea352929376e0f6e51b66b8bdc507", einheit := "§ 33", pfad := {}, byteSpan := (107543, 108242) },
    zitat := "Verwaltungsbehörden im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten sind, soweit dieses Gesetz von Bundesbehörden ausgeführt wird,",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- PBefG § 61 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v221 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR002410961", giiSlug := "pbefg", eli := none, jurabk := "PBefG", fassungStand := "Neuf: Neugefasst durch Bek. v. 8.8.1990 I 1690;", sourceSha256 := "636db1c2f81182fcb2b08ef55e5891b6c761dd021b7f1bd2f06d3841fef75a71", einheit := "§ 61", pfad := { absatz := (some "3") }, byteSpan := (181988, 182450) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Genehmigungsbehörde oder die von der Landesregierung bestimmte Behörde. Die Landesregierung kann die Ermächtigung auf die zuständige oberste Landesbehörde übertragen. In den Fällen des § 52 Abs. 3 Satz 2 ist Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten das Bundesamt für Logistik und Mobilität.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- PBOWiZV § 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v222 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR0E50A0023", giiSlug := "pbowizv", eli := none, jurabk := "PBOWiZV", fassungStand := "builddate 20230901213506", sourceSha256 := "60d537a8ef819f3437f10359f35e73708179f1d7c5b89a4fff7c7800ea4f8e50", einheit := "§ 1", pfad := {}, byteSpan := (1810, 2282) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist sowohl in den Fällen des § 43 Absatz 4 Nummer 3 des Strompreisbremsegesetzes vom 20. Dezember 2022 (BGBl. I S. 2512) in der jeweils geltenden Fassung als auch in den Fällen des § 38 Absatz 4 des Erdgas-Wärme-Preisbremsengesetzes vom 20. Dezember 2022 (BGBl. I S. 2560, 2894) in der jeweils geltenden Fassung das Bundesamt für Wirtschaft und Ausfuhrkontrolle.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- PfandBG § 40 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v223 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR137310005", giiSlug := "pfandbg", eli := none, jurabk := "PfandBG", fassungStand := "Stand: Zuletzt geändert durch Art. 23 G v. 25.3.2026 I Nr. 81", sourceSha256 := "0f622b5945a3c8933ef28fcf3e6ed63fd6dcdb2456681ee88146c8f0a8d2bb74", einheit := "§ 40", pfad := {}, byteSpan := (181465, 181621) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt für Finanzdienstleistungsaufsicht.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- PflSchG 2012 § 68 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v224 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR014810012", giiSlug := "pflschg_2012", eli := none, jurabk := "PflSchG 2012", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 22.12.2025 I Nr. 350", sourceSha256 := "d6c908bf44af2aa904c218f0bf44160a718f34ae03e4f643d34914a2d8d61808", einheit := "§ 68", pfad := { absatz := (some "5") }, byteSpan := (207421, 207679) },
    zitat := "(5) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1 Nummer 31 bis 35 und 39 und des Absatzes 2 Nummer 2 das Bundesamt für Verbraucherschutz und Lebensmittelsicherheit.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- PostG 2024 § 111 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v225 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR0EC0B0024", giiSlug := "postg_2024", eli := none, jurabk := "PostG 2024", fassungStand := "builddate 20260506175311", sourceSha256 := "17366409cd1d7caee2d7992244b0134f2c5632d86aace313fa9a53e258f2568e", einheit := "§ 111", pfad := { absatz := (some "5") }, byteSpan := (256365, 256499) },
    zitat := "(5) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesnetzagentur.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- PStTG § 25 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v226 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR273010022", giiSlug := "psttg", eli := none, jurabk := "PStTG", fassungStand := "Stand: Zuletzt geändert durch Art. 5 G v. 22.12.2025 I Nr. 352", sourceSha256 := "303609e5ba009c30453c614083f00c51cdcabdc6e03e1865a572fbe16f411ee6", einheit := "§ 25", pfad := { absatz := (some "3") }, byteSpan := (80932, 81078) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundeszentralamt für Steuern.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- PublG § 20 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v227 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR011890969", giiSlug := "publg", eli := none, jurabk := "PublG", fassungStand := "Stand: Zuletzt geändert durch Art. 59 G v. 10.8.2021 I 3436", sourceSha256 := "fe2485fe7430aa9c33eef976d9f277231e819de054976dbe0eda9dd0e5ceca4a", einheit := "§ 20", pfad := { absatz := (some "4") }, byteSpan := (53883, 54827) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- RDG § 20 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v228 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR284010007", giiSlug := "rdg", eli := none, jurabk := "RDG", fassungStand := "Stand: Zuletzt geändert durch Art. 2 G v. 10.3.2023 I Nr. 64", sourceSha256 := "8436474ae337ee9752a83bedfcb3eadfe5642754a1d20e213f406e0643de4831", einheit := "§ 20", pfad := { absatz := (some "4") }, byteSpan := (75709, 75847) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Justiz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- RobErhÜbkG Art. 4 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v229 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR200900987", giiSlug := "roberh_bkg", eli := none, jurabk := "RobErhÜbkG", fassungStand := "Stand: Zuletzt geändert durch Art. 287 V v. 19.6.2020 I 1328", sourceSha256 := "3e214c3a9d29456a1a74717b7856c90482eaa2823b74be6f3be954291805e37d", einheit := "Art. 4", pfad := { absatz := (some "3") }, byteSpan := (4095, 4216) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SaatVerkG 1985 § 60 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v230 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR016330985", giiSlug := "saatverkg_1985", eli := none, jurabk := "SaatVerkG 1985", fassungStand := "Neuf: Neugefasst durch Bek. v. 16.7.2004 I 1673;", sourceSha256 := "088a476c59ac6b573d417febcee0e0a294c1ff64f3d7ab202b7df65b34eac7da", einheit := "§ 60", pfad := { absatz := (some "4") }, byteSpan := (165158, 166823) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SAFleischWiG § 7 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v231 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR257200017", giiSlug := "safleischwig", eli := none, jurabk := "SAFleischWiG", fassungStand := "Stand: Zuletzt geändert durch Art. 9 G v. 22.12.2025 I Nr. 369", sourceSha256 := "12eef2c963ffb92b7a44dfb86f0c73f7bd16de93cc4efb988e3629e07245fc29", einheit := "§ 7", pfad := { absatz := (some "4") }, byteSpan := (15114, 15568) },
    zitat := "(4) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SAG § 173 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v232 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR209110014", giiSlug := "sag", eli := none, jurabk := "SAG", fassungStand := "Stand: Zuletzt geändert durch Art. 5 G v. 25.9.2026 I Nr. 275", sourceSha256 := "3e4081ec763e9d6fefbd9fa477318eb92c5ff583f29d49313e002bbab7d41fc7", einheit := "§ 173", pfad := {}, byteSpan := (689769, 690034) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des § 172 Absatz 1 Nummer 1 bis 4 und 8 sowie des § 172a Absatz 1 Nummer 1 bis 3 die Aufsichtsbehörde, im Übrigen die Abwicklungsbehörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SanktDG § 17 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v233 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR260610022", giiSlug := "sanktdg", eli := none, jurabk := "SanktDG", fassungStand := "builddate 20230106214025", sourceSha256 := "424fd933864b52bf6140b319e6aec9f3311aa0f8dedf87ea2d73f6ffa8b4f2a8", einheit := "§ 17", pfad := { absatz := (some "3") }, byteSpan := (71984, 72141) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Zentralstelle für Sanktionsdurchsetzung.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SchBerG § 27 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v234 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR008990956", giiSlug := "schberg", eli := none, jurabk := "SchBerG", fassungStand := "Stand: Zuletzt geändert durch Art. 11 G v. 13.5.2015 I 706", sourceSha256 := "c2b0fb89678d73b12130735f2d45199b7d11ff25455402bfde2b7b6fcb98b833", einheit := "§ 27", pfad := { absatz := (some "4") }, byteSpan := (25663, 25796) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Schutzbereichbehörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SchBFrdFlaggV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v235 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR011630981", giiSlug := "schbfrdflaggv", eli := none, jurabk := "SchBFrdFlaggV", fassungStand := "Stand: Zuletzt geändert durch Art. 557 V v. 31.8.2015 I 1474", sourceSha256 := "c977c54a500f2f5420c7c6a95a3e387bfa7a82dfdca15fbc1288f20e6843884e", einheit := "Eingangsformel", pfad := {}, byteSpan := (1055, 1650) },
    zitat := "…eänderten § 12 Abs. 2 des Gesetzes über die Aufgaben des Bundes auf dem Gebiet der Seeschiffahrt in der Fassung der Bekanntmachung vom 30. Juni 1977 (BGBl. I S. 1314) sowie des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 2. Januar 1975 (BGBl. I S. 80, 520) wird, hinsichtlich des § 8 im Einvernehmen mit dem Bundesminister der Finanzen, verordnet:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 2. Januar 1975"), funktion := .sonstig }

/-- SchlärmschG 2024 § 8 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v236 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR12D0A0024", giiSlug := "schl_rmschg_2024", eli := none, jurabk := "SchlärmschG 2024", fassungStand := "builddate 20260506175422", sourceSha256 := "dd8e84b7dd4c62f6d7329f43618b563a201f43448ff64bc75f58c560fb0832a1", einheit := "§ 8", pfad := { absatz := (some "4") }, byteSpan := (11113, 11385) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist für Schienenwege der Eisenbahnen des Bundes sowie der Eisenbahnen im übergeordneten Netz, die einer Sicherheitsgenehmigung bedürfen, das Eisenbahn-Bundesamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SchwarzArbG 2004 § 12 Abs. 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v237 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR184210004", giiSlug := "schwarzarbg_2004", eli := none, jurabk := "SchwarzArbG 2004", fassungStand := "Stand: Zuletzt geändert durch Art. 8 Abs. 1 G v. 12.5.2026 I Nr. 137", sourceSha256 := "addb0592d0064a215080a56db35702617152b4f5da7054d02bb3698d49fecc4a", einheit := "§ 12", pfad := { absatz := (some "1") }, byteSpan := (81005, 81762) },
    zitat := "(1) Verwaltungsbehörden im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten sind",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SeeAnlG § 17 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v238 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR234800016", giiSlug := "seeanlg", eli := none, jurabk := "SeeAnlG", fassungStand := "Stand: Zuletzt geändert durch Art. 14a G v. 22.12.2023 I Nr. 405", sourceSha256 := "1116f7310bc94d801f8650d07e11dffc8269ef926b89c69aec87bc7c93ba7c76", einheit := "§ 17", pfad := { absatz := (some "3") }, byteSpan := (30356, 30518) },
    zitat := "(3) Verwaltungsbehörde im Sinn des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Seeschifffahrt und Hydrographie.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- SeeArbG § 145 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v239 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR086810013", giiSlug := "seearbg", eli := none, jurabk := "SeeArbG", fassungStand := "Stand: Zuletzt geändert Art. 3 G v. 14.3.2023 I Nr. 73", sourceSha256 := "90b295666fe93eae25e832a0c7e7684966a34ac035e22bef65a536d5dcb77543", einheit := "§ 145", pfad := { absatz := (some "4") }, byteSpan := (332362, 332499) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Berufsgenossenschaft.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SeeFSichV 1993 Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v240 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR141700993", giiSlug := "seefsichv_1993", eli := none, jurabk := "SeeFSichV 1993", fassungStand := "Stand: Zuletzt geändert durch Art. 5 V v. 25.3.2025 I Nr. 100", sourceSha256 := "f186fbead01fab3ec08b24d027492d237fe7c8dd36cba579bf9ff806d9da2cc5", einheit := "Eingangsformel", pfad := {}, byteSpan := (1028, 1417) },
    zitat := "Auf Grund des § 9 Abs. 1 Satz 1 Nr. 2 und 6 und Abs. 3 des Seeaufgabengesetzes in der Fassung der Bekanntmachung vom 21. Januar 1987 (BGBl. I S. 541) und des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602) verordnet das Bundesministerium für Verkehr im Einvernehmen mit dem Bundesministerium der Justiz:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .sonstig }

/-- SeeStrOV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v241 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR008130977", giiSlug := "seestrov", eli := none, jurabk := "SeeStrOV", fassungStand := "Stand: Zuletzt geändert durch Art. 1 V v. 7.12.2021 I 5188", sourceSha256 := "acf44ccb24b184c2a28241b6e89ff87d56dd23fb70f4f0f7ac3c8425e22a6858", einheit := "Eingangsformel", pfad := {}, byteSpan := (1105, 1546) },
    zitat := "Auf Grund des § 9 Abs. 1 Satz 1 Nr. 1, 2 und 4 des Gesetzes über die Aufgaben des Bundes auf dem Gebiet der Seeschiffahrt vom 24. Mai 1965 (BGBl. II S. 833), geändert durch Artikel 2 des Gesetzes zu dem Übereinkommen vom 20. Oktober 1972 über die Internationalen Regeln zur Verhütung von Zusammenstößen auf See vom 29. Juni 1976 (BGBl. II S. 1017), und des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten, wird verordnet:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- SeeVersNachwG § 12 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v242 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR147400013", giiSlug := "seeversnachwg", eli := none, jurabk := "SeeVersNachwG", fassungStand := "Stand: Zuletzt geändert durch Art. 34 G v. 20.11.2019 I 1626", sourceSha256 := "84a0e7b597e261e530e083f0c4ab7386e3eeb7bf5f263d3ba75d3636f13735fa", einheit := "§ 12", pfad := { absatz := (some "3") }, byteSpan := (24663, 25074) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SG § 86 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v243 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR001140956", giiSlug := "sg", eli := none, jurabk := "SG", fassungStand := "Neuf: Neugefasst durch Bek. v. 30.5.2005 I 1482;", sourceSha256 := "756c1a50bd1021b51f5e3e072ed724a05ae7df8f5a909fd8142fc7330d885341", einheit := "§ 86", pfad := { absatz := (some "3") }, byteSpan := (253064, 253205) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Karrierecenter der Bundeswehr.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SGB 11 § 121 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v244 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR101500994", giiSlug := "sgb_11", eli := none, jurabk := "SGB 11", fassungStand := "Stand: Zuletzt geändert durch Art. 2c G v. 24.7.2026 I Nr. 228", sourceSha256 := "3ea35ac49ff03b68a865d16303a7a95995f5e3ade770873f17e9d43496108965", einheit := "§ 121", pfad := { absatz := (some "3") }, byteSpan := (789015, 789271) },
    zitat := "(3) Für die von privaten Versicherungsunternehmen begangenen Ordnungswidrigkeiten nach Absatz 1 Nummer 2 und 7 ist das Bundesamt für Soziale Sicherung die Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SGB 11 § 121 Abs. 4 → § 36 Abs. 1 Nr. 2 Buchst. a Gesetzes über Ordnungswidrigkeiten -/
def v245 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR101500994", giiSlug := "sgb_11", eli := none, jurabk := "SGB 11", fassungStand := "Stand: Zuletzt geändert durch Art. 2c G v. 24.7.2026 I Nr. 228", sourceSha256 := "3ea35ac49ff03b68a865d16303a7a95995f5e3ade770873f17e9d43496108965", einheit := "§ 121", pfad := { absatz := (some "4") }, byteSpan := (789271, 790064) },
    zitat := "(4) Die für die Verfolgung und Ahndung der Ordnungswidrigkeiten nach Absatz 1 Nummer 1 und 6 zuständige Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 2 Buchstabe a oder Absatz 2 des Gesetzes über Ordnungswidrigkeiten kann die zur Ermittlung des Sachverhalts erforderlichen Auskünfte, auch elektronisch und als elektronisches Dokument, bei den nach § 51 Absatz 1 Satz 1 und 2 und Absatz 2 Meldep…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "2"), buchstabe := (some "a") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SGB 11 § 121 Abs. 4 → § 36 Abs. 2 Gesetzes über Ordnungswidrigkeiten -/
def v246 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR101500994", giiSlug := "sgb_11", eli := none, jurabk := "SGB 11", fassungStand := "Stand: Zuletzt geändert durch Art. 2c G v. 24.7.2026 I Nr. 228", sourceSha256 := "3ea35ac49ff03b68a865d16303a7a95995f5e3ade770873f17e9d43496108965", einheit := "§ 121", pfad := { absatz := (some "4") }, byteSpan := (789271, 790064) },
    zitat := "(4) Die für die Verfolgung und Ahndung der Ordnungswidrigkeiten nach Absatz 1 Nummer 1 und 6 zuständige Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 2 Buchstabe a oder Absatz 2 des Gesetzes über Ordnungswidrigkeiten kann die zur Ermittlung des Sachverhalts erforderlichen Auskünfte, auch elektronisch und als elektronisches Dokument, bei den nach § 51 Absatz 1 Satz 1 und 2 und Absatz 2 Meldep…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "2") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SGB 2 § 64 Abs. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v247 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR295500003", giiSlug := "sgb_2", eli := none, jurabk := "SGB 2", fassungStand := "Neuf: Neugefasst durch Bek. v. 13.5.2011 I 850, 2094;", sourceSha256 := "cc8dcb90d60d89dd389233629d8051d5fff537907a69e2bbfb6257bda0f3d3df", einheit := "§ 64", pfad := { absatz := (some "2") }, byteSpan := (345801, 346526) },
    zitat := "(2) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind in den Fällen",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SGB 3 § 405 Abs. 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v248 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR059500997", giiSlug := "sgb_3", eli := none, jurabk := "SGB 3", fassungStand := "Stand: Zuletzt geändert durch Art. 1a G v. 24.7.2026 I Nr. 228", sourceSha256 := "d2b9c815c462ea1ef24326b859d502a39e916b0f76fe6072a680720c68043a1a", einheit := "§ 405", pfad := { absatz := (some "1") }, byteSpan := (712833, 713462) },
    zitat := "(1) Verwaltungsbehörden im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten sind in den Fällen",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SGB 4 § 112 Abs. 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v249 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR138450976", giiSlug := "sgb_4", eli := none, jurabk := "SGB 4", fassungStand := "Neuf: Neugefasst durch Bek. v. 12.11.2009 I 3710, 3973; 2011 I 363;", sourceSha256 := "ec8703c7a8601dc8a2597ee35d7d024b4466848cb83d43ac1f8a137c21b13793", einheit := "§ 112", pfad := { absatz := (some "1") }, byteSpan := (530809, 532901) },
    zitat := "(1) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SGB 5 § 397 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v250 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR024820988", giiSlug := "sgb_5", eli := none, jurabk := "SGB 5", fassungStand := "Stand: Zuletzt geändert durch Art. 2 G v. 6.10.2026 I Nr. 289", sourceSha256 := "2da7d2cf13a87b0b904e857002087c033df39b41fa0d02a3a8cbbc727ab3256f", einheit := "§ 397", pfad := { absatz := (some "4") }, byteSpan := (2845360, 2845560) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 2a das Bundesamt für Sicherheit in der Informationstechnik.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SGB 7 § 210 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v251 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR125410996", giiSlug := "sgb_7", eli := none, jurabk := "SGB 7", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 12.5.2026 I Nr. 140", sourceSha256 := "0656d61d79193d264be5ca420d8847cca07055065c125c207118b6e1a790405f", einheit := "§ 210", pfad := {}, byteSpan := (533237, 533371) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist der Unfallversicherungsträger.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SGB 9 2018 § 238 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v252 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR323410016", giiSlug := "sgb_9_2018", eli := none, jurabk := "SGB 9 2018", fassungStand := "Stand: Zuletzt geändert durch Art. 2b G v. 24.7.2026 I Nr. 228", sourceSha256 := "b5bf63f00ed8d1865377c70672924259b553cd88024c91267634f102ae83a427", einheit := "§ 238", pfad := { absatz := (some "3") }, byteSpan := (564028, 564170) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesagentur für Arbeit.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SortSchG 1985 § 40 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v253 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR021700985", giiSlug := "sortschg_1985", eli := none, jurabk := "SortSchG 1985", fassungStand := "Neuf: Neugefasst durch Bek. v. 19.12.1997 I 3164;", sourceSha256 := "5dd9c8385d5a002c194698dbaebada4cbf0123904e97634a241afcd6cebaf2f4", einheit := "§ 40", pfad := { absatz := (some "4") }, byteSpan := (76554, 76681) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundessortenamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SprengG 1976 § 41 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v254 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR027370976", giiSlug := "sprengg_1976", eli := none, jurabk := "SprengG 1976", fassungStand := "Neuf: Neugefasst durch Bek. v. 10.9.2002 I 3518", sourceSha256 := "90fdf22bba8e64f4bc64a442f121de1ec354279813f30932a7a59b0e1559cf63", einheit := "§ 41", pfad := { absatz := (some "3") }, byteSpan := (211746, 212176) },
    zitat := "(3) Wird eine Zuwiderhandlung nach Absatz 1 Nummer 5a oder Nummer 12 von einem Unternehmen begangen, das im Geltungsbereich des Gesetzes weder seinen Sitz noch eine geschäftliche Niederlassung hat, und hat auch der Betroffene im Geltungsbereich des Gesetzes keinen Wohnsitz, so ist Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten das Bundesamt für Logistik und Mobilität.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- StBerG § 76 Abs. 8 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v255 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR013010961", giiSlug := "stberg", eli := none, jurabk := "StBerG", fassungStand := "Neuf: Neugefasst durch Bek. v. 4.11.1975 I 2735;", sourceSha256 := "90fca87d08696e54c5b5b39f6dc961b890220f051ace6f66d314d3c91e266d37", einheit := "§ 76", pfad := { absatz := (some "8") }, byteSpan := (255684, 255991) },
    zitat := "(8) Die Steuerberaterkammer ist im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten Verwaltungsbehörde für Ordnungswidrigkeiten nach § 6 der Dienstleistungs-Informationspflichten-Verordnung und nach § 56 des Geldwäschegesetzes, die durch ihre Mitglieder begangen werden.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- StBerG § 160 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v256 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR013010961", giiSlug := "stberg", eli := none, jurabk := "StBerG", fassungStand := "Neuf: Neugefasst durch Bek. v. 4.11.1975 I 2735;", sourceSha256 := "90fca87d08696e54c5b5b39f6dc961b890220f051ace6f66d314d3c91e266d37", einheit := "§ 160", pfad := { absatz := (some "3") }, byteSpan := (424683, 424809) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Finanzamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SteinkohleFinG § 7 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v257 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR308600007", giiSlug := "steinkohlefing", eli := none, jurabk := "SteinkohleFinG", fassungStand := "Stand: Zuletzt geändert durch Art. 306 V v. 31.8.2015 I 1474", sourceSha256 := "2134e8377014c60c44f4edbf96c735b11075c7b3ac35c27bcb9c85aa96ee1ab0", einheit := "§ 7", pfad := { absatz := (some "3") }, byteSpan := (13085, 13206) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- StrlSchG § 194 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v258 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR196610017", giiSlug := "strlschg", eli := none, jurabk := "StrlSchG", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 4 G v. 22.10.2026 I Nr. 318", sourceSha256 := "7c27afbf3ccd95aade3ad42f5127da90a7a17d94522e147bcb6a61bda0f4e99c", einheit := "§ 194", pfad := { absatz := (some "3") }, byteSpan := (592705, 593853) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- StromPBG § 43 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v259 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR251210022", giiSlug := "strompbg", eli := none, jurabk := "StromPBG", fassungStand := "Stand: Zuletzt geändert durch Art. 19 G v. 18.12.2025 I Nr. 347", sourceSha256 := "1ced17e3e891451bf25b5e3baa2a91853f84f01f94072df9f908d6b026d65cae", einheit := "§ 43", pfad := { absatz := (some "4") }, byteSpan := (213381, 214006) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- StromPBG § 48 Abs. 1 Nr. 1a → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v260 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR251210022", giiSlug := "strompbg", eli := none, jurabk := "StromPBG", fassungStand := "Stand: Zuletzt geändert durch Art. 19 G v. 18.12.2025 I Nr. 347", sourceSha256 := "1ced17e3e891451bf25b5e3baa2a91853f84f01f94072df9f908d6b026d65cae", einheit := "§ 48", pfad := { absatz := (some "1"), nummer := (some "1a") }, byteSpan := (225493, 225828) },
    zitat := "eine Bundesbehörde zu bestimmen, die anstelle der Prüfbehörde in den Fällen des § 43 Absatz 4 Nummer 3 dieses Gesetzes oder des § 38 Absatz 4 des Erdgas-Wärme-Preisbremsengesetzes Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten wird,",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- StromStG § 14 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v261 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR037810999", giiSlug := "stromstg", eli := none, jurabk := "StromStG", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 22.12.2025 I Nr. 340", sourceSha256 := "c8916e93f536b77ec81c81960c2ed79e586948f8cc1fcc68e6b736ea83847ea4", einheit := "§ 14", pfad := { absatz := (some "3") }, byteSpan := (62702, 62830) },
    zitat := "(3) Verwaltungsbehörde im Sinn des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Hauptzollamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- StUG § 45 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v262 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR022720991", giiSlug := "stug", eli := none, jurabk := "StUG", fassungStand := "Neuf: Neugefasst durch Bek. v. 6.9.2021 I 4129;", sourceSha256 := "ead66daf95ed3e000ca1f4fed5e1ccebf25b242b7557b48d64136e8837058e03", einheit := "§ 45", pfad := { absatz := (some "3") }, byteSpan := (110124, 110254) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesarchiv.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- StVG § 26 Abs. 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v263 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR004370909", giiSlug := "stvg", eli := none, jurabk := "StVG", fassungStand := "Neuf: Neugefasst durch Bek. v. 5.3.2003 I 310, 919;", sourceSha256 := "9a48cadb30ae28793d7f0658422bedaeba03788517a90807d23977439c51e7c2", einheit := "§ 26", pfad := { absatz := (some "1") }, byteSpan := (199159, 199580) },
    zitat := "(1) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des § 23 Absatz 1, § 24 Absatz 1, § 24a Absatz 1 bis 2a und § 24c Absatz 1 die Behörde oder Dienststelle der Polizei, die von der Landesregierung durch Rechtsverordnung näher bestimmt wird. Die Landesregierung kann die Ermächtigung auf die zuständige oberste Landesbehörde übertragen.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- StVG § 26 Abs. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v264 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR004370909", giiSlug := "stvg", eli := none, jurabk := "StVG", fassungStand := "Neuf: Neugefasst durch Bek. v. 5.3.2003 I 310, 919;", sourceSha256 := "9a48cadb30ae28793d7f0658422bedaeba03788517a90807d23977439c51e7c2", einheit := "§ 26", pfad := { absatz := (some "2") }, byteSpan := (199580, 200024) },
    zitat := "(2) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Kraftfahrt-Bundesamt",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SUG § 39 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v265 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR181700002", giiSlug := "sug", eli := none, jurabk := "SUG", fassungStand := "Neuf: Neugefasst durch Bek. v. 1.3.2012 I 390;", sourceSha256 := "ee9c9a950c7f2c5bc7ed47ca50aa4ff06958c551c1f2fb2dc9874e9c6684f8b7", einheit := "§ 39", pfad := { absatz := (some "3") }, byteSpan := (84006, 84170) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Generaldirektion Wasserstraßen und Schifffahrt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- SVG 2025 § 107 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v266 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR395800021", giiSlug := "svg_2025", eli := none, jurabk := "SVG 2025", fassungStand := "Stand: Zuletzt geändert durch Art. 7 G v. 22.12.2025 I Nr. 370", sourceSha256 := "4d688ffca656717cb83c6cc558258c95883b058d228239839932544681cbd650", einheit := "§ 107", pfad := { absatz := (some "3") }, byteSpan := (319762, 319908) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Karrierecenter der Bundeswehr.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- TabStG 2009 § 37 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v267 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR187010009", giiSlug := "tabstg_2009", eli := none, jurabk := "TabStG 2009", fassungStand := "Stand: Zuletzt geändert durch Art. 4 G v. 20.11.2026 I Nr. 354", sourceSha256 := "35c7ddd9c67e9e9677511eabe4dddd9d0c525883f85fe591277b32984870abf5", einheit := "§ 37", pfad := { absatz := (some "4") }, byteSpan := (134585, 134713) },
    zitat := "(4) Verwaltungsbehörde im Sinn des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Hauptzollamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- TerrOIBG § 6 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v268 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR118210022", giiSlug := "terroibg", eli := none, jurabk := "TerrOIBG", fassungStand := "builddate 20260324220016", sourceSha256 := "c6385eb0f8ae6205edbe5ec2aa468677423332652ff42b94a1c4d19ef50993bf", einheit := "§ 6", pfad := { absatz := (some "5") }, byteSpan := (13435, 13569) },
    zitat := "(5) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesnetzagentur.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- TFG § 32 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v269 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR175200998", giiSlug := "tfg", eli := none, jurabk := "TFG", fassungStand := "Neuf: Neugefasst durch Bek. v. 28.8.2007 I 2169;", sourceSha256 := "d6531ea40cda60047fb6db2da81cd89e971d9fefa0472fe6b26cdb316573067c", einheit := "§ 32", pfad := { absatz := (some "4") }, byteSpan := (69128, 69305) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 2 Nummer 4 das Paul-Ehrlich-Institut.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- TierHaltKennzG § 38 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v270 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR0DC0A0023", giiSlug := "tierhaltkennzg", eli := none, jurabk := "TierHaltKennzG", fassungStand := "Stand: Zuletzt geändert durch Art. 1 G v. 4.2.2026 I Nr. 34", sourceSha256 := "52bad180e910cffeaa8726c37ca76d8655e49cddb48a3f56391536f73fcca6a4", einheit := "§ 38", pfad := { absatz := (some "3") }, byteSpan := (95873, 96171) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1 Nummer 2 bis 5 und 9 die Bundesanstalt für Landwirtschaft und Ernährung, soweit sie für die Durchführung der dort genannten Vorschriften zuständig ist.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- TKG 2021 § 228 Abs. 10 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v271 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR185810021", giiSlug := "tkg_2021", eli := none, jurabk := "TKG 2021", fassungStand := "Stand: Zuletzt geändert durch Art. 2 G v. 20.11.2026 I Nr. 355", sourceSha256 := "e21dfcc5949669f874194afcac58b7fca7d561105395ae415a746130a47cb7f8", einheit := "§ 228", pfad := { absatz := (some "10") }, byteSpan := (758680, 758815) },
    zitat := "(10) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesnetzagentur.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- TPG § 20 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v272 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR263100997", giiSlug := "tpg", eli := none, jurabk := "TPG", fassungStand := "Neuf: Neugefasst durch Bek. v. 4.9.2007 I 2206;", sourceSha256 := "47230e2b43c3ee3b6ba11ce8e04897b17c2ce02d053d0534392baba86892d575", einheit := "§ 20", pfad := { absatz := (some "3") }, byteSpan := (209829, 210007) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1 Nummer 3a das Paul-Ehrlich-Institut.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- TrZollG § 26 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v273 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR109010009", giiSlug := "trzollg", eli := none, jurabk := "TrZollG", fassungStand := "Stand: Zuletzt geändert durch Art. 4 G v. 22.12.2025 I Nr. 341", sourceSha256 := "9dfda7150217b3ae50aa51ff5ad395273cdc70047ffce0471c4e6285b3fbe14c", einheit := "§ 26", pfad := { absatz := (some "5") }, byteSpan := (65330, 65459) },
    zitat := "(5) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Hauptzollamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- TTDSG § 28 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v274 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR198210021", giiSlug := "ttdsg", eli := none, jurabk := "TTDSG", fassungStand := "Stand: Zuletzt geändert durch Art. 4 G v. 30.11.2026 I Nr. 364", sourceSha256 := "09771307c4e739f70bb6d4445b2e41ed21b48806b18e519730aeab54b3d0c3e9", einheit := "§ 28", pfad := { absatz := (some "3") }, byteSpan := (117015, 117628) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- TVG § 7 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v275 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR700550949", giiSlug := "tvg", eli := none, jurabk := "TVG", fassungStand := "Neuf: Neugefasst durch Bek. v. 25.8.1969 I 1323;", sourceSha256 := "3fbea7dba027779232f044a844ca78ca427edfbd23a525bc11500fbb36fc9f8f", einheit := "§ 7", pfad := { absatz := (some "3") }, byteSpan := (15235, 15414) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Behörde, der gegenüber die Pflicht nach Absatz 1 zu erfüllen ist.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- UAGOWiZustV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v276 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR055700004", giiSlug := "uagowizustv", eli := none, jurabk := "UAGOWiZustV", fassungStand := "Stand: Zuletzt geändert durch Art. 186 V v. 19.6.2020 I 1328", sourceSha256 := "36f4e04df83659cfda3c59d39656f954e27146a55f491dddd3bf40ea7b022bfe", einheit := "Eingangsformel", pfad := {}, byteSpan := (1236, 1819) },
    zitat := "Auf Grund des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602), der zuletzt durch Artikel 1 Nr. 5 Buchstabe b des Gesetzes vom 26. Juni 1998 (BGBl. I S. 156) geändert worden ist, und auf Grund des § 1 Abs. 3 des Gesetzes ü…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .rechtsgrund }

/-- UhVorschG § 10 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v277 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR011840979", giiSlug := "uhvorschg", eli := none, jurabk := "UhVorschG", fassungStand := "Neuf: Neugefasst durch Bek. v. 17.7.2007 I 1446;", sourceSha256 := "f9dee7d0e69f0d511bc3e65bfe9bb2d6ad77b2a8c41b9524928342cfeadb1310", einheit := "§ 10", pfad := { absatz := (some "3") }, byteSpan := (23231, 23377) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die durch Landesrecht bestimmte Stelle.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- UKlaG § 16 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v278 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR317300001", giiSlug := "uklag", eli := none, jurabk := "UKlaG", fassungStand := "Neuf: Neugefasst durch Bek. v. 27.8.2002 I 3422, 4346;", sourceSha256 := "4ce75db05d93bbb18ea82022b1bae10af97afe955cc63be413c3fb11a7108f11", einheit := "§ 16", pfad := { absatz := (some "3") }, byteSpan := (73708, 73846) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Justiz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- USG 2020 § 30 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v279 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR117900019", giiSlug := "usg_2020", eli := none, jurabk := "USG 2020", fassungStand := "Stand: Zuletzt geändert durch Art. 6 G v. 22.12.2025 I Nr. 370", sourceSha256 := "8049cfe63d01703631d76598156cdc8d99997c08a7303b3cf719b9fc133a36d0", einheit := "§ 30", pfad := { absatz := (some "3") }, byteSpan := (39023, 39192) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für das Personalmanagement der Bundeswehr.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- UStG 1980 § 26a Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v280 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR119530979", giiSlug := "ustg_1980", eli := none, jurabk := "UStG 1980", fassungStand := "Neuf: Neugefasst durch Bek. v. 21.2.2005 I 386;", sourceSha256 := "e22524d9026a5b284b214a524b4b7604ce482a631682e207db0826c0f99f46d0", einheit := "§ 26a", pfad := { absatz := (some "4") }, byteSpan := (439115, 439316) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 2 Nummer 5, 6 und 8 bis 10 das Bundeszentralamt für Steuern.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- UWG 2004 § 19 Abs. 6 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v281 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR141400004", giiSlug := "uwg_2004", eli := none, jurabk := "UWG 2004", fassungStand := "Neuf: Neugefasst durch Bek. v. 3.3.2010 I 254;", sourceSha256 := "26b9af818aa97452eed7b6edd5b218f25690c187bacadffc9f7ed23c9e822337", einheit := "§ 19", pfad := { absatz := (some "6") }, byteSpan := (79656, 80415) },
    zitat := "(6) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- UWG 2004 § 20 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v282 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR141400004", giiSlug := "uwg_2004", eli := none, jurabk := "UWG 2004", fassungStand := "Neuf: Neugefasst durch Bek. v. 3.3.2010 I 254;", sourceSha256 := "26b9af818aa97452eed7b6edd5b218f25690c187bacadffc9f7ed23c9e822337", einheit := "§ 20", pfad := { absatz := (some "3") }, byteSpan := (82609, 82904) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1 Nummer 1 und 2 die Bundesnetzagentur für Elektrizität, Gas, Telekommunikation, Post und Eisenbahnen, in den übrigen Fällen das Bundesamt für Justiz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- VAG 2016 § 333 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v283 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR043410015", giiSlug := "vag_2016", eli := none, jurabk := "VAG 2016", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 25.9.2026 I Nr. 275", sourceSha256 := "831c8c94fbd437e3b404c57b04e6d11a15eb5c472a80ae6545b2755ff966b9d4", einheit := "§ 333", pfad := {}, byteSpan := (1026338, 1026542) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt, soweit die Aufsicht über Versicherungsunternehmen der Bundesanstalt zusteht.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- VDG § 19 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v284 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR274510017", giiSlug := "vdg", eli := none, jurabk := "VDG", fassungStand := "Stand: Zuletzt geändert durch Art. 15 Abs. 14 G v. 3.7.2026 I Nr. 199", sourceSha256 := "e589bbc5deba7d2e6bd7acae7d5855815d36441ac10dee85f42775d5befcce28", einheit := "§ 19", pfad := { absatz := (some "4") }, byteSpan := (39848, 40103) },
    zitat := "(4) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind die Bundesnetzagentur und das Bundesamt für Sicherheit in der Informationstechnik jeweils im Rahmen ihrer Zuständigkeit nach § 2 Absatz 1.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- VerbrVerbG § 6 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v285 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006070961", giiSlug := "verbrverbg", eli := none, jurabk := "VerbrVerbG", fassungStand := "Stand: Zuletzt geändert durch Art. 5 G v. 22.12.2025 I Nr. 345", sourceSha256 := "0ee31b5ce0c381469cf408f7ea96eb76d8bbb71d18bc089c7493e5c59a5991b0", einheit := "§ 6", pfad := { absatz := (some "4") }, byteSpan := (6469, 6634) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Wirtschaft und Ausfuhrkontrolle (BAFA).",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- VerkLG § 15 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v286 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR186500004", giiSlug := "verklg", eli := none, jurabk := "VerkLG", fassungStand := "Stand: Zuletzt geändert durch Art. 42 G v. 15.7.2024 I Nr. 236", sourceSha256 := "dd27bc64d94714f8555a03a23b2ab50a73aec95c8be9ab82f12c04b874c8373d", einheit := "§ 15", pfad := {}, byteSpan := (21975, 22127) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die in § 7 Abs. 2 genannte zuständige Behörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- VerkSiG § 29 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v287 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR009270965", giiSlug := "verksig", eli := none, jurabk := "VerkSiG", fassungStand := "Neuf: Neugefasst durch Bek. v. 8.10.1968 I 1082;", sourceSha256 := "4dfc95a1c793d7ca275455312c60c729f7b05a7a815de72ff1449e5a98f2fc9f", einheit := "§ 29", pfad := {}, byteSpan := (48038, 49207) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist bei Zuwiderhandlungen gegen",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- VerkStatG § 31 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v288 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR245210999", giiSlug := "verkstatg", eli := none, jurabk := "VerkStatG", fassungStand := "Neuf: Neugefasst durch Bek. v. 20.2.2004 I 318;", sourceSha256 := "20eb4a0fd04c7c877e5b3fc686c6ff0a3a95d536ea6118722bb0b9f6d3d2574f", einheit := "§ 31", pfad := {}, byteSpan := (72455, 72844) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist für die Verfolgung und Ahndung von Ordnungswidrigkeiten nach § 23 Abs. 1 des Bundesstatistikgesetzes das Bundesamt für Logistik und Mobilität, soweit Auskunftspflichten nach § 26 Abs. 1 Satz 1 und Abs. 2 Satz 1 Nr. 2 und 3 für die Statistiken nach § 1 Nr. 3 und 4 betroffen sind.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- VermAnlG § 29 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v289 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR248110011", giiSlug := "vermanlg", eli := none, jurabk := "VermAnlG", fassungStand := "Stand: Zuletzt geändert durch Art. 22 G v. 4.2.2026 I Nr. 33", sourceSha256 := "12b6dcd86f15071a933cc75081135d2e0f5d3b9f898f9d1de7d647296ada5e66", einheit := "§ 29", pfad := { absatz := (some "4") }, byteSpan := (130114, 130244) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- VermAnlG § 30 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v290 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR248110011", giiSlug := "vermanlg", eli := none, jurabk := "VermAnlG", fassungStand := "Stand: Zuletzt geändert durch Art. 22 G v. 4.2.2026 I Nr. 33", sourceSha256 := "12b6dcd86f15071a933cc75081135d2e0f5d3b9f898f9d1de7d647296ada5e66", einheit := "§ 30", pfad := { absatz := (some "3") }, byteSpan := (131209, 131347) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Justiz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- VerpackDG § 66 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v291 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR0CF0B0026", giiSlug := "verpackdg", eli := none, jurabk := "VerpackDG", fassungStand := "Stand: Geändert durch Art. 4 G v. 13.7.2026 I Nr. 207", sourceSha256 := "24d7e719e8c6442f2dc8eaedc7276c28fd7226c438f99223f4fb13b1a8a2fef9", einheit := "§ 66", pfad := { absatz := (some "4") }, byteSpan := (227103, 227257) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die nach Landesrecht zuständige Behörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- VerstromG 3 § 15 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v292 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR034730974", giiSlug := "verstromg_3", eli := none, jurabk := "VerstromG 3", fassungStand := "Neuf: Neugefasst durch Bek. v. 19.4.1990 I 917;", sourceSha256 := "4b9ddf5f676e185e073339c88cd9381b1fe936b329a85df9ee6fb911f58984c7", einheit := "§ 15", pfad := { absatz := (some "4") }, byteSpan := (45550, 45715) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Wirtschaft und Ausfuhrkontrolle (BAFA).",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- VRG § 13 Abs. 2 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v293 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR106010984", giiSlug := "vrg", eli := none, jurabk := "VRG", fassungStand := "Stand: Zuletzt geändert durch Art. 2 Nr. 5 G v. 22.12.2005 I 3686", sourceSha256 := "01c364b432fcd6c6d4431788b77eee9308d79024df3c3b934d012e4ffdf3dff2", einheit := "§ 13", pfad := { absatz := (some "2") }, byteSpan := (22578, 22705) },
    zitat := "(2) Verwaltungsbehörden im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten sind die Arbeitsämter.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- VSBG § 41 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v294 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR025410016", giiSlug := "vsbg", eli := none, jurabk := "VSBG", fassungStand := "Stand: Zuletzt geändert durch Art. 16 G v. 8.12.2025 I Nr. 318", sourceSha256 := "c5a4833a1781d70f31e7c1ffa84be694946010b529f2ce355691f09b370fde03", einheit := "§ 41", pfad := { absatz := (some "3") }, byteSpan := (63787, 63925) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Justiz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- VUDat-DV § 4a Abs. 1 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v295 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR312600011", giiSlug := "vudat-dv", eli := none, jurabk := "VUDat-DV", fassungStand := "Stand: Zuletzt geändert durch Art. 1 V v. 5.3.2026 I Nr. 63", sourceSha256 := "dd7c992dbed6854b358a09a207dfb5a09dce88e009b4468686db09a9cca07ccd", einheit := "§ 4a", pfad := { absatz := (some "1") }, byteSpan := (17013, 17356) },
    zitat := "(1) Für die Datenübermittlung nach § 16 Absatz 2 und 2a des Güterkraftverkehrsgesetzes durch die zuständigen Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten an das Bundesamt zum Zwecke der Führung der Datei über abgeschlossene Bußgeldverfahren gilt § 4 Absatz 1 entsprechend.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- WaffG 2002 § 53 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v296 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR397010002", giiSlug := "waffg_2002", eli := none, jurabk := "WaffG 2002", fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 20 G v. 22.10.2026 I Nr. 318", sourceSha256 := "cd95b99d28baaecf178cbb520e04917bccb9e8ea03bc4c260d684b409127a922", einheit := "§ 53", pfad := { absatz := (some "3") }, byteSpan := (236266, 236835) },
    zitat := "(3) Verwaltungsbehörden im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten sind",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- WaffGHZAOWiV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v297 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR016160976", giiSlug := "waffghzaowiv", eli := none, jurabk := "WaffGHZAOWiV", fassungStand := "Stand: Zuletzt geändert durch Art. 8 G v. 11.10.2002 I 3970; 2003 I 1957", sourceSha256 := "c38ccdf96a104806d965aeffc244b6daf807c92f1d10466168bd69d63d406620", einheit := "Eingangsformel", pfad := {}, byteSpan := (1163, 1577) },
    zitat := "Auf Grund des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 2. Januar 1975 (Bundesgesetzbl. I S. 80, 520), geändert durch das Gesetz zur Änderung des Gerichtskostengesetzes, des Gesetzes über Kosten der Gerichtsvollzieher, der Bundesgebührenordnung für Rechtsanwälte und anderer Vorschriften vom 20. August 1975 (Bundesgesetzbl. I S. 2189), wird verordnet:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 2. Januar 1975"), funktion := .rechtsgrund }

/-- WaStrG § 50 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v298 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR201730968", giiSlug := "wastrg", eli := none, jurabk := "WaStrG", fassungStand := "Neuf: Neugefasst durch Bek. v. 23.5.2007 I 962; 2008, 1980;", sourceSha256 := "726401b9f247288dbaae101f4285cfd33674a3d11e715d51ede7fdeabf57f595", einheit := "§ 50", pfad := { absatz := (some "3") }, byteSpan := (101913, 102072) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Generaldirektion Wasserstraßen und Schifffahrt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- WehrPflG § 45 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v299 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006510956", giiSlug := "wehrpflg", eli := none, jurabk := "WehrPflG", fassungStand := "Neuf: Neugefasst durch Bek. v. 15.8.2011 I 1730;", sourceSha256 := "5205a9a02c61416c4d4229a65c25fcb02af6980d5f187a3aaea3dc4fefe87f98", einheit := "§ 45", pfad := { absatz := (some "3") }, byteSpan := (105862, 106153) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in den Fällen des Absatzes 1 Nummer 1 und 2 das Bundesamt für das Personalmanagement der Bundeswehr und in den übrigen Fällen des Absatzes 1 das Karrierecenter der Bundeswehr.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- WeinfondsV 2008 Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v300 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR096200008", giiSlug := "weinfondsv_2008", eli := none, jurabk := "WeinfondsV 2008", fassungStand := "Stand: Geändert durch Art. 2 Abs. 14 G v. 22.12.2011 I 3044", sourceSha256 := "11a2895a95b5f0177557e8ac5f812bd4da414b9866155ee2a51c35eaa0274cb9", einheit := "Eingangsformel", pfad := {}, byteSpan := (927, 1869) },
    zitat := "…r Fassung der Bekanntmachung vom 16. Mai 2001 (BGBl. I S. 985), § 44 Abs. 2 Satz 2 zuletzt geändert durch Artikel 1 des Gesetzes vom 16. Mai 2007 (BGBl. I S. 753), sowie – des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten in der Fassung der Bekanntmachung vom 19. Februar 1987 (BGBl. I S. 602), der zuletzt durch Artikel 1 des Gesetzes vom 26. Januar 1998 (BGBl. I S. 156, 340) geändert worden ist:",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := (.statisch "in der Fassung der Bekanntmachung vom 19. Februar 1987"), funktion := .sonstig }

/-- WildTArtÜbkG Art. 4 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v301 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR205690984", giiSlug := "wildtart_bkg", eli := none, jurabk := "WildTArtÜbkG", fassungStand := "Stand: Zuletzt geändert durch Art. 286 V v. 19.6.2020 I 1328", sourceSha256 := "246a6416178aa2719a07eb8d5af526d4bd7b61dc3adf2c9e8a0abed7c734bb65", einheit := "Art. 4", pfad := { absatz := (some "4") }, byteSpan := (4122, 4260) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Naturschutz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- WindSeeG § 100 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v302 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR231000016", giiSlug := "windseeg", eli := none, jurabk := "WindSeeG", fassungStand := "Stand: Zuletzt geändert durch Art. 6 G v. 29.3.2026 I Nr. 84", sourceSha256 := "2fa3666035fd13125bbf5287b7d585bcffeb66d0eb2f929eef5dd738a301ba68", einheit := "§ 100", pfad := { absatz := (some "3") }, byteSpan := (320562, 320724) },
    zitat := "(3) Verwaltungsbehörde im Sinn des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Seeschifffahrt und Hydrographie.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

/-- WiPrO § 133d → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v303 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR010490961", giiSlug := "wipro", eli := none, jurabk := "WiPrO", fassungStand := "Neuf: Neugefasst durch Bek. v. 5.11.1975 I 2803", sourceSha256 := "f7777a315802a2496082e1075395b60c0cdbdd623eb0e78ef97f019ee9d11c8a", einheit := "§ 133d", pfad := {}, byteSpan := (366870, 367329) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist für Ordnungswidrigkeiten nach § 132 Absatz 3, § 133 Absatz 1 und § 133a Absatz 1 die Wirtschaftsprüferkammer. Das Gleiche gilt für durch Mitglieder der Wirtschaftsprüferkammer im Sinne des § 58 Absatz 1 Satz 1 begangene Ordnungswidrigkeiten nach § 56 des Geldwäschegesetzes und nach § 6 der Dienstleistungs-Informationspflichten-Verordnung.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- WiSiG 1965 § 21 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v304 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR009200965", giiSlug := "wisig_1965", eli := none, jurabk := "WiSiG 1965", fassungStand := "Neuf: Neugefasst durch Bek. v. 3.10.1968 I 1069;", sourceSha256 := "8a71fd41a670a88466e2f4dac7dea9cc174a1912175617d9f104ffce17c940c8", einheit := "§ 21", pfad := {}, byteSpan := (27670, 29209) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- WoGG § 37 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v305 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR185610008", giiSlug := "wogg", eli := none, jurabk := "WoGG", fassungStand := "Stand: Zuletzt geändert durch Art. 11 Abs. 8 G v. 16.4.2026 I Nr. 107", sourceSha256 := "3d0a31c4eecf0351b0b9e4e2639329cf77493d55b11f44ed70d046643f464ba9", einheit := "§ 37", pfad := { absatz := (some "3") }, byteSpan := (131085, 131216) },
    zitat := "(3) Verwaltungsbehörden im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten sind die Wohngeldbehörden.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- WpÜG § 61 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v306 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR382210001", giiSlug := "wp_g", eli := none, jurabk := "WpÜG", fassungStand := "Stand: Zuletzt geändert durch Art. 13 G v. 4.2.2026 I Nr. 33", sourceSha256 := "9598e468218102e61a5fbe76d117ec84ed18e75c04cec8aa0b82a9e2f23a773b", einheit := "§ 61", pfad := {}, byteSpan := (135780, 135901) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- WpHG § 121 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v307 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR174910994", giiSlug := "wphg", eli := none, jurabk := "WpHG", fassungStand := "Neuf: Neugefasst durch Bek. v. 9.9.1998 I 2708;", sourceSha256 := "cd641063971978af37ea15ffc2f5dadd424ca99ae8039976069f0c4c235313c8", einheit := "§ 121", pfad := {}, byteSpan := (707901, 708022) },
    zitat := "Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- WpIG § 83 Abs. 10 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v308 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR099010021", giiSlug := "wpig", eli := none, jurabk := "WpIG", fassungStand := "Stand: Zuletzt geändert durch Art. 9 G v. 9.4.2026 I Nr. 97", sourceSha256 := "6787602f808c13952897eaf74ff909c407f29f64dc7a75ee9e4d18dacc3be023", einheit := "§ 83", pfad := { absatz := (some "10") }, byteSpan := (363341, 363507) },
    zitat := "(10) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt für Finanzdienstleistungsaufsicht.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- WpPG § 24 Abs. 9 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v309 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR169810005", giiSlug := "wppg", eli := none, jurabk := "WpPG", fassungStand := "Stand: Zuletzt geändert durch Art. 18 G v. 4.2.2026 I Nr. 33", sourceSha256 := "8e1f85cb75da855c7ceb68343ef3037dba730eeb70f6cd7f3a8049f22dd3e336", einheit := "§ 24", pfad := { absatz := (some "9") }, byteSpan := (105481, 105611) },
    zitat := "(9) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- WpPG § 24a Abs. 8 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v310 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR169810005", giiSlug := "wppg", eli := none, jurabk := "WpPG", fassungStand := "Stand: Zuletzt geändert durch Art. 18 G v. 4.2.2026 I Nr. 33", sourceSha256 := "8e1f85cb75da855c7ceb68343ef3037dba730eeb70f6cd7f3a8049f22dd3e336", einheit := "§ 24a", pfad := { absatz := (some "8") }, byteSpan := (114628, 114758) },
    zitat := "(8) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- WRMG § 15 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v311 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR060000007", giiSlug := "wrmg", eli := none, jurabk := "WRMG", fassungStand := "Neuf: Neugefasst gem. Bek. v. 17.7.2013 I 2538;", sourceSha256 := "aabec404a2b7b6c7376ec20a3b58e879bb195e6255b46860af7f343cfae82b1e", einheit := "§ 15", pfad := { absatz := (some "4") }, byteSpan := (24909, 25063) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die nach Landesrecht zuständige Behörde.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- WSVZustNeuOV Eingangsformel → § 36 Abs. 3 Gesetzes über Ordnungswidrigkeiten -/
def v312 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR000090976", giiSlug := "wsvzustneuov", eli := none, jurabk := "WSVZustNeuOV", fassungStand := "builddate 20260506174652", sourceSha256 := "9318fbe176e40ef4c950732adec83d72a4cb1652d2cd0a1da479623b1b38fa29", einheit := "Eingangsformel", pfad := {}, byteSpan := (790, 4424) },
    zitat := "… vom 8. Januar 1969 (Bundesgesetzbl. I S. 65), zuletzt geändert durch Artikel 275 des Einführungsgesetzes zum Strafgesetzbuch vom 2. März 1974 (Bundesgesetzbl. I S. 469), - des § 36 Abs. 3 des Gesetzes über Ordnungswidrigkeiten vom 24. Mai 1968 (Bundesgesetzbl. I S. 481), zuletzt geändert durch Artikel 4 § 17 des Gesetzes zur Änderung des Gerichtskostengesetzes, des Gesetzes über Kosten der Gerichtsv…",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "3") },
    zielEbene := .externBund, zeitbindung := .unbekannt, funktion := .sonstig }

/-- WVögelAbkG Art. 4 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v313 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR249820998", giiSlug := "wv_gelabkg", eli := none, jurabk := "WVögelAbkG", fassungStand := "Stand: Zuletzt geändert Art. 33 V v. 19.6.2020 I 1328", sourceSha256 := "c628d70f76fec51051d27b1b1dda9a4de40a9f4b3371208279cc12b0540c27d6", einheit := "Art. 4", pfad := { absatz := (some "5") }, byteSpan := (4665, 4803) },
    zitat := "(5) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Naturschutz.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- ZAG 2018 § 64 Abs. 5 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v314 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR244610017", giiSlug := "zag_2018", eli := none, jurabk := "ZAG 2018", fassungStand := "Stand: Zuletzt geändert durch Art. 17 G v. 25.3.2026 I Nr. 81", sourceSha256 := "33a9eabac5ca1b52e6f24221d345fecc20821b2e6630cb54da6b74e77687274e", einheit := "§ 64", pfad := { absatz := (some "5") }, byteSpan := (268291, 268421) },
    zitat := "(5) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- ZFdG 2021 § 106 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v315 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR040210021", giiSlug := "zfdg_2021", eli := none, jurabk := "ZFdG 2021", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 22.10.2026 I Nr. 318", sourceSha256 := "603438f1345154e49f8bd9b79f0bc92f596b4529b543406cd81521aa79081db5", einheit := "§ 106", pfad := { absatz := (some "3") }, byteSpan := (305302, 305541) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist in Fällen des Absatzes 1 Nummer 1 Buchstabe a das Hauptzollamt und in den übrigen Fällen des Absatzes 1 das Zollkriminalamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- ZKG § 53 Abs. 3 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v316 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR072010016", giiSlug := "zkg", eli := none, jurabk := "ZKG", fassungStand := "Stand: Zuletzt geändert durch Art. 15 G v. 9.4.2026 I Nr. 97", sourceSha256 := "8ec02e200ea30d5bb60a23d404ea72c5b34b2a63518299b283b2472b2c78aab2", einheit := "§ 53", pfad := { absatz := (some "3") }, byteSpan := (106013, 106143) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist die Bundesanstalt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- ZollVG § 31 Abs. 7 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v317 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR121250992", giiSlug := "zollvg", eli := none, jurabk := "ZollVG", fassungStand := "Stand: Zuletzt geändert durch Art. 6 G v. 22.10.2026 I Nr. 318", sourceSha256 := "a200278ec9aff5baafed48d325a2ae6badbd29f9edf908f67d958d931103ea26", einheit := "§ 31", pfad := { absatz := (some "7") }, byteSpan := (79921, 80050) },
    zitat := "(7) Verwaltungsbehörde im Sinne des § 36 Absatz 1 Nummer 1 des Gesetzes über Ordnungswidrigkeiten ist das Hauptzollamt.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- ZSG § 30 Abs. 4 → § 36 Abs. 1 Nr. 1 Gesetzes über Ordnungswidrigkeiten -/
def v318 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR072610997", giiSlug := "zsg", eli := none, jurabk := "ZSG", fassungStand := "Stand: Zuletzt geändert durch Art. 144 V v. 19.6.2020 I 1328", sourceSha256 := "c325fb2465cd27e2590df9e19f6a746e86063b8b1c784c62028b65a401688a89", einheit := "§ 30", pfad := { absatz := (some "4") }, byteSpan := (42620, 43272) },
    zitat := "(4) Verwaltungsbehörde im Sinne des § 36 Abs. 1 Nr. 1 des Gesetzes über Ordnungswidrigkeiten ist",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1"), nummer := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

/-- ZVsG § 2 Abs. 3 → § 36 Abs. 1 Gesetzes über Ordnungswidrigkeiten -/
def v319 : Verweis :=
  { quelle := { bjnrDoknr := "BJNR104700993", giiSlug := "zvsg", eli := none, jurabk := "ZVsG", fassungStand := "Stand: Zuletzt geändert durch Art. 57 Abs. 17 G v. 12.12.2019 I 2652", sourceSha256 := "5f12cc3739bed0ea91f953833f06056d2d446ba931db448bfd3cb50953356e9a", einheit := "§ 2", pfad := { absatz := (some "3") }, byteSpan := (3555, 3693) },
    zitat := "(3) Verwaltungsbehörde im Sinne des § 36 Abs. 1 des Gesetzes über Ordnungswidrigkeiten ist das Bundesamt für Soziale Sicherung.",
    zielSlug := "owig_1968", zielEinheit := "§ 36", zielPfad := { absatz := (some "1") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

def stand0 : Rechtsstand :=
  { dokumente := [dok_owig_1968],
    verweise := [v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79, v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138, v139, v140, v141, v142, v143, v144, v145, v146, v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158, v159, v160, v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189, v190, v191, v192, v193, v194, v195, v196, v197, v198, v199, v200, v201, v202, v203, v204, v205, v206, v207, v208, v209, v210, v211, v212, v213, v214, v215, v216, v217, v218, v219, v220, v221, v222, v223, v224, v225, v226, v227, v228, v229, v230, v231, v232, v233, v234, v235, v236, v237, v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307, v308, v309, v310, v311, v312, v313, v314, v315, v316, v317, v318, v319] }

/-- Art. 1 → owig_1968 (Stichtag("Tag nach der Verkündung")) -/
def art_1 : Aenderungsartikel :=
  { bezeichnung := "Art. 1", zielSlug := "owig_1968",
    inkrafttreten := .stichtag "Tag nach der Verkündung",
    ops := [.repealParagraf "§ 36"] }

def alle : List Aenderungsartikel :=
  [art_1]

/-- Rechtsstand nach Stichtag 1 (Tag nach der Verkündung). -/
def stand1 : Rechtsstand := anwendeBatch stand0 alle tag1

set_option maxRecDepth 200000 in
/-- Stichtag 1 („Tag nach der Verkündung“): behobene Bestandsfehler. -/
theorem stichtag1_behoben :
    (behoben stand0 stand1).map Verweis.stelle =
      [] := by decide +kernel

set_option maxRecDepth 200000 in
/-- Stichtag 1 („Tag nach der Verkündung“): neu eingeführte Fehler (vorwärts und rückwärts). -/
theorem stichtag1_neu :
    (neuGebrochen stand0 stand1).map Verweis.stelle =
      [("_lsg § 9", "owig_1968 § 36"),
      ("a_g § 16", "owig_1968 § 36"),
      ("aa_g § 18", "owig_1968 § 36"),
      ("aa_g § 18", "owig_1968 § 36"),
      ("abfverbrg_2007 § 18", "owig_1968 § 36"),
      ("absfinag § 8", "owig_1968 § 36"),
      ("aeg_1994 § 29", "owig_1968 § 36"),
      ("aentg_2009 § 23", "owig_1968 § 36"),
      ("afsg Art. 2", "owig_1968 § 36"),
      ("afug_1997 § 9", "owig_1968 § 36"),
      ("agrarabsfdg § 5", "owig_1968 § 36"),
      ("agrarmsg § 55", "owig_1968 § 36"),
      ("aktg § 405", "owig_1968 § 36"),
      ("alttzg_1996 § 14", "owig_1968 § 36"),
      ("altzertg § 13", "owig_1968 § 36"),
      ("ambg § 13", "owig_1968 § 36"),
      ("amg_1976 § 97", "owig_1968 § 36"),
      ("antarktumwschprotag § 36", "owig_1968 § 36"),
      ("ao_1977 § 409", "owig_1968 § 36"),
      ("asg § 32", "owig_1968 § 36"),
      ("atg § 46", "owig_1968 § 36"),
      ("aufenthg_2004 § 71a", "owig_1968 § 36"),
      ("auswsg § 5", "owig_1968 § 36"),
      ("awg_2013 § 22", "owig_1968 § 36"),
      ("baf_g § 58", "owig_1968 § 36"),
      ("barchg_2017 § 18", "owig_1968 § 36"),
      ("battdg § 61", "owig_1968 § 36"),
      ("bbankg § 36", "owig_1968 § 36"),
      ("bbergg § 145", "owig_1968 § 36"),
      ("bdsg_2018 § 41", "owig_1968 § 36"),
      ("beeg § 14", "owig_1968 § 36"),
      ("beschg § 21", "owig_1968 § 36"),
      ("betravg § 12", "owig_1968 § 36"),
      ("betrpr_mdurchfv § 20", "owig_1968 § 36"),
      ("bfstrmg § 10", "owig_1968 § 36"),
      ("bgbeg § 2", "owig_1968 § 36"),
      ("bgsg § 61", "owig_1968 § 36"),
      ("bimschg § 62", "owig_1968 § 36"),
      ("bimschg § 62a", "owig_1968 § 36"),
      ("bimschv_28_2021 Eingangsformel", "owig_1968 § 36"),
      ("binschabf_bkag § 22", "owig_1968 § 36"),
      ("binschabkgeorg Art. 5", "owig_1968 § 36"),
      ("binschg § 7", "owig_1968 § 36"),
      ("binschukrabkg Art. 5", "owig_1968 § 36"),
      ("bkag_2018 § 87a", "owig_1968 § 36"),
      ("bkgg_1996 § 16", "owig_1968 § 36"),
      ("bkrfqg_2020 § 28", "owig_1968 § 36"),
      ("blg § 84", "owig_1968 § 36"),
      ("bnatschg_2009 § 70", "owig_1968 § 36"),
      ("bndg § 67", "owig_1968 § 36"),
      ("bnichtrschg § 5", "owig_1968 § 36"),
      ("bnichtrschg § 5", "owig_1968 § 36"),
      ("bpolg § 14", "owig_1968 § 36"),
      ("bpolg § 14", "owig_1968 § 36"),
      ("bpolg § 104", "owig_1968 § 36"),
      ("brao § 73b", "owig_1968 § 36"),
      ("bseeschg § 6", "owig_1968 § 36"),
      ("bseeschg § 15", "owig_1968 § 36"),
      ("bsig_2025 § 65", "owig_1968 § 36"),
      ("bstatg_1987 § 24", "owig_1968 § 36"),
      ("btmg_1981 § 32", "owig_1968 § 36"),
      ("bwahlg § 49a", "owig_1968 § 36"),
      ("chemg § 26", "owig_1968 § 36"),
      ("cscg Art. 7", "owig_1968 § 36"),
      ("cscg Art. 7", "owig_1968 § 36"),
      ("cw_ag § 15", "owig_1968 § 36"),
      ("dadg § 15", "owig_1968 § 36"),
      ("ddg § 33", "owig_1968 § 36"),
      ("de-mail-g § 23", "owig_1968 § 36"),
      ("dgg § 10", "owig_1968 § 36"),
      ("dmbilg § 48", "owig_1968 § 36"),
      ("dnbg § 19", "owig_1968 § 36"),
      ("eaeg § 15", "owig_1968 § 36"),
      ("ebewmg § 18", "owig_1968 § 36"),
      ("ebig § 5", "owig_1968 § 36"),
      ("edl-g § 12", "owig_1968 § 36"),
      ("eeg_2014 § 86", "owig_1968 § 36"),
      ("eimarktv § 7", "owig_1968 § 36"),
      ("einsig § 60", "owig_1968 § 36"),
      ("elektrog_2015 § 45", "owig_1968 § 36"),
      ("emvg_2016 § 33", "owig_1968 § 36"),
      ("enefg § 19", "owig_1968 § 36"),
      ("energiestg § 66c", "owig_1968 § 36"),
      ("enfg § 63", "owig_1968 § 36"),
      ("ensig_1975 § 16", "owig_1968 § 36"),
      ("enwg_2005 § 95", "owig_1968 § 36"),
      ("erd_lbevg_2012 § 40", "owig_1968 § 36"),
      ("ersdig § 57", "owig_1968 § 36"),
      ("estg § 50e", "owig_1968 § 36"),
      ("estg § 50f", "owig_1968 § 36"),
      ("eu-fahrgrbusg § 9", "owig_1968 § 36"),
      ("eu-fahrgrschg § 9", "owig_1968 § 36"),
      ("eu-fahrgrschv § 4", "owig_1968 § 36"),
      ("eulraum_bkg Art. 4", "owig_1968 § 36"),
      ("euwg § 5", "owig_1968 § 36"),
      ("ewgv1349_72dv § 4", "owig_1968 § 36"),
      ("ewkfondsg § 26", "owig_1968 § 36"),
      ("ewpbg § 38", "owig_1968 § 36"),
      ("ewpg § 31", "owig_1968 § 36"),
      ("fahrpersstg § 9", "owig_1968 § 36"),
      ("fahrpersstg § 10", "owig_1968 § 36"),
      ("fischnat_bkg Art. 6", "owig_1968 § 36"),
      ("fkaustg § 28", "owig_1968 § 36"),
      ("flaggrg § 17", "owig_1968 § 36"),
      ("flg § 16", "owig_1968 § 36"),
      ("flugdag § 18", "owig_1968 § 36"),
      ("fluug § 30", "owig_1968 § 36"),
      ("fovg § 23", "owig_1968 § 36"),
      ("fpfzg § 12", "owig_1968 § 36"),
      ("fpkv § 4", "owig_1968 § 36"),
      ("freiz_gg_eu_2004 § 10", "owig_1968 § 36"),
      ("fsbetrv § 26", "owig_1968 § 36"),
      ("fstrg § 22", "owig_1968 § 36"),
      ("fstrg § 23", "owig_1968 § 36"),
      ("fstrprivfing § 12", "owig_1968 § 36"),
      ("fuag § 37", "owig_1968 § 36"),
      ("g10_2001 § 19", "owig_1968 § 36"),
      ("g_g_2008 § 20", "owig_1968 § 36"),
      ("g_kg_1998 § 12", "owig_1968 § 36"),
      ("g_kg_1998 § 16", "owig_1968 § 36"),
      ("g_kg_1998 § 16", "owig_1968 § 36"),
      ("g_kg_1998 § 16", "owig_1968 § 36"),
      ("g_kg_1998 § 16", "owig_1968 § 36"),
      ("g_kg_1998 § 17", "owig_1968 § 36"),
      ("g_kg_1998 § 21", "owig_1968 § 36"),
      ("g_kg_1998 § 21", "owig_1968 § 36"),
      ("g_kg_1998 § 21", "owig_1968 § 36"),
      ("gefahrgutg § 9a", "owig_1968 § 36"),
      ("gefahrgutg § 9a", "owig_1968 § 36"),
      ("gefahrgutg § 10", "owig_1968 § 36"),
      ("geng § 152", "owig_1968 § 36"),
      ("gentg § 38", "owig_1968 § 36"),
      ("gewo § 144", "owig_1968 § 36"),
      ("gmbhg § 87", "owig_1968 § 36"),
      ("gwb § 82", "owig_1968 § 36"),
      ("gwb § 82", "owig_1968 § 36"),
      ("gwg_2017 § 56", "owig_1968 § 36"),
      ("hgb § 104a", "owig_1968 § 36"),
      ("hgb § 334", "owig_1968 § 36"),
      ("hgb § 340n", "owig_1968 § 36"),
      ("hgb § 341n", "owig_1968 § 36"),
      ("hgb § 341x", "owig_1968 § 36"),
      ("hgb § 342o", "owig_1968 § 36"),
      ("hknrg § 8", "owig_1968 § 36"),
      ("hnsg § 12", "owig_1968 § 36"),
      ("hochseeschg § 22", "owig_1968 § 36"),
      ("hoheseeeinbrg § 10", "owig_1968 § 36"),
      ("hohseeeinbrv Eingangsformel", "owig_1968 § 36"),
      ("holzsig § 7", "owig_1968 § 36"),
      ("hseezg § 9", "owig_1968 § 36"),
      ("intzluftabkprotg Art. 2", "owig_1968 § 36"),
      ("invekosv_2015 § 34", "owig_1968 § 36"),
      ("invstg_2018 § 55", "owig_1968 § 36"),
      ("juschg § 28", "owig_1968 § 36"),
      ("kagb § 340", "owig_1968 § 36"),
      ("kcang § 36", "owig_1968 § 36"),
      ("kfsachvg § 20", "owig_1968 § 36"),
      ("khfeverbg § 7", "owig_1968 § 36"),
      ("ki-mig § 17", "owig_1968 § 36"),
      ("kmag § 47", "owig_1968 § 36"),
      ("kredwg § 60", "owig_1968 § 36"),
      ("kritisdachg § 24", "owig_1968 § 36"),
      ("krwaffkontrg § 23", "owig_1968 § 36"),
      ("krwaffkontrg § 23", "owig_1968 § 36"),
      ("krwg § 69", "owig_1968 § 36"),
      ("krzwmg § 44", "owig_1968 § 36"),
      ("ksttg § 18", "owig_1968 § 36"),
      ("ksvg § 36", "owig_1968 § 36"),
      ("kvbg § 65", "owig_1968 § 36"),
      ("lksg § 24", "owig_1968 § 36"),
      ("lobbyrg § 7", "owig_1968 § 36"),
      ("luftsig § 18", "owig_1968 § 36"),
      ("luftsig § 20", "owig_1968 § 36"),
      ("luftvg § 63", "owig_1968 § 36"),
      ("luftvg § 63", "owig_1968 § 36"),
      ("lwerzgschulprog § 2", "owig_1968 § 36"),
      ("m_nzg_2002 § 12", "owig_1968 § 36"),
      ("madg_2026 § 55", "owig_1968 § 36"),
      ("markeng § 145", "owig_1968 § 36"),
      ("marktonog § 17", "owig_1968 § 36"),
      ("mbergg § 11", "owig_1968 § 36"),
      ("messeg § 60", "owig_1968 § 36"),
      ("mforschg § 5", "owig_1968 § 36"),
      ("milchfettg § 30", "owig_1968 § 36"),
      ("milog § 21", "owig_1968 § 36"),
      ("min_ldatg § 6", "owig_1968 § 36"),
      ("minstg § 98", "owig_1968 § 36"),
      ("mog § 38", "owig_1968 § 36"),
      ("mog § 38", "owig_1968 § 36"),
      ("mog § 38", "owig_1968 § 36"),
      ("mog § 38", "owig_1968 § 36"),
      ("mont_g § 5", "owig_1968 § 36"),
      ("nabeg § 33", "owig_1968 § 36"),
      ("nagprotumsg_euv511_2014dg § 4", "owig_1968 § 36"),
      ("netzdg § 4", "owig_1968 § 36"),
      ("ogvermnormdv § 8", "owig_1968 § 36"),
      ("owig_1968 Inhaltsübersicht", "owig_1968 § 36"),
      ("owig_1968 § 39", "owig_1968 § 36"),
      ("owig_1968 § 131", "owig_1968 § 36"),
      ("owig_1968 § 131", "owig_1968 § 36"),
      ("pa_g_1986 § 26", "owig_1968 § 36"),
      ("partg § 31e", "owig_1968 § 36"),
      ("patanwo § 69a", "owig_1968 § 36"),
      ("pauswg § 33", "owig_1968 § 36"),
      ("pbefg § 61", "owig_1968 § 36"),
      ("pbowizv § 1", "owig_1968 § 36"),
      ("pfandbg § 40", "owig_1968 § 36"),
      ("pflschg_2012 § 68", "owig_1968 § 36"),
      ("postg_2024 § 111", "owig_1968 § 36"),
      ("psttg § 25", "owig_1968 § 36"),
      ("publg § 20", "owig_1968 § 36"),
      ("rdg § 20", "owig_1968 § 36"),
      ("roberh_bkg Art. 4", "owig_1968 § 36"),
      ("saatverkg_1985 § 60", "owig_1968 § 36"),
      ("safleischwig § 7", "owig_1968 § 36"),
      ("sag § 173", "owig_1968 § 36"),
      ("sanktdg § 17", "owig_1968 § 36"),
      ("schberg § 27", "owig_1968 § 36"),
      ("schl_rmschg_2024 § 8", "owig_1968 § 36"),
      ("schwarzarbg_2004 § 12", "owig_1968 § 36"),
      ("seeanlg § 17", "owig_1968 § 36"),
      ("seearbg § 145", "owig_1968 § 36"),
      ("seestrov Eingangsformel", "owig_1968 § 36"),
      ("seeversnachwg § 12", "owig_1968 § 36"),
      ("sg § 86", "owig_1968 § 36"),
      ("sgb_11 § 121", "owig_1968 § 36"),
      ("sgb_11 § 121", "owig_1968 § 36"),
      ("sgb_11 § 121", "owig_1968 § 36"),
      ("sgb_2 § 64", "owig_1968 § 36"),
      ("sgb_3 § 405", "owig_1968 § 36"),
      ("sgb_4 § 112", "owig_1968 § 36"),
      ("sgb_5 § 397", "owig_1968 § 36"),
      ("sgb_7 § 210", "owig_1968 § 36"),
      ("sgb_9_2018 § 238", "owig_1968 § 36"),
      ("sortschg_1985 § 40", "owig_1968 § 36"),
      ("sprengg_1976 § 41", "owig_1968 § 36"),
      ("stberg § 76", "owig_1968 § 36"),
      ("stberg § 160", "owig_1968 § 36"),
      ("steinkohlefing § 7", "owig_1968 § 36"),
      ("strlschg § 194", "owig_1968 § 36"),
      ("strompbg § 43", "owig_1968 § 36"),
      ("strompbg § 48", "owig_1968 § 36"),
      ("stromstg § 14", "owig_1968 § 36"),
      ("stug § 45", "owig_1968 § 36"),
      ("stvg § 26", "owig_1968 § 36"),
      ("stvg § 26", "owig_1968 § 36"),
      ("sug § 39", "owig_1968 § 36"),
      ("svg_2025 § 107", "owig_1968 § 36"),
      ("tabstg_2009 § 37", "owig_1968 § 36"),
      ("terroibg § 6", "owig_1968 § 36"),
      ("tfg § 32", "owig_1968 § 36"),
      ("tierhaltkennzg § 38", "owig_1968 § 36"),
      ("tkg_2021 § 228", "owig_1968 § 36"),
      ("tpg § 20", "owig_1968 § 36"),
      ("trzollg § 26", "owig_1968 § 36"),
      ("ttdsg § 28", "owig_1968 § 36"),
      ("tvg § 7", "owig_1968 § 36"),
      ("uhvorschg § 10", "owig_1968 § 36"),
      ("uklag § 16", "owig_1968 § 36"),
      ("usg_2020 § 30", "owig_1968 § 36"),
      ("ustg_1980 § 26a", "owig_1968 § 36"),
      ("uwg_2004 § 19", "owig_1968 § 36"),
      ("uwg_2004 § 20", "owig_1968 § 36"),
      ("vag_2016 § 333", "owig_1968 § 36"),
      ("vdg § 19", "owig_1968 § 36"),
      ("verbrverbg § 6", "owig_1968 § 36"),
      ("verklg § 15", "owig_1968 § 36"),
      ("verksig § 29", "owig_1968 § 36"),
      ("verkstatg § 31", "owig_1968 § 36"),
      ("vermanlg § 29", "owig_1968 § 36"),
      ("vermanlg § 30", "owig_1968 § 36"),
      ("verpackdg § 66", "owig_1968 § 36"),
      ("verstromg_3 § 15", "owig_1968 § 36"),
      ("vrg § 13", "owig_1968 § 36"),
      ("vsbg § 41", "owig_1968 § 36"),
      ("vudat-dv § 4a", "owig_1968 § 36"),
      ("waffg_2002 § 53", "owig_1968 § 36"),
      ("wastrg § 50", "owig_1968 § 36"),
      ("wehrpflg § 45", "owig_1968 § 36"),
      ("wildtart_bkg Art. 4", "owig_1968 § 36"),
      ("windseeg § 100", "owig_1968 § 36"),
      ("wipro § 133d", "owig_1968 § 36"),
      ("wisig_1965 § 21", "owig_1968 § 36"),
      ("wogg § 37", "owig_1968 § 36"),
      ("wp_g § 61", "owig_1968 § 36"),
      ("wphg § 121", "owig_1968 § 36"),
      ("wpig § 83", "owig_1968 § 36"),
      ("wppg § 24", "owig_1968 § 36"),
      ("wppg § 24a", "owig_1968 § 36"),
      ("wrmg § 15", "owig_1968 § 36"),
      ("wv_gelabkg Art. 4", "owig_1968 § 36"),
      ("zag_2018 § 64", "owig_1968 § 36"),
      ("zfdg_2021 § 106", "owig_1968 § 36"),
      ("zkg § 53", "owig_1968 § 36"),
      ("zollvg § 31", "owig_1968 § 36"),
      ("zsg § 30", "owig_1968 § 36"),
      ("zvsg § 2", "owig_1968 § 36")] := by decide +kernel

end LeanRecht.Certs.CI_SYNTHETISCH_ci_lint_Szenario_2_a015d265
