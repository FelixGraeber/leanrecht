-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `seelotg:§ 47 Abs. 1 Nr. 7->seelotg:§ 4 Nr. 5#ErmaechtigungGebrochen`

SeelotG § 47 Abs. 1 Nr. 7 verweist auf § 4 Nr. 5 seelotg – Ziel 
  zielFehltInVollstaendigemDokument

* Kategorie: `ErmaechtigungGebrochen`, Konfidenz: hoch
* Fundtext: „§ 4 Nr. 4 oder Nr. 5, § 5 Abs. 1 Nr. 3 oder 5 oder § 43 Nr. 3 oder 5“
* Quelle: `data/gii/xml/seelotg/BJNR210350954.xml` (SHA-256 `71a4b9520cb22fc699bd9b2dd3307140bdc5274caea73a02c4ab750b0ce2e426`), Bytes [67475, 67819)
* Fassung: Neuf: Neugefasst durch Bek. v. 13.9.1984 I 1213;
* Ziel: SeelotG § 4 hat: ungezählt Nr. 1,2,3,4
* Gegenbeleg: .keiner
-/

namespace LeanRecht.Certs.B_seelotg_47_Abs_1_Nr_7_seelotg_4_Nr_5_ErmaechtigungGebrochen_611dc2e7
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR210350954"
    giiSlug := "seelotg"
    sourceSha256 := "71a4b9520cb22fc699bd9b2dd3307140bdc5274caea73a02c4ab750b0ce2e426"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 13.9.1984 I 1213;"
    vollstaendig := true
    einheiten := [
      { enbez := "§ 1" },
      { enbez := "§ 1a", status := .weggefallen },
      { enbez := "§ 2" },
      { enbez := "§ 3" },
      { enbez := "§ 4", gliederungBekannt := true, absaetze := [
        { label := "", nummern := [
          { label := "1", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d" }, { label := "e" }] },
          { label := "2" },
          { label := "3", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d" }, { label := "e" }, { label := "f" }] },
          { label := "4" }] }] },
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
      { enbez := "§ 30" },
      { enbez := "§ 31" },
      { enbez := "§ 32" },
      { enbez := "§ 33" },
      { enbez := "§ 34" },
      { enbez := "§ 35" },
      { enbez := "§ 36" },
      { enbez := "§ 37" },
      { enbez := "§ 38" },
      { enbez := "§ 39" },
      { enbez := "§ 40" },
      { enbez := "§ 41" },
      { enbez := "§ 42" },
      { enbez := "§ 43" },
      { enbez := "§ 44" },
      { enbez := "§ 45" },
      { enbez := "§ 46", status := .weggefallen },
      { enbez := "§ 47" },
      { enbez := "§ 48" },
      { enbez := "§ 49" },
      { enbez := "§ 50" },
      { enbez := "§ 51" },
      { enbez := "Anhang EV" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR210350954", giiSlug := "seelotg", eli := none, jurabk := "SeelotG", fassungStand := "Neuf: Neugefasst durch Bek. v. 13.9.1984 I 1213;", sourceSha256 := "71a4b9520cb22fc699bd9b2dd3307140bdc5274caea73a02c4ab750b0ce2e426", einheit := "§ 47", pfad := { absatz := (some "1"), nummer := (some "7") }, byteSpan := (67475, 67819) },
    zitat := "einer Rechtsverordnung nach § 4 Nr. 4 oder Nr. 5, § 5 Abs. 1 Nr. 3 oder 5 oder § 43 Nr. 3 oder 5 oder einer vollziehbaren Auflage auf Grund einer Rechtsverordnung nach § 43 Nr. 3 zuwiderhandelt, soweit die Rechtsverordnung für einen bestimmten Tatbestand auf diese Bußgeldvorschrift verweist.",
    zielSlug := "seelotg", zielEinheit := "§ 4", zielPfad := { nummer := (some "5") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .rechtsgrund }

def zertifikat : Zertifikat :=
  { befundId := "seelotg:§ 47 Abs. 1 Nr. 7->seelotg:§ 4 Nr. 5#ErmaechtigungGebrochen", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["SeelotG § 4 hat: ungezählt Nr. 1,2,3,4"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Certs.B_seelotg_47_Abs_1_Nr_7_seelotg_4_Nr_5_ErmaechtigungGebrochen_611dc2e7
