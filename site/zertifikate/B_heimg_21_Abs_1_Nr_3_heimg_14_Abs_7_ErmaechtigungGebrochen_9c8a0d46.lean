-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `heimg:§ 21 Abs. 1 Nr. 3->heimg:§ 14 Abs. 7#ErmaechtigungGebrochen`

HeimG § 21 Abs. 1 Nr. 3 verweist auf § 14 Abs. 7 heimg – Ziel zielAufgehoben

* Kategorie: `ErmaechtigungGebrochen`, Konfidenz: hoch
* Fundtext: „§ 14 Abs. 7“
* Quelle: `data/gii/xml/heimg/BJNR018730974.xml` (SHA-256 `3e09376bc9f6f71511bdfb9dd276650463d0e602d8f42573edc9a189ac06d815`), Bytes [45375, 45671)
* Fassung: Neuf: Neugefasst durch Bek. v. 5.11.2001 I 2970;
* Ziel: HeimG § 14 hat: (1); (2) Nr. 1,2,3,4(w); (3); (4) weggefallen; (5); (6); (7) weggefallen; (8) weggefallen
* Gegenbeleg: .keiner
-/

namespace LeanRecht.Certs.B_heimg_21_Abs_1_Nr_3_heimg_14_Abs_7_ErmaechtigungGebrochen_9c8a0d46
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR018730974"
    giiSlug := "heimg"
    sourceSha256 := "3e09376bc9f6f71511bdfb9dd276650463d0e602d8f42573edc9a189ac06d815"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 5.11.2001 I 2970;"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht" },
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 3" },
      { enbez := "§ 4" },
      { enbez := "§ 5", status := .weggefallen },
      { enbez := "§ 6", status := .weggefallen },
      { enbez := "§ 7", status := .weggefallen },
      { enbez := "§ 8", status := .weggefallen },
      { enbez := "§ 9", status := .weggefallen },
      { enbez := "§ 10" },
      { enbez := "§ 11" },
      { enbez := "§ 12" },
      { enbez := "§ 13" },
      { enbez := "§ 14", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4", status := .weggefallen }] },
        { label := "3" },
        { label := "4", status := .weggefallen },
        { label := "5" },
        { label := "6" },
        { label := "7", status := .weggefallen },
        { label := "8", status := .weggefallen }] },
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
      { enbez := "§ 25a" },
      { enbez := "§ 26" },
      { enbez := "Anhang EV" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR018730974", giiSlug := "heimg", eli := none, jurabk := "HeimG", fassungStand := "Neuf: Neugefasst durch Bek. v. 5.11.2001 I 2970;", sourceSha256 := "3e09376bc9f6f71511bdfb9dd276650463d0e602d8f42573edc9a189ac06d815", einheit := "§ 21", pfad := { absatz := (some "1"), nummer := (some "3") }, byteSpan := (45375, 45671) },
    zitat := "entgegen § 14 Abs. 1 sich Geld- oder geldwerte Leistungen versprechen oder gewähren lässt oder einer nach § 14 Abs. 7 erlassenen Rechtsverordnung zuwiderhandelt, soweit diese für einen bestimmten Tatbestand auf diese Bußgeldvorschrift verweist.",
    zielSlug := "heimg", zielEinheit := "§ 14", zielPfad := { absatz := (some "7") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .rechtsgrund }

def zertifikat : Zertifikat :=
  { befundId := "heimg:§ 21 Abs. 1 Nr. 3->heimg:§ 14 Abs. 7#ErmaechtigungGebrochen", verweis := verweis, status := .zielAufgehoben,
    gegenbeleg := .keiner,
    hinweise := ["HeimG § 14 hat: (1); (2) Nr. 1,2,3,4(w); (3); (4) weggefallen; (5); (6); (7) weggefallen; (8) weggefallen"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielAufgehoben := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Certs.B_heimg_21_Abs_1_Nr_3_heimg_14_Abs_7_ErmaechtigungGebrochen_9c8a0d46
