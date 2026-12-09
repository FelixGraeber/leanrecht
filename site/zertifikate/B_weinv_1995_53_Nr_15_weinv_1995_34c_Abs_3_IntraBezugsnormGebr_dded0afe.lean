-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `weinv_1995:§ 53 Nr. 15->weinv_1995:§ 34c Abs. 3#IntraBezugsnormGebrochen`

WeinV 1995 § 53 Nr. 15 verweist auf § 34c Abs. 3 weinv_1995 – Ziel 
  zielFehltInVollstaendigemDokument

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 34b, § 34c Absatz 1 oder 3 oder § 38 Absatz 4, 5 oder 6“
* Quelle: `data/gii/xml/weinv_1995/BJNR063010995.xml` (SHA-256 `40da4d19c707ab0fa223a711e0481b3a22130c2392fc585ae6e0319a9050d59b`), Bytes [159185, 159375)
* Fassung: Neuf: Neugefasst durch Bek. v. 21.4.2009 I 827;
* Ziel: WeinV 1995 § 34c hat: (1); (2)
* Gegenbeleg: .keiner
-/

namespace LeanRecht.Certs.B_weinv_1995_53_Nr_15_weinv_1995_34c_Abs_3_IntraBezugsnormGebr_dded0afe
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR063010995"
    giiSlug := "weinv_1995"
    sourceSha256 := "40da4d19c707ab0fa223a711e0481b3a22130c2392fc585ae6e0319a9050d59b"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 21.4.2009 I 827;"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht" },
      { enbez := "§ 1", status := .weggefallen },
      { enbez := "§ 2" },
      { enbez := "§ 2a", status := .weggefallen },
      { enbez := "§ 3" },
      { enbez := "§ 4" },
      { enbez := "§ 5" },
      { enbez := "§ 6" },
      { enbez := "§ 7", status := .weggefallen },
      { enbez := "§ 7a", status := .weggefallen },
      { enbez := "§ 8", status := .weggefallen },
      { enbez := "§ 9", status := .weggefallen },
      { enbez := "§ 10" },
      { enbez := "§ 10a" },
      { enbez := "§ 11" },
      { enbez := "§ 12", status := .weggefallen },
      { enbez := "§ 13" },
      { enbez := "§ 13a", status := .weggefallen },
      { enbez := "§ 14" },
      { enbez := "§ 15" },
      { enbez := "§ 16" },
      { enbez := "§ 16a", status := .weggefallen },
      { enbez := "§ 17", status := .weggefallen },
      { enbez := "§ 18" },
      { enbez := "§ 19" },
      { enbez := "§ 20" },
      { enbez := "§ 20a" },
      { enbez := "§ 21" },
      { enbez := "§ 22" },
      { enbez := "§ 23" },
      { enbez := "§ 24" },
      { enbez := "§ 25" },
      { enbez := "§ 26" },
      { enbez := "§ 27" },
      { enbez := "§ 28" },
      { enbez := "§ 28a" },
      { enbez := "§ 29" },
      { enbez := "§ 30" },
      { enbez := "§ 31" },
      { enbez := "§ 32" },
      { enbez := "§ 32a" },
      { enbez := "§ 33" },
      { enbez := "§ 33a" },
      { enbez := "§ 34" },
      { enbez := "§ 34a" },
      { enbez := "§ 34b" },
      { enbez := "§ 34c", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2" }] },
      { enbez := "§ 35", status := .weggefallen },
      { enbez := "§ 36" },
      { enbez := "§ 37" },
      { enbez := "§ 38" },
      { enbez := "§ 39" },
      { enbez := "§ 39a" },
      { enbez := "§ 40" },
      { enbez := "§ 41" },
      { enbez := "§ 42" },
      { enbez := "§ 43" },
      { enbez := "§ 44" },
      { enbez := "§ 45" },
      { enbez := "§ 46" },
      { enbez := "§ 46a" },
      { enbez := "§ 46b" },
      { enbez := "§ 47", status := .weggefallen },
      { enbez := "§ 48", status := .weggefallen },
      { enbez := "§ 49" },
      { enbez := "§ 50" },
      { enbez := "§ 51", status := .weggefallen },
      { enbez := "§ 52" },
      { enbez := "§ 53" },
      { enbez := "§ 54" },
      { enbez := "Anlage 1" },
      { enbez := "Anlage 2", status := .weggefallen },
      { enbez := "Anlage 3", status := .weggefallen },
      { enbez := "Anlage 4", status := .weggefallen },
      { enbez := "Anlage 5", status := .weggefallen },
      { enbez := "Anlage 6", status := .weggefallen },
      { enbez := "Anlage 7" },
      { enbez := "Anlage 7a" },
      { enbez := "Anlage 8", status := .weggefallen },
      { enbez := "Anlage 9" },
      { enbez := "Anlage 10" },
      { enbez := "Anlage 11" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR063010995", giiSlug := "weinv_1995", eli := none, jurabk := "WeinV 1995", fassungStand := "Neuf: Neugefasst durch Bek. v. 21.4.2009 I 827;", sourceSha256 := "40da4d19c707ab0fa223a711e0481b3a22130c2392fc585ae6e0319a9050d59b", einheit := "§ 53", pfad := { nummer := (some "15") }, byteSpan := (159185, 159375) },
    zitat := "entgegen § 34b, § 34c Absatz 1 oder 3 oder § 38 Absatz 4, 5 oder 6 eine Angabe, eine Bezeichnung oder einen Begriff verwendet oder gebraucht,",
    zielSlug := "weinv_1995", zielEinheit := "§ 34c", zielPfad := { absatz := (some "3") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "weinv_1995:§ 53 Nr. 15->weinv_1995:§ 34c Abs. 3#IntraBezugsnormGebrochen", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["WeinV 1995 § 34c hat: (1); (2)"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

/-! ## Gesetzesübergreifende Sanktionskette -/

def gesetzIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR146710994"
    giiSlug := "weing_1994"
    sourceSha256 := "095fd869e5f63a8a8b99d6d672c2ab98791121212aa91c791bf45cae75179546"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 18.1.2011 I 66;"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht" },
      { enbez := "§ 1" },
      { enbez := "§ 1a" },
      { enbez := "§ 2" },
      { enbez := "§ 3" },
      { enbez := "§ 3a" },
      { enbez := "§ 3b" },
      { enbez := "§ 4" },
      { enbez := "§ 5" },
      { enbez := "§ 6" },
      { enbez := "§ 6a" },
      { enbez := "§ 7" },
      { enbez := "§ 7a" },
      { enbez := "§ 7b" },
      { enbez := "§ 7c" },
      { enbez := "§ 7d" },
      { enbez := "§ 7e" },
      { enbez := "§ 7f" },
      { enbez := "§ 8" },
      { enbez := "§ 8a" },
      { enbez := "§ 8b", status := .weggefallen },
      { enbez := "§ 9" },
      { enbez := "§ 9a" },
      { enbez := "§ 10" },
      { enbez := "§ 11" },
      { enbez := "§ 12" },
      { enbez := "§ 13" },
      { enbez := "§ 14" },
      { enbez := "§ 15" },
      { enbez := "§ 16" },
      { enbez := "§ 16a" },
      { enbez := "§ 17" },
      { enbez := "§ 18", status := .weggefallen },
      { enbez := "§ 19" },
      { enbez := "§ 20" },
      { enbez := "§ 21" },
      { enbez := "§ 22" },
      { enbez := "§ 22a" },
      { enbez := "§ 22b" },
      { enbez := "§ 22c" },
      { enbez := "§ 22d" },
      { enbez := "§ 23" },
      { enbez := "§ 24" },
      { enbez := "§ 24a" },
      { enbez := "§ 25" },
      { enbez := "§ 26" },
      { enbez := "§ 26a" },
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
      { enbez := "§ 46" },
      { enbez := "§ 47" },
      { enbez := "§ 48" },
      { enbez := "§ 49" },
      { enbez := "§ 50", absaetze := [
        { label := "1", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "1a", status := .weggefallen },
        { label := "2", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3", status := .weggefallen },
          { label := "4", rueckverweisungsklausel := true },
          { label := "5" },
          { label := "6", rueckverweisungsklausel := true },
          { label := "6a" },
          { label := "7" },
          { label := "8" },
          { label := "9" },
          { label := "10" },
          { label := "10a" },
          { label := "11" },
          { label := "12", rueckverweisungsklausel := true },
          { label := "1" },
          { label := "2" },
          { label := "3" }] },
        { label := "3" }] },
      { enbez := "§ 51" },
      { enbez := "§ 52" },
      { enbez := "§ 52a" },
      { enbez := "§ 52b" },
      { enbez := "§ 53" },
      { enbez := "§ 54" },
      { enbez := "§ 55", status := .weggefallen },
      { enbez := "§ 56" },
      { enbez := "§ 57" },
      { enbez := "§ 57a" },
      { enbez := "§ 57b" },
      { enbez := "Anlage 1" },
      { enbez := "Anlage 2" }] }

def rueckverweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR063010995", giiSlug := "weinv_1995", eli := none, jurabk := "WeinV 1995", fassungStand := "Neuf: Neugefasst durch Bek. v. 21.4.2009 I 827;", sourceSha256 := "40da4d19c707ab0fa223a711e0481b3a22130c2392fc585ae6e0319a9050d59b", einheit := "§ 53", pfad := {}, byteSpan := (157015, 160824) },
    zitat := "Ordnungswidrig im Sinne des § 50 Absatz 2 Nummer 4 des Weingesetzes handelt, wer vorsätzlich oder fahrlässig",
    zielSlug := "weing_1994", zielEinheit := "§ 50", zielPfad := { absatz := (some "2"), nummer := (some "4") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rueckverweisung }

def kette : Sanktionskette :=
  { verordnung := zielIndex, gesetz := gesetzIndex, rueckverweis := rueckverweis,
    bezugsnorm := verweis }

set_option maxRecDepth 200000 in
theorem rueckverweis_status : pruefeVerweisIn gesetzIndex rueckverweis = .datenlageOffen := by decide

set_option maxRecDepth 200000 in
theorem klausel : klauselAnZiel gesetzIndex rueckverweis = true := by decide

set_option maxRecDepth 200000 in
theorem kette_status : pruefeSanktionsKette kette = (.bezugsnormGebrochen .zielFehltInVollstaendigemDokument) := by decide

end LeanRecht.Certs.B_weinv_1995_53_Nr_15_weinv_1995_34c_Abs_3_IntraBezugsnormGebr_dded0afe
