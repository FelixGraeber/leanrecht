-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0155:§ 9 Abs. 2->waffg_2002:§ 55 Abs. 1 Nr. 25`

Dante-StadionV § 9 Abs. 2 verweist (München → Bund) auf § 55 Abs. 1 Nr. 25 Waffengesetz — Prüfstatus .zielFehltInVollstaendigemDokument.

* Satzung: Stadtrecht Nr. 155 (Dante-StadionV) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/155.html
* Kategorie: `BundBussgeld`, Konfidenz: `Hoch`
* Fundtext: „§ 55 Abs. 1 Nr. 25“
* Zitat: „(2) Andere Bußgeldvorschriften, insbesondere § 55 Abs. 1 Nr. 25 Waffengesetz über den Gebrauch von Schusswaffen und § 53 Abs.“
* Quelle: `data/muenchen/ortsrecht/0155.md` (SHA-256 `8e40a068e5ed36e4be20f2fd7657ef7ed9d15821f29046345aac552b4de21161`), Bytes [6301, 6320)
* Ziel: WaffG 2002 § 55 Abs. 1 Nr. 25 — § 55 hat: (1) Nr. 1, 2, 3, 4; (2); (3); (4); (5); (6) [Bezeichnung nachgestellt (ohne Artikel)] (SHA-256 `cd95b99d28baaecf178cbb520e04917bccb9e8ea03bc4c260d684b409127a922`)
* Fassung des Ziels: Stand: Zuletzt geändert durch Art. 12 Abs. 20 G v. 22.10.2026 I Nr. 318
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/155/version2/0.html): `echter_fehler` — Der Fehler sitzt im Hinweis auf weitere Bußgeldvorschriften. Die zitierte Nummer existiert im geltenden § 55 Abs. 1 WaffG nicht; § 9 Abs. 1 nennt für die Stadionverbote eine eigene Grundlage.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.M_muc_0155_9_Abs_2_waffg_2002_55_Abs_1_Nr_25_9e088cfa
open LeanRecht LeanRecht.Muenchen

def zielIndex : DokumentIndex :=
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
      { enbez := "§ 53" },
      { enbez := "§ 54" },
      { enbez := "§ 55", gliederungBekannt := true, absaetze := [
        { label := "1", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" }] },
        { label := "2" },
        { label := "3" },
        { label := "4" },
        { label := "5" },
        { label := "6" }] },
      { enbez := "§ 56" },
      { enbez := "§ 57" },
      { enbez := "§ 58" },
      { enbez := "§ 59" },
      { enbez := "§ 60", status := .weggefallen },
      { enbez := "§ 60a" },
      { enbez := "Anlage 1" },
      { enbez := "Anlage 2" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "MUC-155", giiSlug := "muc_0155", eli := none, jurabk := "Dante-StadionV", fassungStand := "Stadtrecht Nr. 155, Fassung gültig ab 2016-12-10", sourceSha256 := "8e40a068e5ed36e4be20f2fd7657ef7ed9d15821f29046345aac552b4de21161", einheit := "§ 9", pfad := { absatz := (some "2") }, byteSpan := (6301, 6320) },
    zitat := "(2) Andere Bußgeldvorschriften, insbesondere § 55 Abs. 1 Nr. 25 Waffengesetz über den Gebrauch von Schusswaffen und § 53 Abs.",
    zielSlug := "waffg_2002", zielEinheit := "§ 55", zielPfad := { absatz := (some "1"), nummer := (some "25") },
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .rechtsgrund }

def zertifikat : Zertifikat :=
  { befundId := "muc_0155:§ 9 Abs. 2->waffg_2002:§ 55 Abs. 1 Nr. 25", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["§ 55 hat: (1) Nr. 1, 2, 3, 4; (2); (3); (4); (5); (6) [Bezeichnung nachgestellt (ohne Artikel)]"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisDreistufig zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide +kernel

theorem zertifikat_gilt :
    pruefeVerweisDreistufig zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Muenchen.Certs.M_muc_0155_9_Abs_2_waffg_2002_55_Abs_1_Nr_25_9e088cfa
