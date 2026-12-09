-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `fev_2010:§ 75 Nr. 9->fev_2010:§ 10 Abs. 1 Nr. 5#IntraBezugsnormGebrochen`

FeV 2010 § 75 Nr. 9 verweist auf § 10 Abs. 1 Nr. 5 fev_2010 – Ziel 
  zielFehltInVollstaendigemDokument

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: mittel
* Fundtext: „§ 10 Absatz 1 Nummer 5, 7, 8 und 9, § 23 Absatz 2 Satz 1, § 28 Absatz 1 Satz 2, § 29 Absatz 1 Satz 6, § 46 Absatz 2, § 48a Absatz 2 Satz 1 oder § 74 Absatz 3“
* Quelle: `data/gii/xml/fev_2010/BJNR198000010.xml` (SHA-256 `d7b1c3ce1b1a228ae3060ce4c42d0879b8a082488e3d70a3f4743374de8f66a8`), Bytes [336531, 336790)
* Fassung: Stand: Zuletzt geändert durch Art. 3 V v. 12.8.2026 I Nr. 236
* Ziel: FeV 2010 § 10 hat: (1) Nr. 1,2; (2); (3); (4)
* Gegenbeleg: (.uebergangsvorschrift "FeV 2010 § 76: Zu den nachstehend bezeichneten Vorschriften gelten folgende Bestimmungen: 1. (weggefallen) 2. § 4 Absatz 1 Nummer 2 (Krankenfahrstühle) Inhaber einer Prüfbescheinigung für Krankenfahrstühle nach § 5 Absatz 4 dieser Verordnung in der bis zum 1. September 2002 geltenden Fassung sind berechtigt, motorisierte Krankenfahrstühle mit einer durch die Bauart bestimmten Höchstgeschwindigkeit von mehr als 1")
-/

namespace LeanRecht.Certs.B_fev_2010_75_Nr_9_fev_2010_10_Abs_1_Nr_5_IntraBezugsnormGebro_ffed4442
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR198000010"
    giiSlug := "fev_2010"
    sourceSha256 := "d7b1c3ce1b1a228ae3060ce4c42d0879b8a082488e3d70a3f4743374de8f66a8"
    fassungStand := "Stand: Zuletzt geändert durch Art. 3 V v. 12.8.2026 I Nr. 236"
    vollstaendig := true
    einheiten := [
      { enbez := "Eingangsformel" },
      { enbez := "Inhaltsübersicht", status := .unbekannt },
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 3" },
      { enbez := "§ 4" },
      { enbez := "§ 5" },
      { enbez := "§ 6" },
      { enbez := "§ 6a" },
      { enbez := "§ 6b" },
      { enbez := "§ 6c" },
      { enbez := "§ 7" },
      { enbez := "§ 8" },
      { enbez := "§ 9" },
      { enbez := "§ 10", gliederungBekannt := true, absaetze := [
        { label := "1", nummern := [
          { label := "1" },
          { label := "2" }] },
        { label := "2" },
        { label := "3" },
        { label := "4" }] },
      { enbez := "§ 11" },
      { enbez := "§ 12" },
      { enbez := "§ 13" },
      { enbez := "§ 13a" },
      { enbez := "§ 14" },
      { enbez := "§ 15" },
      { enbez := "§ 16" },
      { enbez := "§ 17" },
      { enbez := "§ 17a" },
      { enbez := "§ 18" },
      { enbez := "§ 19" },
      { enbez := "§ 20" },
      { enbez := "§ 21" },
      { enbez := "§ 22" },
      { enbez := "§ 22a" },
      { enbez := "§ 23" },
      { enbez := "§ 24" },
      { enbez := "§ 24a" },
      { enbez := "§ 25" },
      { enbez := "§ 25a" },
      { enbez := "§ 25b" },
      { enbez := "§ 26" },
      { enbez := "§ 27" },
      { enbez := "§ 28" },
      { enbez := "§ 29" },
      { enbez := "§ 29a" },
      { enbez := "§ 30" },
      { enbez := "§ 30a" },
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
      { enbez := "§ 43a" },
      { enbez := "§ 44" },
      { enbez := "§ 45", status := .weggefallen },
      { enbez := "§ 46" },
      { enbez := "§ 47" },
      { enbez := "§ 48" },
      { enbez := "§ 48a" },
      { enbez := "§ 48b" },
      { enbez := "§ 49" },
      { enbez := "§ 50" },
      { enbez := "§ 51" },
      { enbez := "§ 52" },
      { enbez := "§ 53", status := .weggefallen },
      { enbez := "§ 54" },
      { enbez := "§ 55" },
      { enbez := "§ 56" },
      { enbez := "§ 57" },
      { enbez := "§ 58" },
      { enbez := "§ 59" },
      { enbez := "§ 60" },
      { enbez := "§ 61" },
      { enbez := "§ 62" },
      { enbez := "§ 63" },
      { enbez := "§ 64" },
      { enbez := "§ 65" },
      { enbez := "§ 66" },
      { enbez := "§ 67" },
      { enbez := "§ 68" },
      { enbez := "§ 69" },
      { enbez := "§ 70" },
      { enbez := "§ 71" },
      { enbez := "§ 71a" },
      { enbez := "§ 71b" },
      { enbez := "§ 72" },
      { enbez := "§ 73" },
      { enbez := "§ 74" },
      { enbez := "§ 75" },
      { enbez := "§ 76" },
      { enbez := "§ 76a" },
      { enbez := "§ 77" },
      { enbez := "§ 78" },
      { enbez := "Schlussformel" },
      { enbez := "Anlage 1" },
      { enbez := "Anlage 2" },
      { enbez := "Anlage 3" },
      { enbez := "Anlage 4" },
      { enbez := "Anlage 4a" },
      { enbez := "Anlage 5" },
      { enbez := "Anlage 6" },
      { enbez := "Anlage 7" },
      { enbez := "Anlage 7a" },
      { enbez := "Anlage 7b" },
      { enbez := "Anlage 8" },
      { enbez := "Anlage 8a" },
      { enbez := "Anlage 8b" },
      { enbez := "Anlage 8c" },
      { enbez := "Anlage 8d" },
      { enbez := "Anlage 8e" },
      { enbez := "Anlage 9" },
      { enbez := "Anlage 10" },
      { enbez := "Anlage 11" },
      { enbez := "Anlage 12" },
      { enbez := "Anlage 13" },
      { enbez := "Anlage 14" },
      { enbez := "Anlage 14a" },
      { enbez := "Anlage 15" },
      { enbez := "Anlage 15a" },
      { enbez := "Anlage 16" },
      { enbez := "Anlage 17" },
      { enbez := "Anlage 18", status := .unbekannt }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR198000010", giiSlug := "fev_2010", eli := none, jurabk := "FeV 2010", fassungStand := "Stand: Zuletzt geändert durch Art. 3 V v. 12.8.2026 I Nr. 236", sourceSha256 := "d7b1c3ce1b1a228ae3060ce4c42d0879b8a082488e3d70a3f4743374de8f66a8", einheit := "§ 75", pfad := { nummer := (some "9") }, byteSpan := (336531, 336790) },
    zitat := "einer vollziehbaren Auflage nach § 10 Absatz 1 Nummer 5, 7, 8 und 9, § 23 Absatz 2 Satz 1, § 28 Absatz 1 Satz 2, § 29 Absatz 1 Satz 6, § 46 Absatz 2, § 48a Absatz 2 Satz 1 oder § 74 Absatz 3 zuwiderhandelt,",
    zielSlug := "fev_2010", zielEinheit := "§ 10", zielPfad := { absatz := (some "1"), nummer := (some "5") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "fev_2010:§ 75 Nr. 9->fev_2010:§ 10 Abs. 1 Nr. 5#IntraBezugsnormGebrochen", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := (.uebergangsvorschrift "FeV 2010 § 76: Zu den nachstehend bezeichneten Vorschriften gelten folgende Bestimmungen: 1. (weggefallen) 2. § 4 Absatz 1 Nummer 2 (Krankenfahrstühle) Inhaber einer Prüfbescheinigung für Krankenfahrstühle nach § 5 Absatz 4 dieser Verordnung in der bis zum 1. September 2002 geltenden Fassung sind berechtigt, motorisierte Krankenfahrstühle mit einer durch die Bauart bestimmten Höchstgeschwindigkeit von mehr als 1"),
    hinweise := ["FeV 2010 § 10 hat: (1) Nr. 1,2; (2); (3); (4)"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

/-! ## Gesetzesübergreifende Sanktionskette -/

def gesetzIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR004370909"
    giiSlug := "stvg"
    sourceSha256 := "9a48cadb30ae28793d7f0658422bedaeba03788517a90807d23977439c51e7c2"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 5.3.2003 I 310, 919;"
    vollstaendig := true
    einheiten := [
      { enbez := "§ 1" },
      { enbez := "§ 1a" },
      { enbez := "§ 1b" },
      { enbez := "§ 1c" },
      { enbez := "§ 1d" },
      { enbez := "§ 1e" },
      { enbez := "§ 1f" },
      { enbez := "§ 1g" },
      { enbez := "§ 1h" },
      { enbez := "§ 1i" },
      { enbez := "§ 1j" },
      { enbez := "§ 1k" },
      { enbez := "§ 1l" },
      { enbez := "§ 2" },
      { enbez := "§ 2a" },
      { enbez := "§ 2b" },
      { enbez := "§ 2c" },
      { enbez := "§ 2d" },
      { enbez := "§ 3" },
      { enbez := "§ 4" },
      { enbez := "§ 4a" },
      { enbez := "§ 4b" },
      { enbez := "§ 4c" },
      { enbez := "§ 5" },
      { enbez := "§ 5a", status := .weggefallen },
      { enbez := "§ 5b" },
      { enbez := "§ 6" },
      { enbez := "§ 6a" },
      { enbez := "§ 6b" },
      { enbez := "§ 6c" },
      { enbez := "§ 6d" },
      { enbez := "§ 6e" },
      { enbez := "§ 6f" },
      { enbez := "§ 6g" },
      { enbez := "§ 7" },
      { enbez := "§ 8" },
      { enbez := "§ 8a" },
      { enbez := "§ 9" },
      { enbez := "§ 10" },
      { enbez := "§ 11" },
      { enbez := "§ 12" },
      { enbez := "§ 12a" },
      { enbez := "§ 12b" },
      { enbez := "§ 13" },
      { enbez := "§ 14" },
      { enbez := "§ 15" },
      { enbez := "§ 16" },
      { enbez := "§ 17" },
      { enbez := "§ 18" },
      { enbez := "§ 19" },
      { enbez := "§ 19a" },
      { enbez := "§ 20" },
      { enbez := "§ 21" },
      { enbez := "§ 22" },
      { enbez := "§ 22a" },
      { enbez := "§ 22b" },
      { enbez := "§ 23" },
      { enbez := "§ 24", gliederungBekannt := true, absaetze := [
        { label := "1", rueckverweisungsklausel := true },
        { label := "2", nummern := [
          { label := "1", rueckverweisungsklausel := true, buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d" }] },
          { label := "2", rueckverweisungsklausel := true, buchstaben := [{ label := "a" }, { label := "b" }, { label := "c" }, { label := "d" }] }] },
        { label := "3", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5" }] },
        { label := "4" },
        { label := "5" }] },
      { enbez := "§ 24a" },
      { enbez := "§ 24b", status := .weggefallen },
      { enbez := "§ 24c" },
      { enbez := "§ 25" },
      { enbez := "§ 25a" },
      { enbez := "§ 26" },
      { enbez := "§ 26a" },
      { enbez := "§ 27" },
      { enbez := "§ 28" },
      { enbez := "§ 28a" },
      { enbez := "§ 28b", status := .weggefallen },
      { enbez := "§ 29" },
      { enbez := "§ 30" },
      { enbez := "§ 30a" },
      { enbez := "§ 30b" },
      { enbez := "§ 30c" },
      { enbez := "§ 31" },
      { enbez := "§ 32" },
      { enbez := "§ 33" },
      { enbez := "§ 34" },
      { enbez := "§ 35" },
      { enbez := "§ 36" },
      { enbez := "§ 36a" },
      { enbez := "§ 36b" },
      { enbez := "§ 37" },
      { enbez := "§ 37a" },
      { enbez := "§ 37b" },
      { enbez := "§ 37c" },
      { enbez := "§ 38" },
      { enbez := "§ 38a" },
      { enbez := "§ 38b" },
      { enbez := "§ 39" },
      { enbez := "§ 39a" },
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
      { enbez := "§ 50" },
      { enbez := "§ 51" },
      { enbez := "§ 52" },
      { enbez := "§ 53" },
      { enbez := "§ 54", status := .weggefallen },
      { enbez := "§ 55" },
      { enbez := "§ 56" },
      { enbez := "§ 57" },
      { enbez := "§ 58" },
      { enbez := "§ 59" },
      { enbez := "§ 60" },
      { enbez := "§ 61" },
      { enbez := "§ 62" },
      { enbez := "§ 63" },
      { enbez := "§ 63a" },
      { enbez := "§ 63b" },
      { enbez := "§ 63c" },
      { enbez := "§ 63d" },
      { enbez := "§ 63e" },
      { enbez := "§ 63f" },
      { enbez := "§ 63g" },
      { enbez := "§ 64" },
      { enbez := "§ 65" },
      { enbez := "§ 66", status := .weggefallen },
      { enbez := "Anlage" },
      { enbez := "Anhang EV" }] }

def rueckverweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR198000010", giiSlug := "fev_2010", eli := none, jurabk := "FeV 2010", fassungStand := "Stand: Zuletzt geändert durch Art. 3 V v. 12.8.2026 I Nr. 236", sourceSha256 := "d7b1c3ce1b1a228ae3060ce4c42d0879b8a082488e3d70a3f4743374de8f66a8", einheit := "§ 75", pfad := {}, byteSpan := (333923, 337584) },
    zitat := "Ordnungswidrig im Sinne des § 24 Absatz 1 des Straßenverkehrsgesetzes handelt, wer vorsätzlich oder fahrlässig",
    zielSlug := "stvg", zielEinheit := "§ 24", zielPfad := { absatz := (some "1") },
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

end LeanRecht.Certs.B_fev_2010_75_Nr_9_fev_2010_10_Abs_1_Nr_5_IntraBezugsnormGebro_ffed4442
