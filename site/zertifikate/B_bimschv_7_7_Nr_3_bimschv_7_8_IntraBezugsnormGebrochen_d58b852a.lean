-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `bimschv_7:§ 7 Nr. 3->bimschv_7:§ 8#IntraBezugsnormGebrochen`

BImSchV 7 § 7 Nr. 3 verweist auf § 8 bimschv_7 – Ziel zielAufgehoben

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 4 oder § 8“
* Quelle: `data/gii/xml/bimschv_7/BJNR031330975.xml` (SHA-256 `fadaf7ed6d76713d6fd9d4adaa387261b015310a13568a78642893c279e81910`), Bytes [7060, 7245)
* Fassung: builddate 20260506175102
* Ziel: BImSchV 7 § 8 ist weggefallen
* Gegenbeleg: (.herausgeberHinweis "Kursivdruck „oder § 8“ – Fußnote: § 7 Nr. 3 Kursivdruck: Gegenstandslos")
-/

namespace LeanRecht.Certs.B_bimschv_7_7_Nr_3_bimschv_7_8_IntraBezugsnormGebrochen_d58b852a
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR031330975"
    giiSlug := "bimschv_7"
    sourceSha256 := "fadaf7ed6d76713d6fd9d4adaa387261b015310a13568a78642893c279e81910"
    fassungStand := "builddate 20260506175102"
    vollstaendig := true
    einheiten := [
      { enbez := "Eingangsformel" },
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 3" },
      { enbez := "§ 4" },
      { enbez := "§ 5" },
      { enbez := "§ 6" },
      { enbez := "§ 7" },
      { enbez := "§ 8", status := .weggefallen },
      { enbez := "§ 9" },
      { enbez := "§ 10" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR031330975", giiSlug := "bimschv_7", eli := none, jurabk := "BImSchV 7", fassungStand := "builddate 20260506175102", sourceSha256 := "fadaf7ed6d76713d6fd9d4adaa387261b015310a13568a78642893c279e81910", einheit := "§ 7", pfad := { nummer := (some "3") }, byteSpan := (7060, 7245) },
    zitat := "entgegen § 4 oder § 8 eine Anlage so betreibt, daß die zulässige Massenkonzentration an Staub in der Abluft überschritten wird.",
    zielSlug := "bimschv_7", zielEinheit := "§ 8", zielPfad := {},
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "bimschv_7:§ 7 Nr. 3->bimschv_7:§ 8#IntraBezugsnormGebrochen", verweis := verweis, status := .zielAufgehoben,
    gegenbeleg := (.herausgeberHinweis "Kursivdruck „oder § 8“ – Fußnote: § 7 Nr. 3 Kursivdruck: Gegenstandslos"),
    hinweise := ["BImSchV 7 § 8 ist weggefallen"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielAufgehoben := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

/-! ## Gesetzesübergreifende Sanktionskette -/

def gesetzIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR007210974"
    giiSlug := "bimschg"
    sourceSha256 := "6aafe9f4c40b53ec13d1b6d7875c3a36a6d390dd32da63d22d983f3839869b48"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 17.5.2013 I 1274; 2021, 123;"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht", status := .unbekannt },
      { enbez := "Inhaltsübersicht", status := .unbekannt },
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 3" },
      { enbez := "§ 4" },
      { enbez := "§ 5" },
      { enbez := "§ 6" },
      { enbez := "§ 7" },
      { enbez := "§ 7a" },
      { enbez := "§ 8" },
      { enbez := "§ 8a" },
      { enbez := "§ 9" },
      { enbez := "§ 10" },
      { enbez := "§ 10a" },
      { enbez := "§ 11" },
      { enbez := "§ 12" },
      { enbez := "§ 12a" },
      { enbez := "§ 13" },
      { enbez := "§ 14" },
      { enbez := "§ 14a" },
      { enbez := "§ 15" },
      { enbez := "§ 16" },
      { enbez := "§ 16a" },
      { enbez := "§ 16b" },
      { enbez := "§ 16c" },
      { enbez := "§ 17" },
      { enbez := "§ 18" },
      { enbez := "§ 19" },
      { enbez := "§ 20" },
      { enbez := "§ 21" },
      { enbez := "§ 22" },
      { enbez := "§ 23" },
      { enbez := "§ 23a" },
      { enbez := "§ 23b" },
      { enbez := "§ 23c" },
      { enbez := "§ 24" },
      { enbez := "§ 25" },
      { enbez := "§ 25a" },
      { enbez := "§ 26" },
      { enbez := "§ 27" },
      { enbez := "§ 28" },
      { enbez := "§ 29" },
      { enbez := "§ 29a" },
      { enbez := "§ 29b" },
      { enbez := "§ 29c" },
      { enbez := "§ 30" },
      { enbez := "§ 31" },
      { enbez := "§ 31a" },
      { enbez := "§ 31b" },
      { enbez := "§ 31c" },
      { enbez := "§ 31d" },
      { enbez := "§ 31m" },
      { enbez := "§ 32" },
      { enbez := "§ 33" },
      { enbez := "§ 34" },
      { enbez := "§ 35" },
      { enbez := "§ 36" },
      { enbez := "§ 37" },
      { enbez := "§ 37a" },
      { enbez := "§ 37b" },
      { enbez := "§ 37c" },
      { enbez := "§ 37d" },
      { enbez := "§ 37e" },
      { enbez := "§ 37f" },
      { enbez := "§ 37g" },
      { enbez := "§ 37h" },
      { enbez := "§ 37i" },
      { enbez := "§ 37j" },
      { enbez := "§ 37k" },
      { enbez := "§ 37l" },
      { enbez := "§ 37m" },
      { enbez := "§ 37n" },
      { enbez := "§ 38" },
      { enbez := "§ 39" },
      { enbez := "§ 40" },
      { enbez := "§ 41" },
      { enbez := "§ 42" },
      { enbez := "§ 43" },
      { enbez := "§ 44" },
      { enbez := "§ 45" },
      { enbez := "§ 46" },
      { enbez := "§ 46a" },
      { enbez := "§ 47" },
      { enbez := "§ 47a" },
      { enbez := "§ 47b" },
      { enbez := "§ 47c" },
      { enbez := "§ 47d" },
      { enbez := "§ 47e" },
      { enbez := "§ 47f" },
      { enbez := "§ 48" },
      { enbez := "§ 48a" },
      { enbez := "§ 48b" },
      { enbez := "§ 49" },
      { enbez := "§ 50" },
      { enbez := "§ 51" },
      { enbez := "§ 51a" },
      { enbez := "§ 51b" },
      { enbez := "§ 52" },
      { enbez := "§ 52a" },
      { enbez := "§ 52b" },
      { enbez := "§ 52c" },
      { enbez := "§ 53" },
      { enbez := "§ 54" },
      { enbez := "§ 55" },
      { enbez := "§ 56" },
      { enbez := "§ 57" },
      { enbez := "§ 58" },
      { enbez := "§ 58a" },
      { enbez := "§ 58b" },
      { enbez := "§ 58c" },
      { enbez := "§ 58d" },
      { enbez := "§ 58e" },
      { enbez := "§ 58f" },
      { enbez := "§ 59" },
      { enbez := "§ 60" },
      { enbez := "§ 61" },
      { enbez := "§ 62", gliederungBekannt := true, absaetze := [
        { label := "1", nummern := [
          { label := "1" },
          { label := "2", rueckverweisungsklausel := true },
          { label := "2a", rueckverweisungsklausel := true },
          { label := "3" },
          { label := "4" },
          { label := "4a" },
          { label := "5" },
          { label := "5a" },
          { label := "6" },
          { label := "7", rueckverweisungsklausel := true },
          { label := "7a" },
          { label := "8", rueckverweisungsklausel := true },
          { label := "9" },
          { label := "10" },
          { label := "11" },
          { label := "12" },
          { label := "13" }] },
        { label := "2", nummern := [
          { label := "1" },
          { label := "1a" },
          { label := "1b" },
          { label := "2" },
          { label := "3" },
          { label := "3a" },
          { label := "3b", rueckverweisungsklausel := true },
          { label := "4" },
          { label := "5" },
          { label := "6" },
          { label := "7" }] },
        { label := "3", nummern := [
          { label := "1", rueckverweisungsklausel := true, buchstaben := [{ label := "a" }, { label := "b" }] },
          { label := "2", rueckverweisungsklausel := true }] },
        { label := "4" },
        { label := "5" },
        { label := "6" }] },
      { enbez := "§ 62a" },
      { enbez := "§ 63" },
      { enbez := "§ 64" },
      { enbez := "§ 64a" },
      { enbez := "§ 65" },
      { enbez := "§ 66" },
      { enbez := "§ 67" },
      { enbez := "§ 67a" },
      { enbez := "§ 68" },
      { enbez := "§ 69" },
      { enbez := "§ 70" },
      { enbez := "§ 71" },
      { enbez := "§ 72" },
      { enbez := "§ 73" },
      { enbez := "Anlage 1" },
      { enbez := "Anlage 2" }] }

def rueckverweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR031330975", giiSlug := "bimschv_7", eli := none, jurabk := "BImSchV 7", fassungStand := "builddate 20260506175102", sourceSha256 := "fadaf7ed6d76713d6fd9d4adaa387261b015310a13568a78642893c279e81910", einheit := "§ 7", pfad := {}, byteSpan := (6391, 7255) },
    zitat := "Ordnungswidrig im Sinne des § 62 Abs. 1 Nr. 7 des Bundes-Immissionsschutzgesetzes handelt, wer vorsätzlich oder fahrlässig",
    zielSlug := "bimschg", zielEinheit := "§ 62", zielPfad := { absatz := (some "1"), nummer := (some "7") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

def kette : Sanktionskette :=
  { verordnung := zielIndex, gesetz := gesetzIndex, rueckverweis := rueckverweis,
    bezugsnorm := verweis }

set_option maxRecDepth 200000 in
theorem rueckverweis_status : pruefeVerweisIn gesetzIndex rueckverweis = .zielVorhanden := by decide

set_option maxRecDepth 200000 in
theorem klausel : klauselAnZiel gesetzIndex rueckverweis = true := by decide

set_option maxRecDepth 200000 in
theorem kette_status : pruefeSanktionsKette kette = (.bezugsnormGebrochen .zielAufgehoben) := by decide

end LeanRecht.Certs.B_bimschv_7_7_Nr_3_bimschv_7_8_IntraBezugsnormGebrochen_d58b852a
