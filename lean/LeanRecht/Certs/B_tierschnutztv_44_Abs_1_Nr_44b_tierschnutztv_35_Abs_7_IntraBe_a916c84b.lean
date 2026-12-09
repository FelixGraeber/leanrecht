-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `tierschnutztv:§ 44 Abs. 1 Nr. 44b->tierschnutztv:§ 35 Abs. 7#IntraBezugsnormGebrochen`

TierSchNutztV § 44 Abs. 1 Nr. 44b verweist auf § 35 Abs. 7 tierschnutztv – Ziel 
  zielFehltInVollstaendigemDokument

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 35 Absatz 7“
* Quelle: `data/gii/xml/tierschnutztv/BJNR275800001.xml` (SHA-256 `027d713cfe336b1f4ecfa5f00609d31074a36c64b9605141e3f43f28642ef16b`), Bytes [138678, 138881)
* Fassung: Neuf: Neugefasst durch Bek. v. 22.8.2006 I 2043;
* Ziel: TierSchNutztV § 35 hat: (1) Nr. 1,1a,2,3,4,5,6,7,8; (2); (3); (4) Nr. 1,2,3,4; (5)
* Gegenbeleg: .keiner
-/

namespace LeanRecht.Certs.B_tierschnutztv_44_Abs_1_Nr_44b_tierschnutztv_35_Abs_7_IntraBe_a916c84b
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR275800001"
    giiSlug := "tierschnutztv"
    sourceSha256 := "027d713cfe336b1f4ecfa5f00609d31074a36c64b9605141e3f43f28642ef16b"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 22.8.2006 I 2043;"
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
      { enbez := "§ 10" },
      { enbez := "§ 11" },
      { enbez := "§ 12" },
      { enbez := "§ 13" },
      { enbez := "§ 13a" },
      { enbez := "§ 13b", status := .weggefallen },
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
      { enbez := "§ 35", gliederungBekannt := true, absaetze := [
        { label := "1", nummern := [
          { label := "1" },
          { label := "1a" },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5" },
          { label := "6" },
          { label := "7" },
          { label := "8" }] },
        { label := "2" },
        { label := "3" },
        { label := "4", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" }] },
        { label := "5" }] },
      { enbez := "§ 35a" },
      { enbez := "§ 36" },
      { enbez := "§ 37" },
      { enbez := "§ 38", status := .weggefallen },
      { enbez := "§ 39", status := .weggefallen },
      { enbez := "§ 40", status := .weggefallen },
      { enbez := "§ 41", status := .weggefallen },
      { enbez := "§ 42", status := .weggefallen },
      { enbez := "§ 43", status := .weggefallen },
      { enbez := "§ 44" },
      { enbez := "§ 45" },
      { enbez := "§ 46", status := .weggefallen }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR275800001", giiSlug := "tierschnutztv", eli := none, jurabk := "TierSchNutztV", fassungStand := "Neuf: Neugefasst durch Bek. v. 22.8.2006 I 2043;", sourceSha256 := "027d713cfe336b1f4ecfa5f00609d31074a36c64b9605141e3f43f28642ef16b", einheit := "§ 44", pfad := { absatz := (some "1"), nummer := (some "44b") }, byteSpan := (138678, 138881) },
    zitat := "entgegen § 35 Absatz 7 nicht sicherstellt, dass eine dort genannte Person in den dort genannten Kenntnissen und Fertigkeiten angewiesen und angeleitet wird,",
    zielSlug := "tierschnutztv", zielEinheit := "§ 35", zielPfad := { absatz := (some "7") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "tierschnutztv:§ 44 Abs. 1 Nr. 44b->tierschnutztv:§ 35 Abs. 7#IntraBezugsnormGebrochen", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["TierSchNutztV § 35 hat: (1) Nr. 1,1a,2,3,4,5,6,7,8; (2); (3); (4) Nr. 1,2,3,4; (5)"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

/-! ## Gesetzesübergreifende Sanktionskette -/

def gesetzIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR012770972"
    giiSlug := "tierschg"
    sourceSha256 := "97f1c4bf8cf136d3e5646dfa27a911e8d8df0e7dce8729f48e4642db90b93c1c"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 18.5.2006 I 1206, 1313;"
    vollstaendig := true
    einheiten := [
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 2a" },
      { enbez := "§ 3" },
      { enbez := "§ 4" },
      { enbez := "§ 4a" },
      { enbez := "§ 4b" },
      { enbez := "§ 4c" },
      { enbez := "§ 5" },
      { enbez := "§ 6" },
      { enbez := "§ 6a" },
      { enbez := "§ 7" },
      { enbez := "§ 7a" },
      { enbez := "§ 8" },
      { enbez := "§ 8a" },
      { enbez := "§ 9" },
      { enbez := "§ 10" },
      { enbez := "§ 11" },
      { enbez := "§ 11a" },
      { enbez := "§ 11b" },
      { enbez := "§ 11c" },
      { enbez := "§ 12" },
      { enbez := "§ 13" },
      { enbez := "§ 13a" },
      { enbez := "§ 13b" },
      { enbez := "§ 14" },
      { enbez := "§ 15" },
      { enbez := "§ 15a" },
      { enbez := "§ 16" },
      { enbez := "§ 16a" },
      { enbez := "§ 16b" },
      { enbez := "§ 16c" },
      { enbez := "§ 16d" },
      { enbez := "§ 16e" },
      { enbez := "§ 16f" },
      { enbez := "§ 16g" },
      { enbez := "§ 16h" },
      { enbez := "§ 16i" },
      { enbez := "§ 16j" },
      { enbez := "§ 17" },
      { enbez := "§ 18", gliederungBekannt := true, absaetze := [
        { label := "1", nummern := [
          { label := "1" },
          { label := "2", status := .weggefallen },
          { label := "3", rueckverweisungsklausel := true, buchstaben := [{ label := "a" }, { label := "b" }] },
          { label := "4" },
          { label := "5" },
          { label := "5a" },
          { label := "6" },
          { label := "6a" },
          { label := "7" },
          { label := "8" },
          { label := "9", status := .weggefallen },
          { label := "9a" },
          { label := "10" },
          { label := "11" },
          { label := "12" },
          { label := "13", status := .weggefallen },
          { label := "14", status := .weggefallen },
          { label := "15", status := .weggefallen },
          { label := "16", status := .weggefallen },
          { label := "17" },
          { label := "18", status := .weggefallen },
          { label := "19", status := .weggefallen },
          { label := "20" },
          { label := "20a" },
          { label := "20b" },
          { label := "21", status := .weggefallen },
          { label := "21a" },
          { label := "22" },
          { label := "23" },
          { label := "24", status := .weggefallen },
          { label := "25" },
          { label := "25a" },
          { label := "26" },
          { label := "27", status := .weggefallen }] },
        { label := "2" },
        { label := "3", nummern := [
          { label := "1", rueckverweisungsklausel := true, buchstaben := [{ label := "a" }, { label := "b" }] },
          { label := "2", rueckverweisungsklausel := true, buchstaben := [{ label := "a" }, { label := "b" }] }] },
        { label := "4" }] },
      { enbez := "§ 18a" },
      { enbez := "§ 19" },
      { enbez := "§ 20" },
      { enbez := "§ 20a" },
      { enbez := "§ 21" },
      { enbez := "§ 21a" },
      { enbez := "§ 21b" },
      { enbez := "§ 21c", status := .weggefallen },
      { enbez := "§ 22" }] }

def rueckverweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR275800001", giiSlug := "tierschnutztv", eli := none, jurabk := "TierSchNutztV", fassungStand := "Neuf: Neugefasst durch Bek. v. 22.8.2006 I 2043;", sourceSha256 := "027d713cfe336b1f4ecfa5f00609d31074a36c64b9605141e3f43f28642ef16b", einheit := "§ 44", pfad := { absatz := (some "1") }, byteSpan := (127930, 139309) },
    zitat := "(1) Ordnungswidrig im Sinne des § 18 Abs. 1 Nr. 3 Buchstabe a des Tierschutzgesetzes handelt, wer vorsätzlich oder fahrlässig",
    zielSlug := "tierschg", zielEinheit := "§ 18", zielPfad := { absatz := (some "1"), nummer := (some "3"), buchstabe := (some "a") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

def kette : Sanktionskette :=
  { verordnung := zielIndex, gesetz := gesetzIndex, rueckverweis := rueckverweis,
    bezugsnorm := verweis }

set_option maxRecDepth 200000 in
theorem rueckverweis_status : pruefeVerweisIn gesetzIndex rueckverweis = .zielVorhanden := by decide

set_option maxRecDepth 200000 in
theorem klausel : klauselAnZiel gesetzIndex rueckverweis = true := by decide

set_option maxRecDepth 200000 in
theorem kette_status : pruefeSanktionsKette kette = (.bezugsnormGebrochen .zielFehltInVollstaendigemDokument) := by decide

end LeanRecht.Certs.B_tierschnutztv_44_Abs_1_Nr_44b_tierschnutztv_35_Abs_7_IntraBe_a916c84b
