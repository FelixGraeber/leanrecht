-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `notsang:§ 28 Abs. 1 Nr. 2->notsang:§ 30 Abs. 2#IntraBezugsnormGebrochen`

NotSanG § 28 Abs. 1 Nr. 2 verweist auf § 30 Abs. 2 notsang – Ziel 
  zielFehltInVollstaendigemDokument

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 30 Absatz 2“
* Quelle: `data/gii/xml/notsang/BJNR134810013.xml` (SHA-256 `fb77496061aa8f9406850221cb92392d86986f359646fef85a93caa1ba9b40f3`), Bytes [61048, 61180)
* Fassung: Stand: Zuletzt geändert Art. 7c G v. 19.7.2023 I Nr. 197
* Ziel: NotSanG § 30 hat: ungezählt
* Gegenbeleg: .keiner
-/

namespace LeanRecht.Certs.B_notsang_28_Abs_1_Nr_2_notsang_30_Abs_2_IntraBezugsnormGebroc_0aa7ce70
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR134810013"
    giiSlug := "notsang"
    sourceSha256 := "fb77496061aa8f9406850221cb92392d86986f359646fef85a93caa1ba9b40f3"
    fassungStand := "Stand: Zuletzt geändert Art. 7c G v. 19.7.2023 I Nr. 197"
    vollstaendig := true
    einheiten := [
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 2a" },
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
      { enbez := "§ 30", gliederungBekannt := true, absaetze := [
        { label := "" }] },
      { enbez := "§ 31" },
      { enbez := "§ 32" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR134810013", giiSlug := "notsang", eli := none, jurabk := "NotSanG", fassungStand := "Stand: Zuletzt geändert Art. 7c G v. 19.7.2023 I Nr. 197", sourceSha256 := "fb77496061aa8f9406850221cb92392d86986f359646fef85a93caa1ba9b40f3", einheit := "§ 28", pfad := { absatz := (some "1"), nummer := (some "2") }, byteSpan := (61048, 61180) },
    zitat := "entgegen § 30 Absatz 2 die Berufsbezeichnung „Rettungsassistentin“ oder „Rettungsassistent“",
    zielSlug := "notsang", zielEinheit := "§ 30", zielPfad := { absatz := (some "2") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "notsang:§ 28 Abs. 1 Nr. 2->notsang:§ 30 Abs. 2#IntraBezugsnormGebrochen", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["NotSanG § 30 hat: ungezählt"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Certs.B_notsang_28_Abs_1_Nr_2_notsang_30_Abs_2_IntraBezugsnormGebroc_0aa7ce70
