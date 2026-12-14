-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0580:§ 4->sgb_8:§ 58a`

Gebührensatzung § 4 verweist (München → Bund) auf § 58a Achten Buchs Sozialgesetzbuch — Prüfstatus .zielFehltInVollstaendigemDokument.

* Satzung: Stadtrecht Nr. 580 (Gebührensatzung) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/580.html
* Kategorie: `BundVerweis`, Konfidenz: `Hoch`
* Fundtext: „§ 58a des Achten Buchs Sozialgesetzbuch“
* Zitat: „§ 58a des Achten Buchs Sozialgesetzbuch ist zum Nachweis des alleinigen Sorgerechts vorzulegen.“
* Quelle: `data/muenchen/ortsrecht/0580.md` (SHA-256 `80daf29aaf3912fa6d1669662dd202466ef2dea0227b4192083d8df17c891278`), Bytes [7057, 7097)
* Ziel: SGB 8 § 58a — § 58a existiert nicht (167 Einheiten, letzte § 108, verwandt: § 58) (SHA-256 `5459f24f5c9a46dc81e73ab3c0465808480df98dcdba8f079b1104e99d37d078`)
* Fassung des Ziels: Neuf: Neugefasst durch Bek. v. 11.9.2012 I 2022;
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/580/version6/0.html): `echter_fehler`, Nachfolgenorm § 58 Abs. 2 SGB VIII — Für die Bescheinigung über die Alleinsorge steht noch § 58a SGB VIII; die schriftliche Auskunft regelt heute § 58 Abs. 2 SGB VIII.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.M_muc_0580_4_sgb_8_58a_e6668f11
open LeanRecht LeanRecht.Muenchen

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR111630990"
    giiSlug := "sgb_8"
    sourceSha256 := "5459f24f5c9a46dc81e73ab3c0465808480df98dcdba8f079b1104e99d37d078"
    fassungStand := "Neuf: Neugefasst durch Bek. v. 11.9.2012 I 2022;"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht" },
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 3" },
      { enbez := "§ 4" },
      { enbez := "§ 4a" },
      { enbez := "§ 5" },
      { enbez := "§ 6" },
      { enbez := "§ 7" },
      { enbez := "§ 8" },
      { enbez := "§ 8a" },
      { enbez := "§ 8b" },
      { enbez := "§ 9" },
      { enbez := "§ 9a" },
      { enbez := "§ 9b" },
      { enbez := "§ 10" },
      { enbez := "§ 10a" },
      { enbez := "§ 10b" },
      { enbez := "§ 11" },
      { enbez := "§ 12" },
      { enbez := "§ 13" },
      { enbez := "§ 13a" },
      { enbez := "§ 14" },
      { enbez := "§ 15" },
      { enbez := "§ 16" },
      { enbez := "§ 17" },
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
      { enbez := "§ 35a" },
      { enbez := "§ 36" },
      { enbez := "§ 36a" },
      { enbez := "§ 36b" },
      { enbez := "§ 37" },
      { enbez := "§ 37a" },
      { enbez := "§ 37b" },
      { enbez := "§ 37c" },
      { enbez := "§ 38" },
      { enbez := "§ 39" },
      { enbez := "§ 40" },
      { enbez := "§ 41" },
      { enbez := "§ 41a" },
      { enbez := "§ 42" },
      { enbez := "§ 42a" },
      { enbez := "§ 42b" },
      { enbez := "§ 42c" },
      { enbez := "§ 42d" },
      { enbez := "§ 42e" },
      { enbez := "§ 42f" },
      { enbez := "§ 43" },
      { enbez := "§ 44" },
      { enbez := "§ 45" },
      { enbez := "§ 45a" },
      { enbez := "§ 46" },
      { enbez := "§ 47" },
      { enbez := "§ 48" },
      { enbez := "§ 48a" },
      { enbez := "§ 49" },
      { enbez := "§ 50" },
      { enbez := "§ 51" },
      { enbez := "§ 52" },
      { enbez := "§ 52a" },
      { enbez := "§ 53" },
      { enbez := "§ 53a" },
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
      { enbez := "§ 67", status := .weggefallen },
      { enbez := "§ 68" },
      { enbez := "§ 69" },
      { enbez := "§ 70" },
      { enbez := "§ 71" },
      { enbez := "§ 72" },
      { enbez := "§ 72a" },
      { enbez := "§ 73" },
      { enbez := "§ 74" },
      { enbez := "§ 74a" },
      { enbez := "§ 75" },
      { enbez := "§ 76" },
      { enbez := "§ 77" },
      { enbez := "§ 78" },
      { enbez := "§ 78a" },
      { enbez := "§ 78b" },
      { enbez := "§ 78c" },
      { enbez := "§ 78d" },
      { enbez := "§ 78e" },
      { enbez := "§ 78f" },
      { enbez := "§ 78g" },
      { enbez := "§ 79" },
      { enbez := "§ 79a" },
      { enbez := "§ 80" },
      { enbez := "§ 81" },
      { enbez := "§ 82" },
      { enbez := "§ 83" },
      { enbez := "§ 84" },
      { enbez := "§ 85" },
      { enbez := "§ 86" },
      { enbez := "§ 86a" },
      { enbez := "§ 86b" },
      { enbez := "§ 86c" },
      { enbez := "§ 86d" },
      { enbez := "§ 87" },
      { enbez := "§ 87a" },
      { enbez := "§ 87b" },
      { enbez := "§ 87c" },
      { enbez := "§ 87d" },
      { enbez := "§ 87e" },
      { enbez := "§ 88" },
      { enbez := "§ 88a" },
      { enbez := "§ 89" },
      { enbez := "§ 89a" },
      { enbez := "§ 89b" },
      { enbez := "§ 89c" },
      { enbez := "§ 89d" },
      { enbez := "§ 89e" },
      { enbez := "§ 89f" },
      { enbez := "§ 89g" },
      { enbez := "§ 89h" },
      { enbez := "§ 90" },
      { enbez := "§ 91" },
      { enbez := "§ 92" },
      { enbez := "§ 93" },
      { enbez := "§ 94" },
      { enbez := "§ 95" },
      { enbez := "§ 96", status := .weggefallen },
      { enbez := "§ 97" },
      { enbez := "§ 97a" },
      { enbez := "§ 97b", status := .weggefallen },
      { enbez := "§ 97c" },
      { enbez := "§ 98" },
      { enbez := "§ 99" },
      { enbez := "§ 100" },
      { enbez := "§ 101" },
      { enbez := "§ 102" },
      { enbez := "§ 103" },
      { enbez := "§ 104" },
      { enbez := "§ 105" },
      { enbez := "§ 106" },
      { enbez := "§ 107", status := .weggefallen },
      { enbez := "§ 108" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "MUC-580", giiSlug := "muc_0580", eli := none, jurabk := "Gebührensatzung", fassungStand := "Stadtrecht Nr. 580, Fassung gültig ab 2024-08-31", sourceSha256 := "80daf29aaf3912fa6d1669662dd202466ef2dea0227b4192083d8df17c891278", einheit := "§ 4", pfad := {}, byteSpan := (7057, 7097) },
    zitat := "§ 58a des Achten Buchs Sozialgesetzbuch ist zum Nachweis des alleinigen Sorgerechts vorzulegen.",
    zielSlug := "sgb_8", zielEinheit := "§ 58a", zielPfad := {},
    zielEbene := .externBund, zeitbindung := .dynamisch, funktion := .sonstig }

def zertifikat : Zertifikat :=
  { befundId := "muc_0580:§ 4->sgb_8:§ 58a", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["§ 58a existiert nicht (167 Einheiten, letzte § 108, verwandt: § 58)"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisDreistufig zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide +kernel

theorem zertifikat_gilt :
    pruefeVerweisDreistufig zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Muenchen.Certs.M_muc_0580_4_sgb_8_58a_e6668f11
