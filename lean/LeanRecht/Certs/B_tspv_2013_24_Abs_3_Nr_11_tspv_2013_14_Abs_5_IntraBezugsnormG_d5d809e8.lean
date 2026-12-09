-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `tspv_2013:§ 24 Abs. 3 Nr. 11->tspv_2013:§ 14 Abs. 5#IntraBezugsnormGebrochen`

TspV 2013 § 24 Abs. 3 Nr. 11 verweist auf § 14 Abs. 5 tspv_2013 – Ziel 
  zielFehltInVollstaendigemDokument

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 14 Absatz 5“
* Quelle: `data/gii/xml/tspv_2013/BJNR703310013.xml` (SHA-256 `906cb814976ce68426192f33efd07ce0f329972ef59c1c3604ceb3ba34f15ce7`), Bytes [46816, 46932)
* Fassung: Stand: Zuletzt geändert durch Art. 3 V v. 22.9.2022 I 1518
* Ziel: TspV 2013 § 14 hat: (1); (2); (3); (4)
* Gegenbeleg: .keiner
-/

namespace LeanRecht.Certs.B_tspv_2013_24_Abs_3_Nr_11_tspv_2013_14_Abs_5_IntraBezugsnormG_d5d809e8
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
      { enbez := "§ 14", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2" },
        { label := "3" },
        { label := "4" }] },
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
      { enbez := "§ 26" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR703310013", giiSlug := "tspv_2013", eli := none, jurabk := "TspV 2013", fassungStand := "Stand: Zuletzt geändert durch Art. 3 V v. 22.9.2022 I 1518", sourceSha256 := "906cb814976ce68426192f33efd07ce0f329972ef59c1c3604ceb3ba34f15ce7", einheit := "§ 24", pfad := { absatz := (some "3"), nummer := (some "11") }, byteSpan := (46816, 46932) },
    zitat := "entgegen § 14 Absatz 5 das Verbot des Kitesurfens nicht beachtet oder",
    zielSlug := "tspv_2013", zielEinheit := "§ 14", zielPfad := { absatz := (some "5") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "tspv_2013:§ 24 Abs. 3 Nr. 11->tspv_2013:§ 14 Abs. 5#IntraBezugsnormGebrochen", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["TspV 2013 § 14 hat: (1); (2); (3); (4)"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Certs.B_tspv_2013_24_Abs_3_Nr_11_tspv_2013_14_Abs_5_IntraBezugsnormG_d5d809e8
