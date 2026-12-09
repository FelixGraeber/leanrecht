-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `pangv_2022:§ 20 Nr. 1->pangv_2022:§ 18#IntraBezugsnormGebrochen`

PAngV 2022 § 20 Nr. 1 verweist auf § 18 pangv_2022 – Ziel zielAufgehoben

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 18“
* Quelle: `data/gii/xml/pangv_2022/BJNR492110021.xml` (SHA-256 `45d7719009286003f2be9494143159f56fc129a24d480d4c72f493d0f1e8e43c`), Bytes [44413, 45024)
* Fassung: Stand: Zuletzt geändert durch Art. 3 G v. 19.10.2026 I Nr. 314
* Ziel: PAngV 2022 § 18 ist weggefallen
* Gegenbeleg: .keiner
-/

namespace LeanRecht.Certs.B_pangv_2022_20_Nr_1_pangv_2022_18_IntraBezugsnormGebrochen_a11de7e1
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR492110021"
    giiSlug := "pangv_2022"
    sourceSha256 := "45d7719009286003f2be9494143159f56fc129a24d480d4c72f493d0f1e8e43c"
    fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 19.10.2026 I Nr. 314"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht", status := .unbekannt },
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
      { enbez := "§ 18", status := .weggefallen },
      { enbez := "§ 19" },
      { enbez := "§ 20" },
      { enbez := "Anlage" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR492110021", giiSlug := "pangv_2022", eli := none, jurabk := "PAngV 2022", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 19.10.2026 I Nr. 314", sourceSha256 := "45d7719009286003f2be9494143159f56fc129a24d480d4c72f493d0f1e8e43c", einheit := "§ 20", pfad := { nummer := (some "1") }, byteSpan := (44413, 45024) },
    zitat := "… mit Absatz 3, entgegen § 13 Absatz 1 Satz 1 oder Absatz 4, § 14 Absatz 1, 2 oder 3, § 15 Absatz 1 Satz 1, § 17 Absatz 2 Satz 1, auch in Verbindung mit Absatz 3, oder entgegen § 18 eine Angabe oder Auszeichnung nicht, nicht richtig oder nicht vollständig macht,",
    zielSlug := "pangv_2022", zielEinheit := "§ 18", zielPfad := {},
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "pangv_2022:§ 20 Nr. 1->pangv_2022:§ 18#IntraBezugsnormGebrochen", verweis := verweis, status := .zielAufgehoben,
    gegenbeleg := .keiner,
    hinweise := ["PAngV 2022 § 18 ist weggefallen"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielAufgehoben := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

/-! ## Gesetzesübergreifende Sanktionskette -/

def gesetzIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR001750954"
    giiSlug := "wistrg_1954"
    sourceSha256 := "1e0b516cc9ea70415d17fad0e4520523bb48ec7383b0268a1a2eb66ace276945"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 3.6.1975 I 1313;"
    vollstaendig := true
    einheiten := [
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 3", gliederungBekannt := true, absaetze := [
        { label := "1", rueckverweisungsklausel := true, nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" }] },
        { label := "2" }] },
      { enbez := "§ 4" },
      { enbez := "§ 5" },
      { enbez := "§ 6" },
      { enbez := "§ 7" },
      { enbez := "§ 8" },
      { enbez := "§ 9" },
      { enbez := "§ 10" },
      { enbez := "§ 11" },
      { enbez := "§ 12", status := .weggefallen },
      { enbez := "§ 13" },
      { enbez := "§ 14", status := .weggefallen },
      { enbez := "§ 15", status := .weggefallen },
      { enbez := "§ 16" },
      { enbez := "§ 17", status := .weggefallen },
      { enbez := "§ 18", status := .weggefallen },
      { enbez := "§ 19", status := .weggefallen },
      { enbez := "§ 20", status := .weggefallen },
      { enbez := "§ 21" },
      { enbez := "§ 21a", status := .weggefallen },
      { enbez := "§ 22", status := .weggefallen },
      { enbez := "§ 23" }] }

def rueckverweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR492110021", giiSlug := "pangv_2022", eli := none, jurabk := "PAngV 2022", fassungStand := "Stand: Zuletzt geändert durch Art. 3 G v. 19.10.2026 I Nr. 314", sourceSha256 := "45d7719009286003f2be9494143159f56fc129a24d480d4c72f493d0f1e8e43c", einheit := "§ 20", pfad := {}, byteSpan := (44246, 45694) },
    zitat := "Ordnungswidrig im Sinne des § 3 Absatz 1 Satz 1 Nummer 2 des Wirtschaftsstrafgesetzes 1954 handelt, wer vorsätzlich oder fahrlässig",
    zielSlug := "wistrg_1954", zielEinheit := "§ 3", zielPfad := { absatz := (some "1"), satzHeuristik := (some "1"), nummer := (some "2") },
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

end LeanRecht.Certs.B_pangv_2022_20_Nr_1_pangv_2022_18_IntraBezugsnormGebrochen_a11de7e1
