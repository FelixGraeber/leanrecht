-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `tier-lmhv:§ 24 Abs. 3 Nr. 2->tier-lmhv:§ 12 Abs. 2 Satz 1#IntraBezugsnormGebrochen`

Tier-LMHV § 24 Abs. 3 Nr. 2 verweist auf § 12 Abs. 2 Satz 1 tier-lmhv – Ziel 
  zielFehltInVollstaendigemDokument

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 12 Absatz 2 Satz 1“
* Quelle: `data/gii/xml/tier-lmhv/BJNR182800007.xml` (SHA-256 `79f45b8d69ab89215f6a12d16a114a2600ca82417bd822011bb41118d1619ec7`), Bytes [67532, 67653)
* Fassung: Neuf: Neugefasst durch Bek. v. 18.4.2018 I 480, 619, 1844
* Ziel: Tier-LMHV § 12 hat: ungezählt
* Gegenbeleg: .keiner
-/

namespace LeanRecht.Certs.B_tier_lmhv_24_Abs_3_Nr_2_tier_lmhv_12_Abs_2_Satz_1_IntraBezug_b7e3486a
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR182800007"
    giiSlug := "tier-lmhv"
    sourceSha256 := "79f45b8d69ab89215f6a12d16a114a2600ca82417bd822011bb41118d1619ec7"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 18.4.2018 I 480, 619, 1844"
    vollstaendig := true
    einheiten := [
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 2a" },
      { enbez := "§ 2b" },
      { enbez := "§ 2c" },
      { enbez := "§ 3" },
      { enbez := "§ 4" },
      { enbez := "§ 4a" },
      { enbez := "§ 5" },
      { enbez := "§ 6" },
      { enbez := "§ 7" },
      { enbez := "§ 8" },
      { enbez := "§ 9" },
      { enbez := "§ 10" },
      { enbez := "§ 11", status := .weggefallen },
      { enbez := "§ 12", gliederungBekannt := true, absaetze := [
        { label := "" }] },
      { enbez := "§ 13" },
      { enbez := "§ 13a" },
      { enbez := "§ 14" },
      { enbez := "§ 15" },
      { enbez := "§ 16" },
      { enbez := "§ 16a" },
      { enbez := "§ 17" },
      { enbez := "§ 18" },
      { enbez := "§ 19" },
      { enbez := "§ 19a" },
      { enbez := "§ 20", status := .weggefallen },
      { enbez := "§ 20a" },
      { enbez := "§ 21" },
      { enbez := "§ 22" },
      { enbez := "§ 23" },
      { enbez := "§ 24" },
      { enbez := "§ 25", status := .weggefallen },
      { enbez := "Anlage 1" },
      { enbez := "Anlage 2" },
      { enbez := "Anlage 3" },
      { enbez := "Anlage 4" },
      { enbez := "Anlage 5" },
      { enbez := "Anlage 6" },
      { enbez := "Anlage 7" },
      { enbez := "Anlage 8" },
      { enbez := "Anlage 8a" },
      { enbez := "Anlage 8b" },
      { enbez := "Anlage 9" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR182800007", giiSlug := "tier-lmhv", eli := none, jurabk := "Tier-LMHV", fassungStand := "Neuf: Neugefasst durch Bek. v. 18.4.2018 I 480, 619, 1844", sourceSha256 := "79f45b8d69ab89215f6a12d16a114a2600ca82417bd822011bb41118d1619ec7", einheit := "§ 24", pfad := { absatz := (some "3"), nummer := (some "2") }, byteSpan := (67532, 67653) },
    zitat := "entgegen § 12 Absatz 2 Satz 1 Fleisch von Huftieren in den Verkehr bringt,",
    zielSlug := "tier-lmhv", zielEinheit := "§ 12", zielPfad := { absatz := (some "2"), satzHeuristik := (some "1") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "tier-lmhv:§ 24 Abs. 3 Nr. 2->tier-lmhv:§ 12 Abs. 2 Satz 1#IntraBezugsnormGebrochen", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["Tier-LMHV § 12 hat: ungezählt"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide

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
  { quelle := { bjnrDoknr := "BJNR182800007", giiSlug := "tier-lmhv", eli := none, jurabk := "Tier-LMHV", fassungStand := "Neuf: Neugefasst durch Bek. v. 18.4.2018 I 480, 619, 1844", sourceSha256 := "79f45b8d69ab89215f6a12d16a114a2600ca82417bd822011bb41118d1619ec7", einheit := "§ 24", pfad := { absatz := (some "3") }, byteSpan := (67206, 67948) },
    zitat := "(3) Ordnungswidrig im Sinne des § 60 Absatz 2 Nummer 26 Buchstabe b des Lebensmittel- und Futtermittelgesetzbuches handelt, wer vorsätzlich oder fahrlässig",
    zielSlug := "lfgb", zielEinheit := "§ 60", zielPfad := { absatz := (some "2"), nummer := (some "26"), buchstabe := (some "b") },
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

end LeanRecht.Certs.B_tier_lmhv_24_Abs_3_Nr_2_tier_lmhv_12_Abs_2_Satz_1_IntraBezug_b7e3486a
