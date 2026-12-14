-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0606:§ 2 Abs. 3->by_bayrso:§ 26 Abs. 7`

Festlegung der Zahl der Eingangsklassen an Realschulen § 2 Abs. 3 verweist (München → Freistaat Bayern) auf § 26 Abs. 7 Schulordnung für die Realschulen — Prüfstatus .zielFehltInVollstaendigemDokument.

* Satzung: Stadtrecht Nr. 606 (Festlegung der Zahl der Eingangsklassen an Realschulen) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/606.html
* Kategorie: `LandVerweis`, Konfidenz: `Hoch`
* Fundtext: „§ 26 Abs. 7 der Schulordnung für die Realschulen“
* Zitat: „1 zur Verfügung stehenden Plätze, so wird gemäß § 26 Abs. 7 der Schulordnung für die Realschulen in Bayern (RSO) verfahren.“
* Quelle: `data/muenchen/ortsrecht/0606.md` (SHA-256 `690e87076fc81165db8dbbd72d2e5a7b00b708ebde2cf03e40f1751fbf945909`), Bytes [2680, 2730)
* Ziel: BayRSO § 26 Abs. 7 — § 26 hat: (1); (2); (3) (SHA-256 `d04d3ccd90a1af8db4fbcfcedfe6b262342b37bf963b0bdd6e415feb33495c98`, Datei `bayrso/par-026.md` SHA-256 `4922c3b64666622c26ec1635de1944309caff89d908a71327e0973781dcb1922`)
* Fassung des Ziels: Stand unbekannt
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/606/version1/0.html): `echter_fehler`, Nachfolgenorm § 2 Abs. 7 BayRSO — Durch die Neuordnung der bayerischen Schulordnungen wanderte das Verfahren bei Bewerberüberhang aus § 26 Abs. 7 RSO a. F. in § 2 Abs. 7 BayRSO; § 26 BayRSO hat heute nur 3 Absätze und betrifft das Vorrücken auf Probe.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.M_muc_0606_2_Abs_3_by_bayrso_26_Abs_7_e83fc09a
open LeanRecht LeanRecht.Muenchen

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BayRSO"
    giiSlug := "by_bayrso"
    sourceSha256 := "d04d3ccd90a1af8db4fbcfcedfe6b262342b37bf963b0bdd6e415feb33495c98"
    fassungStand := "Stand unbekannt"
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
      { enbez := "§ 26", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2" },
        { label := "3" }] },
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
      { enbez := "§ 52" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "MUC-606", giiSlug := "muc_0606", eli := none, jurabk := "Festlegung der Zahl der Eingangsklassen an Realschulen", fassungStand := "Stadtrecht Nr. 606, Fassung gültig ab 2014-04-04", sourceSha256 := "690e87076fc81165db8dbbd72d2e5a7b00b708ebde2cf03e40f1751fbf945909", einheit := "§ 2", pfad := { absatz := (some "3") }, byteSpan := (2680, 2730) },
    zitat := "1 zur Verfügung stehenden Plätze, so wird gemäß § 26 Abs. 7 der Schulordnung für die Realschulen in Bayern (RSO) verfahren.",
    zielSlug := "by_bayrso", zielEinheit := "§ 26", zielPfad := { absatz := (some "7") },
    zielEbene := .land, zeitbindung := .dynamisch, funktion := .sonstig }

def zertifikat : Zertifikat :=
  { befundId := "muc_0606:§ 2 Abs. 3->by_bayrso:§ 26 Abs. 7", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["§ 26 hat: (1); (2); (3)"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisDreistufig zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide +kernel

theorem zertifikat_gilt :
    pruefeVerweisDreistufig zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Muenchen.Certs.M_muc_0606_2_Abs_3_by_bayrso_26_Abs_7_e83fc09a
