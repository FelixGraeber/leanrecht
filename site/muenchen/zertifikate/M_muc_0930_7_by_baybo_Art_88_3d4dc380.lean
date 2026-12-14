-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0930:§ 7->by_baybo:Art. 88`

Besondere SiedlungsgebieteVO § 7 verweist (München → Freistaat Bayern) auf Art. 88 BayBO — Prüfstatus .zielFehltInVollstaendigemDokument.

* Satzung: Stadtrecht Nr. 930 (Besondere SiedlungsgebieteVO) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/930.html
* Kategorie: `LandVerweis`, Konfidenz: `Hoch`
* Fundtext: „Art. 88 BayBO“
* Zitat: „Für die Erteilung von Befreiungen und die Gestattung von Ausnahmen gilt Art. 88 BayBO.“
* Quelle: `data/muenchen/ortsrecht/0930.md` (SHA-256 `5fc82381b07f5bd1b0a223aea4811efca045e090fe17f114d374bbf80aa545fc`), Bytes [5348, 5361)
* Ziel: BayBO Art. 88 — Art. 88 existiert nicht (96 Einheiten, letzte Art. 84) (SHA-256 `05fe076d1e4e47aa673bb33826ddf7ed8dcba07656cc844878d4dc36cecd9723`)
* Fassung des Ziels: Stand unbekannt
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/930/version1/0.html): `echter_fehler`, Nachfolgenorm Art. 63 BayBO — Historischer Verweis mit heutigem Zitiermangel: Die datierte Ermächtigungsgrundlage der Präambel belegt keine statische Bindung des operativen § 7.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.M_muc_0930_7_by_baybo_Art_88_3d4dc380
open LeanRecht LeanRecht.Muenchen

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BayBO"
    giiSlug := "by_baybo"
    sourceSha256 := "05fe076d1e4e47aa673bb33826ddf7ed8dcba07656cc844878d4dc36cecd9723"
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
      { enbez := "Art. 44a" },
      { enbez := "Art. 45" },
      { enbez := "Art. 46" },
      { enbez := "Art. 47" },
      { enbez := "Art. 48" },
      { enbez := "Art. 49" },
      { enbez := "Art. 50" },
      { enbez := "Art. 51" },
      { enbez := "Art. 52" },
      { enbez := "Art. 53" },
      { enbez := "Art. 54" },
      { enbez := "Art. 55" },
      { enbez := "Art. 56" },
      { enbez := "Art. 57" },
      { enbez := "Art. 58" },
      { enbez := "Art. 59" },
      { enbez := "Art. 60" },
      { enbez := "Art. 61" },
      { enbez := "Art. 61a" },
      { enbez := "Art. 61b" },
      { enbez := "Art. 62" },
      { enbez := "Art. 62a" },
      { enbez := "Art. 62b" },
      { enbez := "Art. 63" },
      { enbez := "Art. 64" },
      { enbez := "Art. 65" },
      { enbez := "Art. 66" },
      { enbez := "Art. 66a" },
      { enbez := "Art. 67" },
      { enbez := "Art. 68" },
      { enbez := "Art. 69" },
      { enbez := "Art. 70" },
      { enbez := "Art. 71" },
      { enbez := "Art. 72" },
      { enbez := "Art. 73" },
      { enbez := "Art. 73a" },
      { enbez := "Art. 74" },
      { enbez := "Art. 75" },
      { enbez := "Art. 76" },
      { enbez := "Art. 77" },
      { enbez := "Art. 78" },
      { enbez := "Art. 79" },
      { enbez := "Art. 80" },
      { enbez := "Art. 80a" },
      { enbez := "Art. 81" },
      { enbez := "Art. 81a" },
      { enbez := "Art. 82" },
      { enbez := "Art. 82a" },
      { enbez := "Art. 82b" },
      { enbez := "Art. 82c" },
      { enbez := "Art. 83" },
      { enbez := "Art. 84" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "MUC-930", giiSlug := "muc_0930", eli := none, jurabk := "Besondere SiedlungsgebieteVO", fassungStand := "Stadtrecht Nr. 930, Fassung gültig ab 2008-02-11", sourceSha256 := "5fc82381b07f5bd1b0a223aea4811efca045e090fe17f114d374bbf80aa545fc", einheit := "§ 7", pfad := {}, byteSpan := (5348, 5361) },
    zitat := "Für die Erteilung von Befreiungen und die Gestattung von Ausnahmen gilt Art. 88 BayBO.",
    zielSlug := "by_baybo", zielEinheit := "Art. 88", zielPfad := {},
    zielEbene := .land, zeitbindung := .dynamisch, funktion := .sonstig }

def zertifikat : Zertifikat :=
  { befundId := "muc_0930:§ 7->by_baybo:Art. 88", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["Art. 88 existiert nicht (96 Einheiten, letzte Art. 84)"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisDreistufig zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide +kernel

theorem zertifikat_gilt :
    pruefeVerweisDreistufig zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Muenchen.Certs.M_muc_0930_7_by_baybo_Art_88_3d4dc380
