-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `tierseuchschbmv:§ 41 Abs. 2 Nr. 11->tierseuchschbmv:§ 13 Abs. 5#IntraBezugsnormGebrochen`

TierSeuchSchBMV § 41 Abs. 2 Nr. 11 verweist auf § 13 Abs. 5 tierseuchschbmv – Ziel 
  zielAufgehoben

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 13 Absatz 5“
* Quelle: `data/gii/xml/tierseuchschbmv/BJNR024370992.xml` (SHA-256 `ffd8128e64898df5c4fd2924894b0ea21df9b6610f735f2db4b3c09f39ae8c33`), Bytes [136257, 136625)
* Fassung: Neuf: Neugefasst durch Bek. v. 6.4.2005 I 997;
* Ziel: TierSeuchSchBMV § 13 hat: (1); (2) Nr. 1,2; (3); (4); (5) weggefallen
* Gegenbeleg: .keiner
-/

namespace LeanRecht.Certs.B_tierseuchschbmv_41_Abs_2_Nr_11_tierseuchschbmv_13_Abs_5_Intr_11bc1b09
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR024370992"
    giiSlug := "tierseuchschbmv"
    sourceSha256 := "ffd8128e64898df5c4fd2924894b0ea21df9b6610f735f2db4b3c09f39ae8c33"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 6.4.2005 I 997;"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht" },
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 3" },
      { enbez := "§ 4" },
      { enbez := "§ 5" },
      { enbez := "§ 6" },
      { enbez := "§ 7" },
      { enbez := "§ 8" },
      { enbez := "§ 9" },
      { enbez := "§ 9a" },
      { enbez := "§ 9b" },
      { enbez := "§ 10" },
      { enbez := "§ 10a" },
      { enbez := "§ 11" },
      { enbez := "§ 12" },
      { enbez := "§ 13", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "3" },
        { label := "4" },
        { label := "5", status := .weggefallen }] },
      { enbez := "§ 13a" },
      { enbez := "§ 14" },
      { enbez := "§ 14a", status := .weggefallen },
      { enbez := "§ 14b", status := .weggefallen },
      { enbez := "§ 15" },
      { enbez := "§ 16" },
      { enbez := "§ 17" },
      { enbez := "§ 18" },
      { enbez := "§ 19" },
      { enbez := "§ 20" },
      { enbez := "§ 21" },
      { enbez := "§ 22" },
      { enbez := "§ 23" },
      { enbez := "§ 23a" },
      { enbez := "§ 24" },
      { enbez := "§ 24a" },
      { enbez := "§ 25" },
      { enbez := "§ 26" },
      { enbez := "§ 27" },
      { enbez := "§ 28", status := .weggefallen },
      { enbez := "§ 29" },
      { enbez := "§ 30" },
      { enbez := "§ 31" },
      { enbez := "§ 32" },
      { enbez := "§ 33" },
      { enbez := "§ 34" },
      { enbez := "§ 34a" },
      { enbez := "§ 35" },
      { enbez := "§ 36", status := .weggefallen },
      { enbez := "§ 36a" },
      { enbez := "§ 36b" },
      { enbez := "§ 37" },
      { enbez := "§ 37a" },
      { enbez := "§ 38" },
      { enbez := "§ 39" },
      { enbez := "§ 39a" },
      { enbez := "§ 40" },
      { enbez := "§ 41" },
      { enbez := "§ 42" },
      { enbez := "§ 43" },
      { enbez := "§ 43a", status := .weggefallen },
      { enbez := "§ 44" },
      { enbez := "Anlage 1" },
      { enbez := "Anlage 2" },
      { enbez := "Anlage 3" },
      { enbez := "Anlage 4" },
      { enbez := "Anlage 5" },
      { enbez := "Anlage 6" },
      { enbez := "Anlage 7" },
      { enbez := "Anlage 8" },
      { enbez := "Anlage 9" },
      { enbez := "Anlage 9a" },
      { enbez := "Anlage 9b" },
      { enbez := "Anlage 10" },
      { enbez := "Anlage 10a" },
      { enbez := "Anlage 11" },
      { enbez := "Anlage 12" },
      { enbez := "Anlage 13" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR024370992", giiSlug := "tierseuchschbmv", eli := none, jurabk := "TierSeuchSchBMV", fassungStand := "Neuf: Neugefasst durch Bek. v. 6.4.2005 I 997;", sourceSha256 := "ffd8128e64898df5c4fd2924894b0ea21df9b6610f735f2db4b3c09f39ae8c33", einheit := "§ 41", pfad := { absatz := (some "2"), nummer := (some "11") }, byteSpan := (136257, 136625) },
    zitat := "entgegen § 13 Absatz 5, auch in Verbindung mit § 23 Absatz 1, § 13a Absatz 1, auch in Verbindung mit § 23 Absatz 1 oder § 34a Absatz 1, oder § 14 Absatz 4, auch in Verbindung mit § 23 Absatz 3 oder Absatz 4, einen Hund, eine Katze, ein Frettchen, einen Affen, einen Halbaffen oder einen Fisch verbringt, einführt oder ausführt,",
    zielSlug := "tierseuchschbmv", zielEinheit := "§ 13", zielPfad := { absatz := (some "5") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "tierseuchschbmv:§ 41 Abs. 2 Nr. 11->tierseuchschbmv:§ 13 Abs. 5#IntraBezugsnormGebrochen", verweis := verweis, status := .zielAufgehoben,
    gegenbeleg := .keiner,
    hinweise := ["TierSeuchSchBMV § 13 hat: (1); (2) Nr. 1,2; (3); (4); (5) weggefallen"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielAufgehoben := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

/-! ## Gesetzesübergreifende Sanktionskette -/

def gesetzIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR132400013"
    giiSlug := "tiergesg"
    sourceSha256 := "13e6dc6ced2c4345c8c276cc07c060c82958a85f09b84d69bd75aba730bd5467"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 27.3.2026 I Nr. 93"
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
      { enbez := "§ 32", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2", nummern := [
          { label := "1" },
          { label := "2", status := .weggefallen },
          { label := "3", status := .weggefallen },
          { label := "4", rueckverweisungsklausel := true, buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d" }] },
          { label := "5" },
          { label := "6" },
          { label := "7" },
          { label := "8", rueckverweisungsklausel := true, buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d" }] }] },
        { label := "3" },
        { label := "4" }] },
      { enbez := "§ 33" },
      { enbez := "§ 34" },
      { enbez := "§ 35" },
      { enbez := "§ 36" },
      { enbez := "§ 37" },
      { enbez := "§ 38" },
      { enbez := "§ 39" },
      { enbez := "§ 39a" },
      { enbez := "§ 40", status := .weggefallen },
      { enbez := "§ 41" },
      { enbez := "§ 42", status := .weggefallen },
      { enbez := "§ 43" }] }

def rueckverweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR024370992", giiSlug := "tierseuchschbmv", eli := none, jurabk := "TierSeuchSchBMV", fassungStand := "Neuf: Neugefasst durch Bek. v. 6.4.2005 I 997;", sourceSha256 := "ffd8128e64898df5c4fd2924894b0ea21df9b6610f735f2db4b3c09f39ae8c33", einheit := "§ 41", pfad := { absatz := (some "2") }, byteSpan := (132280, 138726) },
    zitat := "(2) Ordnungswidrig im Sinne des § 32 Absatz 2 Nummer 4 Buchstabe d des Tiergesundheitsgesetzes handelt, wer vorsätzlich oder fahrlässig",
    zielSlug := "tiergesg", zielEinheit := "§ 32", zielPfad := { absatz := (some "2"), nummer := (some "4"), buchstabe := (some "d") },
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

end LeanRecht.Certs.B_tierseuchschbmv_41_Abs_2_Nr_11_tierseuchschbmv_13_Abs_5_Intr_11bc1b09
