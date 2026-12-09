-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `eigv:§ 41 Abs. 2 Nr. 5->eigv:§ 38 Abs. 3 Satz 1#IntraBezugsnormGebrochen`

EIGV § 41 Abs. 2 Nr. 5 verweist auf § 38 Abs. 3 Satz 1 eigv – Ziel zielAufgehoben

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 38 Absatz 3 Satz 1“
* Quelle: `data/gii/xml/eigv/BJNR127010018.xml` (SHA-256 `a6cc40f7278c757d0ed9bc5deaeaf5e27cba53e7c1a1d2502536bad766c327b2`), Bytes [138346, 138549)
* Fassung: Stand: Geändert durch Art. 2 V v. 17.6.2020 I 1298
* Ziel: EIGV § 38 ist weggefallen
* Gegenbeleg: (.uebergangsvorschrift "EIGV § 42: (1) Eisenbahnen und Halter von Eisenbahnfahrzeugen haben dem Eisenbahn-Bundesamt die erforderlichen Angaben nach § 38 Absatz 1 bezüglich ihrer Fahrzeuge, die sich am 11. August 2018 bereits im Betrieb befanden, in einem vom Eisenbahn-Bundesamt bestimmten Format bis zum 1. August 2020 zu übermitteln. Das Eisenbahn-Bundesamt stellt die Angaben unverzüglich in das Fahrzeugeinstellungsregister ein.")
-/

namespace LeanRecht.Certs.B_eigv_41_Abs_2_Nr_5_eigv_38_Abs_3_Satz_1_IntraBezugsnormGebro_1ad7fd13
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR127010018"
    giiSlug := "eigv"
    sourceSha256 := "a6cc40f7278c757d0ed9bc5deaeaf5e27cba53e7c1a1d2502536bad766c327b2"
    fassungStand := "Stand: Geändert durch Art. 2 V v. 17.6.2020 I 1298"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht", status := .unbekannt },
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 3" },
      { enbez := "§ 4" },
      { enbez := "§ 5" },
      { enbez := "§ 5a" },
      { enbez := "§ 6" },
      { enbez := "§ 7" },
      { enbez := "§ 8" },
      { enbez := "§ 9" },
      { enbez := "§ 10" },
      { enbez := "§ 10a" },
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
      { enbez := "§ 25a" },
      { enbez := "§ 26" },
      { enbez := "§ 27" },
      { enbez := "§ 28" },
      { enbez := "§ 29" },
      { enbez := "§ 29a" },
      { enbez := "§ 30" },
      { enbez := "§ 31" },
      { enbez := "§ 32" },
      { enbez := "§ 33" },
      { enbez := "§ 34" },
      { enbez := "§ 35" },
      { enbez := "§ 35a" },
      { enbez := "§ 35b" },
      { enbez := "§ 35c" },
      { enbez := "§ 36" },
      { enbez := "§ 37" },
      { enbez := "§ 37a" },
      { enbez := "§ 37b" },
      { enbez := "§ 37c" },
      { enbez := "§ 37d" },
      { enbez := "§ 38", status := .weggefallen },
      { enbez := "§ 38a" },
      { enbez := "§ 39" },
      { enbez := "§ 40" },
      { enbez := "§ 41" },
      { enbez := "§ 42" },
      { enbez := "§ 43" },
      { enbez := "Anlage 1" },
      { enbez := "Anlage 2" },
      { enbez := "Anlage 3", status := .weggefallen },
      { enbez := "Anlage 4" },
      { enbez := "Anlage 5" },
      { enbez := "Anlage 6" },
      { enbez := "Anlage 7" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR127010018", giiSlug := "eigv", eli := none, jurabk := "EIGV", fassungStand := "Stand: Geändert durch Art. 2 V v. 17.6.2020 I 1298", sourceSha256 := "a6cc40f7278c757d0ed9bc5deaeaf5e27cba53e7c1a1d2502536bad766c327b2", einheit := "§ 41", pfad := { absatz := (some "2"), nummer := (some "5") }, byteSpan := (138346, 138549) },
    zitat := "entgegen § 38 Absatz 3 Satz 1 eine Änderung nicht, nicht richtig, nicht vollständig, nicht in der vorgeschriebenen Weise oder nicht rechtzeitig einträgt.",
    zielSlug := "eigv", zielEinheit := "§ 38", zielPfad := { absatz := (some "3"), satzHeuristik := (some "1") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "eigv:§ 41 Abs. 2 Nr. 5->eigv:§ 38 Abs. 3 Satz 1#IntraBezugsnormGebrochen", verweis := verweis, status := .zielAufgehoben,
    gegenbeleg := (.uebergangsvorschrift "EIGV § 42: (1) Eisenbahnen und Halter von Eisenbahnfahrzeugen haben dem Eisenbahn-Bundesamt die erforderlichen Angaben nach § 38 Absatz 1 bezüglich ihrer Fahrzeuge, die sich am 11. August 2018 bereits im Betrieb befanden, in einem vom Eisenbahn-Bundesamt bestimmten Format bis zum 1. August 2020 zu übermitteln. Das Eisenbahn-Bundesamt stellt die Angaben unverzüglich in das Fahrzeugeinstellungsregister ein."),
    hinweise := ["EIGV § 38 ist weggefallen"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielAufgehoben := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Certs.B_eigv_41_Abs_2_Nr_5_eigv_38_Abs_3_Satz_1_IntraBezugsnormGebro_1ad7fd13
