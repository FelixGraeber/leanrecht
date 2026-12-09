-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `awaffv:§ 34 Nr. 11->awaffv:§ 12 Abs. 2 Satz 2#IntraBezugsnormGebrochen`

AWaffV § 34 Nr. 11 verweist auf § 12 Abs. 2 Satz 2 awaffv – Ziel zielAufgehoben

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 12 Abs. 2 Satz 2“
* Quelle: `data/gii/xml/awaffv/BJNR212300003.xml` (SHA-256 `292f3c24a478c77d556a5cf1be1a0393993efe6fdf1bb54d02883a107ac6563c`), Bytes [126625, 126742)
* Fassung: Stand: Zuletzt geändert durch Art. 1 V v. 11.7.2025 I Nr. 162
* Ziel: AWaffV § 12 ist weggefallen
* Gegenbeleg: .keiner
-/

namespace LeanRecht.Certs.B_awaffv_34_Nr_11_awaffv_12_Abs_2_Satz_2_IntraBezugsnormGebroc_ddf99d78
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR212300003"
    giiSlug := "awaffv"
    sourceSha256 := "292f3c24a478c77d556a5cf1be1a0393993efe6fdf1bb54d02883a107ac6563c"
    fassungStand := "Stand: Zuletzt geändert durch Art. 1 V v. 11.7.2025 I Nr. 162"
    vollstaendig := true
    einheiten := [
      { enbez := "Eingangsformel" },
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
      { enbez := "§ 12", status := .weggefallen },
      { enbez := "§ 13" },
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
      { enbez := "§ 23" },
      { enbez := "§ 24" },
      { enbez := "§ 25" },
      { enbez := "§ 25a" },
      { enbez := "§ 25b" },
      { enbez := "§ 25c" },
      { enbez := "§ 26" },
      { enbez := "§ 27" },
      { enbez := "§ 28" },
      { enbez := "§ 29" },
      { enbez := "§ 30" },
      { enbez := "§ 31" },
      { enbez := "§ 32" },
      { enbez := "§ 33" },
      { enbez := "§ 34" },
      { enbez := "§ 35", status := .weggefallen },
      { enbez := "§ 36" },
      { enbez := "Schlussformel" },
      { enbez := "Anlage" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR212300003", giiSlug := "awaffv", eli := none, jurabk := "AWaffV", fassungStand := "Stand: Zuletzt geändert durch Art. 1 V v. 11.7.2025 I Nr. 162", sourceSha256 := "292f3c24a478c77d556a5cf1be1a0393993efe6fdf1bb54d02883a107ac6563c", einheit := "§ 34", pfad := { nummer := (some "11") }, byteSpan := (126625, 126742) },
    zitat := "entgegen § 12 Abs. 2 Satz 2 eine Schießstätte betreibt oder benutzt,",
    zielSlug := "awaffv", zielEinheit := "§ 12", zielPfad := { absatz := (some "2"), satzHeuristik := (some "2") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "awaffv:§ 34 Nr. 11->awaffv:§ 12 Abs. 2 Satz 2#IntraBezugsnormGebrochen", verweis := verweis, status := .zielAufgehoben,
    gegenbeleg := .keiner,
    hinweise := ["AWaffV § 12 ist weggefallen"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielAufgehoben := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

/-! ## Gesetzesübergreifende Sanktionskette -/

def gesetzIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR397010002"
    giiSlug := "waffg_2002"
    sourceSha256 := "cd95b99d28baaecf178cbb520e04917bccb9e8ea03bc4c260d684b409127a922"
    fassungStand := "Stand: Zuletzt geändert durch Art. 12 Abs. 20 G v. 22.10.2026 I Nr. 318"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht" },
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 3" },
      { enbez := "§ 4" },
      { enbez := "§ 5" },
      { enbez := "§ 6" },
      { enbez := "§ 6a" },
      { enbez := "§ 6b" },
      { enbez := "§ 7" },
      { enbez := "§ 8" },
      { enbez := "§ 9" },
      { enbez := "§ 10" },
      { enbez := "§ 11" },
      { enbez := "§ 12" },
      { enbez := "§ 13" },
      { enbez := "§ 14" },
      { enbez := "§ 15" },
      { enbez := "§ 15a" },
      { enbez := "§ 15b" },
      { enbez := "§ 16" },
      { enbez := "§ 17" },
      { enbez := "§ 18" },
      { enbez := "§ 19" },
      { enbez := "§ 20" },
      { enbez := "§ 21" },
      { enbez := "§ 21a" },
      { enbez := "§ 22" },
      { enbez := "§ 23", status := .weggefallen },
      { enbez := "§ 24" },
      { enbez := "§ 25" },
      { enbez := "§ 25a" },
      { enbez := "§ 26" },
      { enbez := "§ 27" },
      { enbez := "§ 27a" },
      { enbez := "§ 28" },
      { enbez := "§ 28a" },
      { enbez := "§ 29" },
      { enbez := "§ 30" },
      { enbez := "§ 31", status := .weggefallen },
      { enbez := "§ 32" },
      { enbez := "§ 33" },
      { enbez := "§ 34" },
      { enbez := "§ 35" },
      { enbez := "§ 36" },
      { enbez := "§ 37" },
      { enbez := "§ 37a" },
      { enbez := "§ 37b" },
      { enbez := "§ 37c" },
      { enbez := "§ 37d" },
      { enbez := "§ 37e" },
      { enbez := "§ 37f" },
      { enbez := "§ 37g" },
      { enbez := "§ 37h" },
      { enbez := "§ 37i" },
      { enbez := "§ 38" },
      { enbez := "§ 39" },
      { enbez := "§ 39a" },
      { enbez := "§ 39b" },
      { enbez := "§ 39c" },
      { enbez := "§ 40" },
      { enbez := "§ 41" },
      { enbez := "§ 42" },
      { enbez := "§ 42a" },
      { enbez := "§ 42b" },
      { enbez := "§ 42c" },
      { enbez := "§ 43" },
      { enbez := "§ 44" },
      { enbez := "§ 44a" },
      { enbez := "§ 45" },
      { enbez := "§ 46" },
      { enbez := "§ 47" },
      { enbez := "§ 48" },
      { enbez := "§ 49" },
      { enbez := "§ 50", status := .weggefallen },
      { enbez := "§ 51" },
      { enbez := "§ 52" },
      { enbez := "§ 52a", status := .weggefallen },
      { enbez := "§ 53", gliederungBekannt := true, absaetze := [
        { label := "1", nummern := [
          { label := "1" },
          { label := "2", status := .weggefallen },
          { label := "3" },
          { label := "4" },
          { label := "5", status := .weggefallen },
          { label := "6" },
          { label := "7" },
          { label := "8" },
          { label := "9" },
          { label := "10" },
          { label := "11" },
          { label := "12" },
          { label := "13" },
          { label := "14" },
          { label := "15" },
          { label := "16" },
          { label := "17" },
          { label := "18" },
          { label := "19" },
          { label := "20" },
          { label := "21" },
          { label := "21a" },
          { label := "21b" },
          { label := "21c" },
          { label := "22" },
          { label := "23", rueckverweisungsklausel := true }] },
        { label := "1a" },
        { label := "2" },
        { label := "3", nummern := [
          { label := "1" },
          { label := "2" }] }] },
      { enbez := "§ 54" },
      { enbez := "§ 55" },
      { enbez := "§ 56" },
      { enbez := "§ 57" },
      { enbez := "§ 58" },
      { enbez := "§ 59" },
      { enbez := "§ 60", status := .weggefallen },
      { enbez := "§ 60a" },
      { enbez := "Anlage 1" },
      { enbez := "Anlage 2" }] }

def rueckverweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR212300003", giiSlug := "awaffv", eli := none, jurabk := "AWaffV", fassungStand := "Stand: Zuletzt geändert durch Art. 1 V v. 11.7.2025 I Nr. 162", sourceSha256 := "292f3c24a478c77d556a5cf1be1a0393993efe6fdf1bb54d02883a107ac6563c", einheit := "§ 34", pfad := {}, byteSpan := (124895, 129104) },
    zitat := "Ordnungswidrig im Sinne des § 53 Abs. 1 Nr. 23 des Waffengesetzes handelt, wer vorsätzlich oder fahrlässig",
    zielSlug := "waffg_2002", zielEinheit := "§ 53", zielPfad := { absatz := (some "1"), nummer := (some "23") },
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

end LeanRecht.Certs.B_awaffv_34_Nr_11_awaffv_12_Abs_2_Satz_2_IntraBezugsnormGebroc_ddf99d78
