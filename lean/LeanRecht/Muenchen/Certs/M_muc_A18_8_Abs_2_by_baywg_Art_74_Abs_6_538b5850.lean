-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_A18:§ 8 Abs. 2->by_baywg:Art. 74 Abs. 6`

Wasserschutzgebiet (Karlsfeld, Feldmoching) § 8 Abs. 2 verweist (München → Freistaat Bayern) auf Art. 74 Abs. 6 BayWG — Prüfstatus .zielFehltInVollstaendigemDokument.

* Satzung: Stadtrecht Nr. A18 (Wasserschutzgebiet (Karlsfeld, Feldmoching)) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/A18.html
* Kategorie: `LandVerweis`, Konfidenz: `Mittel`
* Fundtext: „Art. 74 Abs. 6 BayWG“
* Zitat: „4 WHG und Art. 74 Abs. 6 BayWG zu leisten.“
* Quelle: `data/muenchen/ortsrecht/A18.md` (SHA-256 `757152fcd5dcc17bbedb66e0709ac0fad187b448a454be85eb7f407b8939dcaa`), Bytes [15262, 15282)
* Ziel: BayWG Art. 74 Abs. 6 — Art. 74 hat: (1); (2); (3); (4); (5) (SHA-256 `e473d7497748c11638bfe2fa6c706b32ee4d99bba68122f306177a567070f743`, Datei `baywg/art-074.md` SHA-256 `e6905aa7dae39171854a3c89a7beb287d69db7f7f626aa0a58356602cf1b103c`)
* Fassung des Ziels: Stand unbekannt
* Gegenbeleg: .keiner
* Erlassbehörde: Landratsamt Dachau (nicht die Landeshauptstadt)
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/A18/version1/0.html): `fehlalarm`, Nachfolgenorm Art. 32 BayWG — Fehlalarm als München-Vorwurf: historischer Verweis in einer Verordnung des Landratsamts Dachau. Aus der alten Fundstelle folgt kein Wegfall des Ausgleichsanspruchs.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.M_muc_A18_8_Abs_2_by_baywg_Art_74_Abs_6_538b5850
open LeanRecht LeanRecht.Muenchen

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BayWG"
    giiSlug := "by_baywg"
    sourceSha256 := "e473d7497748c11638bfe2fa6c706b32ee4d99bba68122f306177a567070f743"
    fassungStand := "Stand unbekannt"
    vollstaendig := true
    einheiten := [
      { enbez := "Art. 1" },
      { enbez := "Art. 2" },
      { enbez := "Art. 3" },
      { enbez := "Art. 4" },
      { enbez := "Art. 5" },
      { enbez := "Art. 6" },
      { enbez := "Art. 7" },
      { enbez := "Art. 8" },
      { enbez := "Art. 9" },
      { enbez := "Art. 10" },
      { enbez := "Art. 11" },
      { enbez := "Art. 12" },
      { enbez := "Art. 13" },
      { enbez := "Art. 14" },
      { enbez := "Art. 15" },
      { enbez := "Art. 15a" },
      { enbez := "Art. 15b" },
      { enbez := "Art. 16" },
      { enbez := "Art. 17" },
      { enbez := "Art. 18" },
      { enbez := "Art. 19" },
      { enbez := "Art. 20" },
      { enbez := "Art. 21" },
      { enbez := "Art. 22" },
      { enbez := "Art. 23" },
      { enbez := "Art. 24" },
      { enbez := "Art. 25" },
      { enbez := "Art. 26" },
      { enbez := "Art. 27" },
      { enbez := "Art. 28" },
      { enbez := "Art. 29" },
      { enbez := "Art. 30" },
      { enbez := "Art. 30a" },
      { enbez := "Art. 31" },
      { enbez := "Art. 32" },
      { enbez := "Art. 33" },
      { enbez := "Art. 34" },
      { enbez := "Art. 34a" },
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
      { enbez := "Art. 48" },
      { enbez := "Art. 49" },
      { enbez := "Art. 50" },
      { enbez := "Art. 51" },
      { enbez := "Art. 52", status := .weggefallen },
      { enbez := "Art. 53" },
      { enbez := "Art. 54" },
      { enbez := "Art. 55" },
      { enbez := "Art. 56" },
      { enbez := "Art. 57" },
      { enbez := "Art. 57a" },
      { enbez := "Art. 58" },
      { enbez := "Art. 59" },
      { enbez := "Art. 60" },
      { enbez := "Art. 60a" },
      { enbez := "Art. 61" },
      { enbez := "Art. 62" },
      { enbez := "Art. 63" },
      { enbez := "Art. 63a" },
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
      { enbez := "Art. 74", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2" },
        { label := "3" },
        { label := "4" },
        { label := "5" }] },
      { enbez := "Art. 75" },
      { enbez := "Art. 76" },
      { enbez := "Art. 77" },
      { enbez := "Art. 78" },
      { enbez := "Art. 79" },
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
      { enbez := "Art. 98" },
      { enbez := "Art. 99" },
      { enbez := "Art. 100" },
      { enbez := "Art. 101" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "MUC-A18", giiSlug := "muc_a18", eli := none, jurabk := "Wasserschutzgebiet (Karlsfeld, Feldmoching)", fassungStand := "Stadtrecht Nr. A18, Fassung gültig ab 2003-08-28", sourceSha256 := "757152fcd5dcc17bbedb66e0709ac0fad187b448a454be85eb7f407b8939dcaa", einheit := "§ 8", pfad := { absatz := (some "2") }, byteSpan := (15262, 15282) },
    zitat := "4 WHG und Art. 74 Abs. 6 BayWG zu leisten.",
    zielSlug := "by_baywg", zielEinheit := "Art. 74", zielPfad := { absatz := (some "6") },
    zielEbene := .land, zeitbindung := .dynamisch, funktion := .sonstig }

def zertifikat : Zertifikat :=
  { befundId := "muc_A18:§ 8 Abs. 2->by_baywg:Art. 74 Abs. 6", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["Art. 74 hat: (1); (2); (3); (4); (5)"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisDreistufig zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide +kernel

theorem zertifikat_gilt :
    pruefeVerweisDreistufig zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Muenchen.Certs.M_muc_A18_8_Abs_2_by_baywg_Art_74_Abs_6_538b5850
