-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0740:§ 2 Abs. 4->by_baygo:Art. 19 Abs. 4`

HeimatpflegerS § 2 Abs. 4 verweist (München → Freistaat Bayern) auf Art. 19 Abs. 4 GO — Prüfstatus .zielFehltInVollstaendigemDokument.

* Satzung: Stadtrecht Nr. 740 (HeimatpflegerS) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/740.html
* Kategorie: `LandVerweis`, Konfidenz: `Hoch`
* Fundtext: „Art. 19 Abs. 4 GO“
* Zitat: „(4) Die Abberufung sowie die Niederlegung des Amtes (Art. 19 Abs. 4 GO) ist nur bei Vorliegen eines wichtigen Grundes möglich.“
* Quelle: `data/muenchen/ortsrecht/0740.md` (SHA-256 `48d42120580bb344f5bc5661211da7892b9b965ac14ec05cdcf2d19606057309`), Bytes [3527, 3544)
* Ziel: BayGO Art. 19 Abs. 4 — Art. 19 hat: (1); (2); (3) (SHA-256 `bb7dad2f8f1c5ecb634d22a9e64fea8f150c401cb66cb8e91e2ce257e53dc734`, Datei `baygo/art-019.md` SHA-256 `99da6f5cd1b204e165173ee3d22357129200344d8126c1cb575d6807a58a4a1c`)
* Fassung des Ziels: Stand unbekannt
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/740/version2/0.html): `echter_fehler`, Nachfolgenorm Art. 19 Abs. 1 Satz 2 und Abs. 2 Satz 1 GO — Den wichtigen Grund für die Niederlegung regelt heute Art. 19 Abs. 1 Satz 2 GO, für die Abberufung Abs. 2 Satz 1. Beide Vorgänge nennt die Satzung.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.M_muc_0740_2_Abs_4_by_baygo_Art_19_Abs_4_bd81ba13
open LeanRecht LeanRecht.Muenchen

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BayGO"
    giiSlug := "by_baygo"
    sourceSha256 := "bb7dad2f8f1c5ecb634d22a9e64fea8f150c401cb66cb8e91e2ce257e53dc734"
    fassungStand := "Stand unbekannt"
    vollstaendig := true
    einheiten := [
      { enbez := "Art. 1" },
      { enbez := "Art. 2" },
      { enbez := "Art. 3" },
      { enbez := "Art. 4" },
      { enbez := "Art. 5" },
      { enbez := "Art. 5a" },
      { enbez := "Art. 6" },
      { enbez := "Art. 7" },
      { enbez := "Art. 8" },
      { enbez := "Art. 9" },
      { enbez := "Art. 10" },
      { enbez := "Art. 10a" },
      { enbez := "Art. 11" },
      { enbez := "Art. 12" },
      { enbez := "Art. 13" },
      { enbez := "Art. 13a", status := .weggefallen },
      { enbez := "Art. 14" },
      { enbez := "Art. 15" },
      { enbez := "Art. 16" },
      { enbez := "Art. 17" },
      { enbez := "Art. 18" },
      { enbez := "Art. 18a" },
      { enbez := "Art. 18b" },
      { enbez := "Art. 19", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2" },
        { label := "3" }] },
      { enbez := "Art. 20" },
      { enbez := "Art. 20a" },
      { enbez := "Art. 21" },
      { enbez := "Art. 22" },
      { enbez := "Art. 23" },
      { enbez := "Art. 24" },
      { enbez := "Art. 25", status := .weggefallen },
      { enbez := "Art. 26" },
      { enbez := "Art. 27" },
      { enbez := "Art. 28" },
      { enbez := "Art. 29" },
      { enbez := "Art. 30" },
      { enbez := "Art. 31" },
      { enbez := "Art. 32" },
      { enbez := "Art. 33" },
      { enbez := "Art. 34" },
      { enbez := "Art. 35" },
      { enbez := "Art. 36" },
      { enbez := "Art. 37" },
      { enbez := "Art. 38" },
      { enbez := "Art. 39" },
      { enbez := "Art. 40" },
      { enbez := "Art. 41" },
      { enbez := "Art. 42" },
      { enbez := "Art. 43" },
      { enbez := "Art. 44" },
      { enbez := "Art. 45" },
      { enbez := "Art. 46" },
      { enbez := "Art. 47" },
      { enbez := "Art. 47a" },
      { enbez := "Art. 48" },
      { enbez := "Art. 49" },
      { enbez := "Art. 50" },
      { enbez := "Art. 51" },
      { enbez := "Art. 52" },
      { enbez := "Art. 53" },
      { enbez := "Art. 54" },
      { enbez := "Art. 55", status := .weggefallen },
      { enbez := "Art. 56" },
      { enbez := "Art. 56a" },
      { enbez := "Art. 57" },
      { enbez := "Art. 58" },
      { enbez := "Art. 59" },
      { enbez := "Art. 60" },
      { enbez := "Art. 60a" },
      { enbez := "Art. 61" },
      { enbez := "Art. 62" },
      { enbez := "Art. 63" },
      { enbez := "Art. 64" },
      { enbez := "Art. 65" },
      { enbez := "Art. 66" },
      { enbez := "Art. 67" },
      { enbez := "Art. 68" },
      { enbez := "Art. 69" },
      { enbez := "Art. 70" },
      { enbez := "Art. 71" },
      { enbez := "Art. 72" },
      { enbez := "Art. 73" },
      { enbez := "Art. 74" },
      { enbez := "Art. 75" },
      { enbez := "Art. 76" },
      { enbez := "Art. 77" },
      { enbez := "Art. 78", status := .weggefallen },
      { enbez := "Art. 79", status := .weggefallen },
      { enbez := "Art. 80" },
      { enbez := "Art. 81" },
      { enbez := "Art. 82" },
      { enbez := "Art. 83" },
      { enbez := "Art. 84" },
      { enbez := "Art. 85" },
      { enbez := "Art. 86" },
      { enbez := "Art. 87" },
      { enbez := "Art. 88" },
      { enbez := "Art. 89" },
      { enbez := "Art. 90" },
      { enbez := "Art. 91" },
      { enbez := "Art. 92" },
      { enbez := "Art. 93" },
      { enbez := "Art. 94" },
      { enbez := "Art. 95" },
      { enbez := "Art. 96" },
      { enbez := "Art. 97" },
      { enbez := "Art. 98", status := .weggefallen },
      { enbez := "Art. 99", status := .weggefallen },
      { enbez := "Art. 100" },
      { enbez := "Art. 101" },
      { enbez := "Art. 102" },
      { enbez := "Art. 102a" },
      { enbez := "Art. 103" },
      { enbez := "Art. 104" },
      { enbez := "Art. 105" },
      { enbez := "Art. 106" },
      { enbez := "Art. 107" },
      { enbez := "Art. 108" },
      { enbez := "Art. 109" },
      { enbez := "Art. 110" },
      { enbez := "Art. 111" },
      { enbez := "Art. 112" },
      { enbez := "Art. 113" },
      { enbez := "Art. 114" },
      { enbez := "Art. 115" },
      { enbez := "Art. 116" },
      { enbez := "Art. 117" },
      { enbez := "Art. 117a" },
      { enbez := "Art. 118" },
      { enbez := "Art. 119" },
      { enbez := "Art. 120" },
      { enbez := "Art. 120a" },
      { enbez := "Art. 120b" },
      { enbez := "Art. 121" },
      { enbez := "Art. 122" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "MUC-740", giiSlug := "muc_0740", eli := none, jurabk := "HeimatpflegerS", fassungStand := "Stadtrecht Nr. 740, Fassung gültig ab 2021-01-01", sourceSha256 := "48d42120580bb344f5bc5661211da7892b9b965ac14ec05cdcf2d19606057309", einheit := "§ 2", pfad := { absatz := (some "4") }, byteSpan := (3527, 3544) },
    zitat := "(4) Die Abberufung sowie die Niederlegung des Amtes (Art. 19 Abs. 4 GO) ist nur bei Vorliegen eines wichtigen Grundes möglich.",
    zielSlug := "by_baygo", zielEinheit := "Art. 19", zielPfad := { absatz := (some "4") },
    zielEbene := .land, zeitbindung := .dynamisch, funktion := .sonstig }

def zertifikat : Zertifikat :=
  { befundId := "muc_0740:§ 2 Abs. 4->by_baygo:Art. 19 Abs. 4", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["Art. 19 hat: (1); (2); (3)"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisDreistufig zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide +kernel

theorem zertifikat_gilt :
    pruefeVerweisDreistufig zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Muenchen.Certs.M_muc_0740_2_Abs_4_by_baygo_Art_19_Abs_4_bd81ba13
