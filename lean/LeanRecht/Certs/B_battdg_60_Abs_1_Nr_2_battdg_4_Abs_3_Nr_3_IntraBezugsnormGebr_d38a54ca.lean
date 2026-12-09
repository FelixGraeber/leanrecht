-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `battdg:§ 60 Abs. 1 Nr. 2->battdg:§ 4 Abs. 3 Nr. 3#IntraBezugsnormGebrochen`

BattDG § 60 Abs. 1 Nr. 2 verweist auf § 4 Abs. 3 Nr. 3 battdg – Ziel 
  zielFehltInVollstaendigemDokument

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 4 Absatz 3 Nummer 3“
* Quelle: `data/gii/xml/battdg/BJNR0E90B0025.xml` (SHA-256 `cb6064987b9f259f78421ff0265f33a402c70da1bc0ea66c1b6b69d525c393f6`), Bytes [158420, 158569)
* Fassung: Stand: Geändert durch Art. 2 G v. 25.11.2025 I Nr. 286
* Ziel: BattDG § 4 hat: (1); (2); (3) Nr. 1,2
* Gegenbeleg: (.uebergangsvorschrift "BattDG § 64: (10) Hersteller von Gerätebatterien oder im Fall der Bevollmächtigung nach § 40 Absatz 2 deren Bevollmächtigte für die erweiterte Herstellerverantwortung, die nach dem 17. August 2025 einen Antrag auf Registrierung stellen, müssen den Nachweis der Beauftragung einer nach Artikel 58 der Verordnung (EU) 2023/1542 zugelassenen Organisation für Herstellerverantwortung nach § 7 Absatz 1 erst mit Wirkun")
-/

namespace LeanRecht.Certs.B_battdg_60_Abs_1_Nr_2_battdg_4_Abs_3_Nr_3_IntraBezugsnormGebr_d38a54ca
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR0E90B0025"
    giiSlug := "battdg"
    sourceSha256 := "cb6064987b9f259f78421ff0265f33a402c70da1bc0ea66c1b6b69d525c393f6"
    fassungStand := "Stand: Geändert durch Art. 2 G v. 25.11.2025 I Nr. 286"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht", status := .unbekannt },
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 3" },
      { enbez := "§ 4", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2" },
        { label := "3", nummern := [
          { label := "1" },
          { label := "2" }] }] },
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
      { enbez := "§ 50" },
      { enbez := "§ 51" },
      { enbez := "§ 52" },
      { enbez := "§ 53" },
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
      { enbez := "§ 64" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR0E90B0025", giiSlug := "battdg", eli := none, jurabk := "BattDG", fassungStand := "Stand: Geändert durch Art. 2 G v. 25.11.2025 I Nr. 286", sourceSha256 := "cb6064987b9f259f78421ff0265f33a402c70da1bc0ea66c1b6b69d525c393f6", einheit := "§ 60", pfad := { absatz := (some "1"), nummer := (some "2") }, byteSpan := (158420, 158569) },
    zitat := "entgegen § 4 Absatz 3 Nummer 3 die Lagerhaltung, Verpackung, Adressierung oder den Versand einer Batterie vornimmt,",
    zielSlug := "battdg", zielEinheit := "§ 4", zielPfad := { absatz := (some "3"), nummer := (some "3") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "battdg:§ 60 Abs. 1 Nr. 2->battdg:§ 4 Abs. 3 Nr. 3#IntraBezugsnormGebrochen", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := (.uebergangsvorschrift "BattDG § 64: (10) Hersteller von Gerätebatterien oder im Fall der Bevollmächtigung nach § 40 Absatz 2 deren Bevollmächtigte für die erweiterte Herstellerverantwortung, die nach dem 17. August 2025 einen Antrag auf Registrierung stellen, müssen den Nachweis der Beauftragung einer nach Artikel 58 der Verordnung (EU) 2023/1542 zugelassenen Organisation für Herstellerverantwortung nach § 7 Absatz 1 erst mit Wirkun"),
    hinweise := ["BattDG § 4 hat: (1); (2); (3) Nr. 1,2"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Certs.B_battdg_60_Abs_1_Nr_2_battdg_4_Abs_3_Nr_3_IntraBezugsnormGebr_d38a54ca
