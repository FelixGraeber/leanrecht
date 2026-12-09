-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `enefg:§ 19 Abs. 1 Nr. 3->enefg:§ 9 Abs. 2 Satz 1#IntraBezugsnormGebrochen`

EnEfG § 19 Abs. 1 Nr. 3 verweist auf § 9 Abs. 2 Satz 1 enefg – Ziel 
  zielFehltInVollstaendigemDokument

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 9 Absatz 2 Satz 1“
* Quelle: `data/gii/xml/enefg/BJNR1350B0023.xml` (SHA-256 `d8da24fa6c8cf6cf3a8d125e2cb9322e4f6ef40254fa01077fb8ede486085391`), Bytes [62427, 62593)
* Fassung: builddate 20260506175431
* Ziel: EnEfG § 9 hat: ungezählt Nr. 1,2,3
* Gegenbeleg: .keiner
-/

namespace LeanRecht.Certs.B_enefg_19_Abs_1_Nr_3_enefg_9_Abs_2_Satz_1_IntraBezugsnormGebr_5e39e293
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR1350B0023"
    giiSlug := "enefg"
    sourceSha256 := "d8da24fa6c8cf6cf3a8d125e2cb9322e4f6ef40254fa01077fb8ede486085391"
    fassungStand := "builddate 20260506175431"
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
      { enbez := "§ 9", gliederungBekannt := true, absaetze := [
        { label := "", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" }] }] },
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
      { enbez := "Anlage 1" },
      { enbez := "Anlage 2" },
      { enbez := "Anlage 3" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR1350B0023", giiSlug := "enefg", eli := none, jurabk := "EnEfG", fassungStand := "builddate 20260506175431", sourceSha256 := "d8da24fa6c8cf6cf3a8d125e2cb9322e4f6ef40254fa01077fb8ede486085391", einheit := "§ 19", pfad := { absatz := (some "1"), nummer := (some "3") }, byteSpan := (62427, 62593) },
    zitat := "entgegen § 9 Absatz 2 Satz 1 einen Umsetzungsplan nicht, nicht richtig, nicht vollständig oder nicht rechtzeitig bestätigen lässt,",
    zielSlug := "enefg", zielEinheit := "§ 9", zielPfad := { absatz := (some "2"), satzHeuristik := (some "1") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "enefg:§ 19 Abs. 1 Nr. 3->enefg:§ 9 Abs. 2 Satz 1#IntraBezugsnormGebrochen", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["EnEfG § 9 hat: ungezählt Nr. 1,2,3"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Certs.B_enefg_19_Abs_1_Nr_3_enefg_9_Abs_2_Satz_1_IntraBezugsnormGebr_5e39e293
