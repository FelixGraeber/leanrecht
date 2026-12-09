-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `tspv_2013:§ 24 Abs. 5 Nr. 10->tspv_2013:§ 23 Abs. 1 Nr. 1 Buchst. f#IntraBezugsnormGebrochen`

TspV 2013 § 24 Abs. 5 Nr. 10 verweist auf § 23 Abs. 1 Nr. 1 Buchst. f tspv_2013 – Ziel 
  zielFehltInVollstaendigemDokument

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 23 Absatz 1 Nummer 1 Buchstabe f“
* Quelle: `data/gii/xml/tspv_2013/BJNR703310013.xml` (SHA-256 `906cb814976ce68426192f33efd07ce0f329972ef59c1c3604ceb3ba34f15ce7`), Bytes [49941, 50149)
* Fassung: Stand: Zuletzt geändert durch Art. 3 V v. 22.9.2022 I 1518
* Ziel: TspV 2013 § 23 hat: (1) Nr. 1,2,3,4,5; (2); (3); (4) Nr. 1,2; (5); (6)
* Gegenbeleg: .keiner
-/

namespace LeanRecht.Certs.B_tspv_2013_24_Abs_5_Nr_10_tspv_2013_23_Abs_1_Nr_1_Buchst_f_In_66f6c1b7
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR703310013"
    giiSlug := "tspv_2013"
    sourceSha256 := "906cb814976ce68426192f33efd07ce0f329972ef59c1c3604ceb3ba34f15ce7"
    fassungStand := "Stand: Zuletzt geändert durch Art. 3 V v. 22.9.2022 I 1518"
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
      { enbez := "§ 23", gliederungBekannt := true, absaetze := [
        { label := "1", nummern := [
          { label := "1", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d" }, { label := "e" }] },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5" }] },
        { label := "2" },
        { label := "3" },
        { label := "4", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "5" },
        { label := "6" }] },
      { enbez := "§ 24" },
      { enbez := "§ 25" },
      { enbez := "§ 26" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR703310013", giiSlug := "tspv_2013", eli := none, jurabk := "TspV 2013", fassungStand := "Stand: Zuletzt geändert durch Art. 3 V v. 22.9.2022 I 1518", sourceSha256 := "906cb814976ce68426192f33efd07ce0f329972ef59c1c3604ceb3ba34f15ce7", einheit := "§ 24", pfad := { absatz := (some "5"), nummer := (some "10") }, byteSpan := (49941, 50149) },
    zitat := "entgegen § 23 Absatz 1 Nummer 1 Buchstabe f nicht sicherstellt, dass die Vorschriften über das Wasserskilaufen nach § 14 Absatz 1, 3 oder 4 eingehalten werden,",
    zielSlug := "tspv_2013", zielEinheit := "§ 23", zielPfad := { absatz := (some "1"), nummer := (some "1"), buchstabe := (some "f") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "tspv_2013:§ 24 Abs. 5 Nr. 10->tspv_2013:§ 23 Abs. 1 Nr. 1 Buchst. f#IntraBezugsnormGebrochen", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["TspV 2013 § 23 hat: (1) Nr. 1,2,3,4,5; (2); (3); (4) Nr. 1,2; (5); (6)"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Certs.B_tspv_2013_24_Abs_5_Nr_10_tspv_2013_23_Abs_1_Nr_1_Buchst_f_In_66f6c1b7
