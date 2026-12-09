-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `schsihafv:§ 42 Nr. 13->schsihafv:§ 28 Abs. 3 Satz 1#IntraBezugsnormGebrochen`

SchSiHafV § 42 Nr. 13 verweist auf § 28 Abs. 3 Satz 1 schsihafv – Ziel zielAufgehoben

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 12 Absatz 1, § 26 Absatz 3 Satz 1, § 28 Absatz 3 Satz 1 oder § 29 Absatz 3 Satz 2“
* Quelle: `data/gii/xml/schsihafv/BJNR601700017.xml` (SHA-256 `87bda449e1e4c3b16ac908492ecd2d91c7cdb57504158d1dcadd064e0811a844`), Bytes [50990, 51161)
* Fassung: Stand: Zuletzt geändert durch Art. 1 V v. 30.9.2019 BAnz AT 16.10.2019 V1
* Ziel: SchSiHafV § 28 ist weggefallen
* Gegenbeleg: .keiner
-/

namespace LeanRecht.Certs.B_schsihafv_42_Nr_13_schsihafv_28_Abs_3_Satz_1_IntraBezugsnorm_bf3619d1
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR601700017"
    giiSlug := "schsihafv"
    sourceSha256 := "87bda449e1e4c3b16ac908492ecd2d91c7cdb57504158d1dcadd064e0811a844"
    fassungStand := "Stand: Zuletzt geändert durch Art. 1 V v. 30.9.2019 BAnz AT 16.10.2019 V1"
    vollstaendig := true
    einheiten := [
      { enbez := "Eingangsformel" },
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
      { enbez := "§ 26", status := .weggefallen },
      { enbez := "§ 27", status := .weggefallen },
      { enbez := "§ 28", status := .weggefallen },
      { enbez := "§ 29", status := .weggefallen },
      { enbez := "§ 30", status := .weggefallen },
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
      { enbez := "§ 43" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR601700017", giiSlug := "schsihafv", eli := none, jurabk := "SchSiHafV", fassungStand := "Stand: Zuletzt geändert durch Art. 1 V v. 30.9.2019 BAnz AT 16.10.2019 V1", sourceSha256 := "87bda449e1e4c3b16ac908492ecd2d91c7cdb57504158d1dcadd064e0811a844", einheit := "§ 42", pfad := { nummer := (some "13") }, byteSpan := (50990, 51161) },
    zitat := "entgegen § 12 Absatz 1, § 26 Absatz 3 Satz 1, § 28 Absatz 3 Satz 1 oder § 29 Absatz 3 Satz 2 ein Fahrzeug oder ein Sportboot festmacht,",
    zielSlug := "schsihafv", zielEinheit := "§ 28", zielPfad := { absatz := (some "3"), satzHeuristik := (some "1") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "schsihafv:§ 42 Nr. 13->schsihafv:§ 28 Abs. 3 Satz 1#IntraBezugsnormGebrochen", verweis := verweis, status := .zielAufgehoben,
    gegenbeleg := .keiner,
    hinweise := ["SchSiHafV § 28 ist weggefallen"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielAufgehoben := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

/-! ## Gesetzesübergreifende Sanktionskette -/

def gesetzIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR201730968"
    giiSlug := "wastrg"
    sourceSha256 := "726401b9f247288dbaae101f4285cfd33674a3d11e715d51ede7fdeabf57f595"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 23.5.2007 I 962; 2008, 1980;"
    vollstaendig := true
    einheiten := [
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
      { enbez := "§ 14a" },
      { enbez := "§ 14b" },
      { enbez := "§ 14c", status := .weggefallen },
      { enbez := "§ 14d" },
      { enbez := "§ 14e" },
      { enbez := "§ 14f" },
      { enbez := "§ 15" },
      { enbez := "§ 16" },
      { enbez := "§ 17", status := .weggefallen },
      { enbez := "§ 18" },
      { enbez := "§ 18a" },
      { enbez := "§ 18b" },
      { enbez := "§ 19", status := .weggefallen },
      { enbez := "§ 20" },
      { enbez := "§ 21" },
      { enbez := "§ 22", status := .weggefallen },
      { enbez := "§ 23", status := .weggefallen },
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
      { enbez := "§ 39" },
      { enbez := "§ 40" },
      { enbez := "§ 41" },
      { enbez := "§ 42" },
      { enbez := "§ 43" },
      { enbez := "§ 44" },
      { enbez := "§ 45" },
      { enbez := "§ 46" },
      { enbez := "§ 47", status := .weggefallen },
      { enbez := "§ 48" },
      { enbez := "§ 49", status := .weggefallen },
      { enbez := "§ 50", gliederungBekannt := true, absaetze := [
        { label := "1", nummern := [
          { label := "1" },
          { label := "2", rueckverweisungsklausel := true },
          { label := "3" },
          { label := "4" },
          { label := "5", buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }] },
          { label := "6" },
          { label := "7" }] },
        { label := "2" },
        { label := "3" }] },
      { enbez := "§ 51" },
      { enbez := "§ 52", status := .weggefallen },
      { enbez := "§ 53", status := .weggefallen },
      { enbez := "§ 54", status := .weggefallen },
      { enbez := "§ 55", status := .weggefallen },
      { enbez := "§ 56" },
      { enbez := "§ 57", status := .weggefallen },
      { enbez := "§ 58", status := .weggefallen },
      { enbez := "§ 59" },
      { enbez := "Anlage 1" },
      { enbez := "Anlage 2" },
      { enbez := "Anlage 3" },
      { enbez := "Anhang EV" }] }

def rueckverweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR601700017", giiSlug := "schsihafv", eli := none, jurabk := "SchSiHafV", fassungStand := "Stand: Zuletzt geändert durch Art. 1 V v. 30.9.2019 BAnz AT 16.10.2019 V1", sourceSha256 := "87bda449e1e4c3b16ac908492ecd2d91c7cdb57504158d1dcadd064e0811a844", einheit := "§ 42", pfad := {}, byteSpan := (49088, 54661) },
    zitat := "Ordnungswidrig im Sinne des § 50 Absatz 1 Nummer 2 des Bundeswasserstraßengesetzes handelt, wer vorsätzlich oder fahrlässig",
    zielSlug := "wastrg", zielEinheit := "§ 50", zielPfad := { absatz := (some "1"), nummer := (some "2") },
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

end LeanRecht.Certs.B_schsihafv_42_Nr_13_schsihafv_28_Abs_3_Satz_1_IntraBezugsnorm_bf3619d1
