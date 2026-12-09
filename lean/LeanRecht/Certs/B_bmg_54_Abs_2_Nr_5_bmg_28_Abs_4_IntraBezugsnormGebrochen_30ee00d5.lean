-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `bmg:§ 54 Abs. 2 Nr. 5->bmg:§ 28 Abs. 4#IntraBezugsnormGebrochen`

BMG § 54 Abs. 2 Nr. 5 verweist auf § 28 Abs. 4 bmg – Ziel 
  zielFehltInVollstaendigemDokument

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: mittel
* Fundtext: „§ 19 Absatz 5 oder § 25 oder § 28 Absatz 4“
* Quelle: `data/gii/xml/bmg/BJNR108410013.xml` (SHA-256 `75157cce57e86da441a896a95da2a7299c7c4ec9acc8cebd62faaa502e53b2d3`), Bytes [140863, 141005)
* Fassung: Stand: Zuletzt geändert durch Art. 10 G v. 22.7.2026 I Nr. 222
* Ziel: BMG § 28 hat: (1); (2); (3)
* Gegenbeleg: .keiner
-/

namespace LeanRecht.Certs.B_bmg_54_Abs_2_Nr_5_bmg_28_Abs_4_IntraBezugsnormGebrochen_30ee00d5
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR108410013"
    giiSlug := "bmg"
    sourceSha256 := "75157cce57e86da441a896a95da2a7299c7c4ec9acc8cebd62faaa502e53b2d3"
    fassungStand := "Stand: Zuletzt geändert durch Art. 10 G v. 22.7.2026 I Nr. 222"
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
      { enbez := "§ 9", status := .weggefallen },
      { enbez := "§ 10" },
      { enbez := "§ 11" },
      { enbez := "§ 12" },
      { enbez := "§ 13" },
      { enbez := "§ 14" },
      { enbez := "§ 15" },
      { enbez := "§ 16" },
      { enbez := "§ 17" },
      { enbez := "§ 18" },
      { enbez := "§ 18a" },
      { enbez := "§ 19" },
      { enbez := "§ 20" },
      { enbez := "§ 21" },
      { enbez := "§ 22" },
      { enbez := "§ 23" },
      { enbez := "§ 23a" },
      { enbez := "§ 24" },
      { enbez := "§ 25" },
      { enbez := "§ 26" },
      { enbez := "§ 27" },
      { enbez := "§ 28", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2" },
        { label := "3" }] },
      { enbez := "§ 29" },
      { enbez := "§ 30" },
      { enbez := "§ 31" },
      { enbez := "§ 32" },
      { enbez := "§ 33" },
      { enbez := "§ 34" },
      { enbez := "§ 34a" },
      { enbez := "§ 35" },
      { enbez := "§ 36" },
      { enbez := "§ 37" },
      { enbez := "§ 38" },
      { enbez := "§ 39" },
      { enbez := "§ 40" },
      { enbez := "§ 41" },
      { enbez := "§ 42" },
      { enbez := "§ 43", status := .weggefallen },
      { enbez := "§ 44" },
      { enbez := "§ 45" },
      { enbez := "§ 46" },
      { enbez := "§ 47" },
      { enbez := "§ 48" },
      { enbez := "§ 49" },
      { enbez := "§ 50" },
      { enbez := "§ 51" },
      { enbez := "§ 52" },
      { enbez := "§ 53" },
      { enbez := "§ 54" },
      { enbez := "§ 55" },
      { enbez := "§ 56" },
      { enbez := "§ 57" },
      { enbez := "§ 58", status := .weggefallen }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR108410013", giiSlug := "bmg", eli := none, jurabk := "BMG", fassungStand := "Stand: Zuletzt geändert durch Art. 10 G v. 22.7.2026 I Nr. 222", sourceSha256 := "75157cce57e86da441a896a95da2a7299c7c4ec9acc8cebd62faaa502e53b2d3", einheit := "§ 54", pfad := { absatz := (some "2"), nummer := (some "5") }, byteSpan := (140863, 141005) },
    zitat := "einer vollziehbaren Anordnung nach § 19 Absatz 5 oder § 25 oder § 28 Absatz 4 zuwiderhandelt,",
    zielSlug := "bmg", zielEinheit := "§ 28", zielPfad := { absatz := (some "4") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "bmg:§ 54 Abs. 2 Nr. 5->bmg:§ 28 Abs. 4#IntraBezugsnormGebrochen", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["BMG § 28 hat: (1); (2); (3)"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Certs.B_bmg_54_Abs_2_Nr_5_bmg_28_Abs_4_IntraBezugsnormGebrochen_30ee00d5
