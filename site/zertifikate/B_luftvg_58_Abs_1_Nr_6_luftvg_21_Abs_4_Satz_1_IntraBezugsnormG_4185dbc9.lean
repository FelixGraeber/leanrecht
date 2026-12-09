-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `luftvg:§ 58 Abs. 1 Nr. 6->luftvg:§ 21 Abs. 4 Satz 1#IntraBezugsnormGebrochen`

LuftVG § 58 Abs. 1 Nr. 6 verweist auf § 21 Abs. 4 Satz 1 luftvg – Ziel zielAufgehoben

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 21 Abs. 1 oder 4 Satz 1 oder § 21a“
* Quelle: `data/gii/xml/luftvg/BJNR006810922.xml` (SHA-256 `3f2367ca48ec6a495d74dcf06eccc67fe871e47a98663f1039c1fff856c8c2b2`), Bytes [266881, 267037)
* Fassung: Neuf: Neugefasst durch Bek. v. 10.5.2007 I 698;
* Ziel: LuftVG § 21 hat: (1); (2); (3); (4) weggefallen
* Gegenbeleg: .keiner
-/

namespace LeanRecht.Certs.B_luftvg_58_Abs_1_Nr_6_luftvg_21_Abs_4_Satz_1_IntraBezugsnormG_4185dbc9
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR006810922"
    giiSlug := "luftvg"
    sourceSha256 := "3f2367ca48ec6a495d74dcf06eccc67fe871e47a98663f1039c1fff856c8c2b2"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 10.5.2007 I 698;"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht" },
      { enbez := "§ 1" },
      { enbez := "§ 1a" },
      { enbez := "§ 1b" },
      { enbez := "§ 1c" },
      { enbez := "§ 2" },
      { enbez := "§ 3" },
      { enbez := "§ 3a" },
      { enbez := "§ 4" },
      { enbez := "§ 4a" },
      { enbez := "§ 5" },
      { enbez := "§ 6" },
      { enbez := "§ 7" },
      { enbez := "§ 8" },
      { enbez := "§ 8a" },
      { enbez := "§ 9" },
      { enbez := "§ 10" },
      { enbez := "§ 10a" },
      { enbez := "§ 10b" },
      { enbez := "§ 10c" },
      { enbez := "§ 11" },
      { enbez := "§ 12" },
      { enbez := "§ 13" },
      { enbez := "§ 14" },
      { enbez := "§ 15" },
      { enbez := "§ 16" },
      { enbez := "§ 16a" },
      { enbez := "§ 17" },
      { enbez := "§ 18" },
      { enbez := "§ 18a" },
      { enbez := "§ 18b" },
      { enbez := "§ 19" },
      { enbez := "§ 19a" },
      { enbez := "§ 19b" },
      { enbez := "§ 19c" },
      { enbez := "§ 19d" },
      { enbez := "§ 19e" },
      { enbez := "§ 20" },
      { enbez := "§ 20a" },
      { enbez := "§ 20b" },
      { enbez := "§ 21", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2" },
        { label := "3" },
        { label := "4", status := .weggefallen }] },
      { enbez := "§ 21a" },
      { enbez := "§ 22" },
      { enbez := "§ 23" },
      { enbez := "§ 23a" },
      { enbez := "§ 23b" },
      { enbez := "§ 23c" },
      { enbez := "§ 24" },
      { enbez := "§ 25" },
      { enbez := "§ 26" },
      { enbez := "§ 26a" },
      { enbez := "§ 27" },
      { enbez := "§ 27a" },
      { enbez := "§ 27b" },
      { enbez := "§ 27c" },
      { enbez := "§ 27d" },
      { enbez := "§ 27e" },
      { enbez := "§ 27f" },
      { enbez := "§ 27g" },
      { enbez := "§ 28" },
      { enbez := "§ 28a" },
      { enbez := "§ 29" },
      { enbez := "§ 29a" },
      { enbez := "§ 29b" },
      { enbez := "§ 29c" },
      { enbez := "§ 29d", status := .weggefallen },
      { enbez := "§ 29e" },
      { enbez := "§ 30" },
      { enbez := "§ 30a" },
      { enbez := "§ 31" },
      { enbez := "§ 31a" },
      { enbez := "§ 31b" },
      { enbez := "§ 31c" },
      { enbez := "§ 31d" },
      { enbez := "§ 31e" },
      { enbez := "§ 31f" },
      { enbez := "§ 32" },
      { enbez := "§ 32a" },
      { enbez := "§ 32b" },
      { enbez := "§ 32c" },
      { enbez := "§ 32d" },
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
      { enbez := "§ 46" },
      { enbez := "§ 47" },
      { enbez := "§ 48" },
      { enbez := "§ 48a" },
      { enbez := "§ 48b" },
      { enbez := "§ 49" },
      { enbez := "§ 49a" },
      { enbez := "§ 49b" },
      { enbez := "§ 49c" },
      { enbez := "§ 50" },
      { enbez := "§ 51" },
      { enbez := "§ 52", status := .weggefallen },
      { enbez := "§ 53" },
      { enbez := "§ 54" },
      { enbez := "§ 55" },
      { enbez := "§ 56" },
      { enbez := "§ 57" },
      { enbez := "§ 57a" },
      { enbez := "§ 57b" },
      { enbez := "§ 57c" },
      { enbez := "§ 57d" },
      { enbez := "§ 58" },
      { enbez := "§ 58a" },
      { enbez := "§ 59" },
      { enbez := "§ 60" },
      { enbez := "§ 61", status := .weggefallen },
      { enbez := "§ 62" },
      { enbez := "§ 63" },
      { enbez := "§ 64" },
      { enbez := "§ 65" },
      { enbez := "§ 65a" },
      { enbez := "§ 65b" },
      { enbez := "§ 65c" },
      { enbez := "§ 66" },
      { enbez := "§ 66a" },
      { enbez := "§ 66b" },
      { enbez := "§ 67" },
      { enbez := "§ 68" },
      { enbez := "§ 69", status := .weggefallen },
      { enbez := "§ 70" },
      { enbez := "§ 71" },
      { enbez := "§ 72" },
      { enbez := "§ 73" },
      { enbez := "Anlage" },
      { enbez := "Anhang EV" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR006810922", giiSlug := "luftvg", eli := none, jurabk := "LuftVG", fassungStand := "Neuf: Neugefasst durch Bek. v. 10.5.2007 I 698;", sourceSha256 := "3f2367ca48ec6a495d74dcf06eccc67fe871e47a98663f1039c1fff856c8c2b2", einheit := "§ 58", pfad := { absatz := (some "1"), nummer := (some "6") }, byteSpan := (266881, 267037) },
    zitat := "entgegen § 21 Abs. 1 oder 4 Satz 1 oder § 21a ohne die erforderliche Genehmigung Fluglinienverkehr betreibt,",
    zielSlug := "luftvg", zielEinheit := "§ 21", zielPfad := { absatz := (some "4"), satzHeuristik := (some "1") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "luftvg:§ 58 Abs. 1 Nr. 6->luftvg:§ 21 Abs. 4 Satz 1#IntraBezugsnormGebrochen", verweis := verweis, status := .zielAufgehoben,
    gegenbeleg := .keiner,
    hinweise := ["LuftVG § 21 hat: (1); (2); (3); (4) weggefallen"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielAufgehoben := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Certs.B_luftvg_58_Abs_1_Nr_6_luftvg_21_Abs_4_Satz_1_IntraBezugsnormG_4185dbc9
