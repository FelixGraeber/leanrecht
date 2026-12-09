-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `futtmv_1981:§ 40 Abs. 1 Nr. 1->futtmv_1981:§ 4#IntraBezugsnormGebrochen`

FuttMV 1981 § 40 Abs. 1 Nr. 1 verweist auf § 4 futtmv_1981 – Ziel zielAufgehoben

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 4 oder § 7“
* Quelle: `data/gii/xml/futtmv_1981/BJNR003520981.xml` (SHA-256 `99145bd26ac40bc910355c59af1ebb95c92a3ae5350b843e31f9a49738351a8d`), Bytes [75935, 76165)
* Fassung: Neuf: Neugefasst durch Bek. v. 29.08.2016 I 2004;
* Ziel: FuttMV 1981 § 4 ist weggefallen
* Gegenbeleg: (.uebergangsvorschrift "FuttMV 1981 § 50: (3) Auf Sachverhalte, die vor dem 24. Dezember 2020 entstanden sind, sind die §§ 2 und 4 Absatz 1, § 40 Absatz 2 Nummer 2 und die Anlage 1 in der bis zum 24. Dezember 2020 geltenden Fassung hinsichtlich der Verfolgung von Ordnungswidrigkeiten weiter anzuwenden.")
-/

namespace LeanRecht.Certs.B_futtmv_1981_40_Abs_1_Nr_1_futtmv_1981_4_IntraBezugsnormGebro_aecc6cd4
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR003520981"
    giiSlug := "futtmv_1981"
    sourceSha256 := "99145bd26ac40bc910355c59af1ebb95c92a3ae5350b843e31f9a49738351a8d"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 29.08.2016 I 2004;"
    vollstaendig := true
    einheiten := [
      { enbez := "§ 1" },
      { enbez := "§ 2", status := .weggefallen },
      { enbez := "§ 3", status := .weggefallen },
      { enbez := "§ 4", status := .weggefallen },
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
      { enbez := "§ 31", status := .weggefallen },
      { enbez := "§ 32", status := .weggefallen },
      { enbez := "§ 33", status := .weggefallen },
      { enbez := "§ 34", status := .weggefallen },
      { enbez := "§ 35", status := .weggefallen },
      { enbez := "§ 36", status := .weggefallen },
      { enbez := "§ 37", status := .weggefallen },
      { enbez := "§ 38", status := .weggefallen },
      { enbez := "§ 39" },
      { enbez := "§ 40" },
      { enbez := "§ 40a" },
      { enbez := "§ 41" },
      { enbez := "§ 42" },
      { enbez := "§ 43", status := .weggefallen },
      { enbez := "§ 44" },
      { enbez := "§ 45", status := .weggefallen },
      { enbez := "§ 46", status := .weggefallen },
      { enbez := "§ 46a" },
      { enbez := "§ 47" },
      { enbez := "§ 47a" },
      { enbez := "§ 48" },
      { enbez := "§ 49" },
      { enbez := "§ 49a" },
      { enbez := "§ 50" },
      { enbez := "§ 51" },
      { enbez := "Anlage 1", status := .weggefallen },
      { enbez := "Anlage 2" },
      { enbez := "Anlage 3" },
      { enbez := "Anlage 4" },
      { enbez := "Anlage 5", status := .weggefallen }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR003520981", giiSlug := "futtmv_1981", eli := none, jurabk := "FuttMV 1981", fassungStand := "Neuf: Neugefasst durch Bek. v. 29.08.2016 I 2004;", sourceSha256 := "99145bd26ac40bc910355c59af1ebb95c92a3ae5350b843e31f9a49738351a8d", einheit := "§ 40", pfad := { absatz := (some "1"), nummer := (some "1") }, byteSpan := (75935, 76165) },
    zitat := "entgegen § 4 oder § 7 ein dort genanntes Futtermittel in den Verkehr bringt, das nicht, nicht richtig, nicht vollständig oder nicht in der vorgeschriebenen Weise gekennzeichnet ist,",
    zielSlug := "futtmv_1981", zielEinheit := "§ 4", zielPfad := {},
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "futtmv_1981:§ 40 Abs. 1 Nr. 1->futtmv_1981:§ 4#IntraBezugsnormGebrochen", verweis := verweis, status := .zielAufgehoben,
    gegenbeleg := (.uebergangsvorschrift "FuttMV 1981 § 50: (3) Auf Sachverhalte, die vor dem 24. Dezember 2020 entstanden sind, sind die §§ 2 und 4 Absatz 1, § 40 Absatz 2 Nummer 2 und die Anlage 1 in der bis zum 24. Dezember 2020 geltenden Fassung hinsichtlich der Verfolgung von Ordnungswidrigkeiten weiter anzuwenden."),
    hinweise := ["FuttMV 1981 § 4 ist weggefallen"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielAufgehoben := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

/-! ## Gesetzesübergreifende Sanktionskette -/

def gesetzIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR261810005"
    giiSlug := "lfgb"
    sourceSha256 := "29151566fbce5c54df7006819c67856201fc13b8659c4171c82ad84b19909811"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 15.9.2021 I 4253, 2022 I 28;"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht", status := .unbekannt },
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 3" },
      { enbez := "§ 4" },
      { enbez := "§ 5" },
      { enbez := "§ 6", status := .weggefallen },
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
      { enbez := "§ 17a" },
      { enbez := "§ 18", status := .weggefallen },
      { enbez := "§ 19" },
      { enbez := "§ 20" },
      { enbez := "§ 21" },
      { enbez := "§ 22" },
      { enbez := "§ 23" },
      { enbez := "§ 23a" },
      { enbez := "§ 23b" },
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
      { enbez := "§ 38a" },
      { enbez := "§ 38b" },
      { enbez := "§ 39" },
      { enbez := "§ 39a" },
      { enbez := "§ 40" },
      { enbez := "§ 41", status := .weggefallen },
      { enbez := "§ 42" },
      { enbez := "§ 43" },
      { enbez := "§ 43a" },
      { enbez := "§ 44" },
      { enbez := "§ 44a" },
      { enbez := "§ 45" },
      { enbez := "§ 46" },
      { enbez := "§ 47" },
      { enbez := "§ 48" },
      { enbez := "§ 49" },
      { enbez := "§ 49a" },
      { enbez := "§ 50" },
      { enbez := "§ 51" },
      { enbez := "§ 52" },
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
      { enbez := "§ 59" },
      { enbez := "§ 60", gliederungBekannt := true, absaetze := [
        { label := "1", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "2", nummern := [
          { label := "1", status := .weggefallen },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5" },
          { label := "6" },
          { label := "7" },
          { label := "8" },
          { label := "9" },
          { label := "10" },
          { label := "11" },
          { label := "12" },
          { label := "13" },
          { label := "14", status := .weggefallen },
          { label := "15", status := .weggefallen },
          { label := "16", status := .weggefallen },
          { label := "17", status := .weggefallen },
          { label := "18" },
          { label := "19" },
          { label := "20" },
          { label := "21" },
          { label := "22" },
          { label := "22a" },
          { label := "23" },
          { label := "24" },
          { label := "25" },
          { label := "26", rueckverweisungsklausel := true, buchstaben := [{ label := "a" }, { label := "b" }] }] },
        { label := "3", nummern := [
          { label := "1", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d" }, { label := "e" }, { label := "f" }, { label := "g" }, { label := "h" }, { label := "i" }] },
          { label := "2" },
          { label := "3", buchstaben := [{ label := "a" }, { label := "b" }] }] },
        { label := "4", nummern := [
          { label := "1", rueckverweisungsklausel := true, buchstaben := [{ label := "a" }, { label := "b" }] },
          { label := "2", rueckverweisungsklausel := true, buchstaben := [{ label := "a" }, { label := "b" }] }] },
        { label := "5", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" }] }] },
      { enbez := "§ 61" },
      { enbez := "§ 62" },
      { enbez := "§ 63", status := .weggefallen },
      { enbez := "§ 64" },
      { enbez := "§ 65" },
      { enbez := "§ 66" },
      { enbez := "§ 67" },
      { enbez := "§ 68" },
      { enbez := "§ 69" },
      { enbez := "§ 70" },
      { enbez := "§ 71" },
      { enbez := "§ 72" },
      { enbez := "§ 73", status := .weggefallen },
      { enbez := "§ 74" },
      { enbez := "§ 75" }] }

def rueckverweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR003520981", giiSlug := "futtmv_1981", eli := none, jurabk := "FuttMV 1981", fassungStand := "Neuf: Neugefasst durch Bek. v. 29.08.2016 I 2004;", sourceSha256 := "99145bd26ac40bc910355c59af1ebb95c92a3ae5350b843e31f9a49738351a8d", einheit := "§ 40", pfad := { absatz := (some "1") }, byteSpan := (75730, 78667) },
    zitat := "(1) Ordnungswidrig im Sinne des § 60 Absatz 2 Nummer 26 Buchstabe a des Lebensmittel- und Futtermittelgesetzbuches handelt, wer vorsätzlich oder fahrlässig",
    zielSlug := "lfgb", zielEinheit := "§ 60", zielPfad := { absatz := (some "2"), nummer := (some "26"), buchstabe := (some "a") },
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

end LeanRecht.Certs.B_futtmv_1981_40_Abs_1_Nr_1_futtmv_1981_4_IntraBezugsnormGebro_aecc6cd4
