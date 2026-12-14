-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0614:§ 2 Abs. 3->by_baygso:§ 26 Abs. 6`

Festlegung der Zahl der Eingangsklassen an Gymnasien § 2 Abs. 3 verweist (München → Freistaat Bayern) auf § 26 Abs. 6 Schulordnung für die Gymnasien in Bayern — Prüfstatus .zielFehltInVollstaendigemDokument.

* Satzung: Stadtrecht Nr. 614 (Festlegung der Zahl der Eingangsklassen an Gymnasien) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/614.html
* Kategorie: `LandVerweis`, Konfidenz: `Hoch`
* Fundtext: „§ 26 Abs. 6 der Schulordnung für die Gymnasien in Bayern“
* Zitat: „1 zur Verfügung stehenden Plätze, so wird gemäß § 26 Abs. 6 der Schulordnung für die Gymnasien in Bayern (GSO) verfahren.“
* Quelle: `data/muenchen/ortsrecht/0614.md` (SHA-256 `6b8fe4e5da95b5aa57be41a5e2915b1b18eebd058a928d8c665967d1b7fc5d68`), Bytes [2431, 2489)
* Ziel: BayGSO § 26 Abs. 6 — § 26 hat: (1); (2); (3); (4); (5) (SHA-256 `143ab1e2d5ac0b251a33a1184b4b8a75e04ab0f42a596b90f8fc404620a1a56f`, Datei `baygso/par-026.md` SHA-256 `7451a672cc780c7f05493ccbb36ac90d4a995f7a1bb4fbafc4775f36963b74f7`)
* Fassung des Ziels: Stand unbekannt
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/614/version1/0.html): `echter_fehler`, Nachfolgenorm § 2 Abs. 6 BayGSO — Durch die Neuordnung der bayerischen Schulordnungen wanderte das Verfahren bei Bewerberüberhang aus § 26 Abs. 6 GSO a. F. in § 2 Abs. 6 BayGSO; § 26 BayGSO hat heute nur 5 Absätze und betrifft die Bewertung der Leistungen.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.M_muc_0614_2_Abs_3_by_baygso_26_Abs_6_60feceed
open LeanRecht LeanRecht.Muenchen

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BayGSO"
    giiSlug := "by_baygso"
    sourceSha256 := "143ab1e2d5ac0b251a33a1184b4b8a75e04ab0f42a596b90f8fc404620a1a56f"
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
        { label := "3" },
        { label := "4" },
        { label := "5" }] },
      { enbez := "§ 27" },
      { enbez := "§ 28" },
      { enbez := "§ 29" },
      { enbez := "§ 30" },
      { enbez := "§ 31" },
      { enbez := "§ 32" },
      { enbez := "§ 33" },
      { enbez := "§ 34" },
      { enbez := "§ 34a" },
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
      { enbez := "§ 64" },
      { enbez := "§ 65" },
      { enbez := "§ 66" },
      { enbez := "§ 67" },
      { enbez := "§ 68" },
      { enbez := "§ 69" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "MUC-614", giiSlug := "muc_0614", eli := none, jurabk := "Festlegung der Zahl der Eingangsklassen an Gymnasien", fassungStand := "Stadtrecht Nr. 614, Fassung gültig ab 2014-04-04", sourceSha256 := "6b8fe4e5da95b5aa57be41a5e2915b1b18eebd058a928d8c665967d1b7fc5d68", einheit := "§ 2", pfad := { absatz := (some "3") }, byteSpan := (2431, 2489) },
    zitat := "1 zur Verfügung stehenden Plätze, so wird gemäß § 26 Abs. 6 der Schulordnung für die Gymnasien in Bayern (GSO) verfahren.",
    zielSlug := "by_baygso", zielEinheit := "§ 26", zielPfad := { absatz := (some "6") },
    zielEbene := .land, zeitbindung := .dynamisch, funktion := .sonstig }

def zertifikat : Zertifikat :=
  { befundId := "muc_0614:§ 2 Abs. 3->by_baygso:§ 26 Abs. 6", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["§ 26 hat: (1); (2); (3); (4); (5)"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisDreistufig zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide +kernel

theorem zertifikat_gilt :
    pruefeVerweisDreistufig zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Muenchen.Certs.M_muc_0614_2_Abs_3_by_baygso_26_Abs_6_60feceed
