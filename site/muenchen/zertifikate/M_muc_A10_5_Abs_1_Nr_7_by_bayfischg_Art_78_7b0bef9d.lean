-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_A10:§ 5 Abs. 1 Nr. 7->by_bayfischg:Art. 78`

NaturschutzgebieteV (Schwarzhölzl) § 5 Abs. 1 Nr. 7 verweist (München → Freistaat Bayern) auf Art. 78 Bayerisches Fischereigesetz — Prüfstatus .zielFehltInVollstaendigemDokument.

* Satzung: Stadtrecht Nr. A10 (NaturschutzgebieteV (Schwarzhölzl)) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/A10.html
* Kategorie: `LandVerweis`, Konfidenz: `Mittel`
* Fundtext: „Art. 78“
* Zitat: „Unterhaltungsmaßnahmen an den Gewässern im gesetzlich zulässigen Umfang und Maßnahmen nach Art. 78 Bayerisches Fischereigesetz mit Zustimmung der Landeshauptstadt München oder des zuständigen Landratsamts sowie die Gewässeraufsicht;“
* Quelle: `data/muenchen/ortsrecht/A10.md` (SHA-256 `e7f9443f92a35eec9beab3a113dcbd910eb27f3b12c2c3b0c9f99e3efcad3df7`), Bytes [8389, 8396)
* Ziel: BayFiG Art. 78 — Art. 78 existiert nicht (69 Einheiten, letzte Art. 69) [Bezeichnung nachgestellt (ohne Artikel)] (SHA-256 `5f8f8a55f4ed470dd70822df15ff1d95394c89e0ab16f392ce5c486bea9d8143`)
* Fassung des Ziels: Stand unbekannt
* Gegenbeleg: .keiner
* Erlassbehörde: Regierung von Oberbayern (nicht die Landeshauptstadt)
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/A10/version1/0.html): `gegenbeleg`, Nachfolgenorm Art. 58 BayFiG — Gegenbeleg / Fortgeltung wie bei Nr. 880114. Erlassbehörde ist die Regierung von Oberbayern, nicht die Landeshauptstadt.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.M_muc_A10_5_Abs_1_Nr_7_by_bayfischg_Art_78_7b0bef9d
open LeanRecht LeanRecht.Muenchen

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BayFischG"
    giiSlug := "by_bayfischg"
    sourceSha256 := "5f8f8a55f4ed470dd70822df15ff1d95394c89e0ab16f392ce5c486bea9d8143"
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
      { enbez := "Art. 62" },
      { enbez := "Art. 63" },
      { enbez := "Art. 64" },
      { enbez := "Art. 65" },
      { enbez := "Art. 66" },
      { enbez := "Art. 67" },
      { enbez := "Art. 68" },
      { enbez := "Art. 69" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "MUC-A10", giiSlug := "muc_a10", eli := none, jurabk := "NaturschutzgebieteV (Schwarzhölzl)", fassungStand := "Stadtrecht Nr. A10, Fassung gültig ab 1993-12-17", sourceSha256 := "e7f9443f92a35eec9beab3a113dcbd910eb27f3b12c2c3b0c9f99e3efcad3df7", einheit := "§ 5", pfad := { absatz := (some "1"), nummer := (some "7") }, byteSpan := (8389, 8396) },
    zitat := "Unterhaltungsmaßnahmen an den Gewässern im gesetzlich zulässigen Umfang und Maßnahmen nach Art. 78 Bayerisches Fischereigesetz mit Zustimmung der Landeshauptstadt München oder des zuständigen Landratsamts sowie die Gewässeraufsicht;",
    zielSlug := "by_bayfischg", zielEinheit := "Art. 78", zielPfad := {},
    zielEbene := .land, zeitbindung := .dynamisch, funktion := .sonstig }

def zertifikat : Zertifikat :=
  { befundId := "muc_A10:§ 5 Abs. 1 Nr. 7->by_bayfischg:Art. 78", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["Art. 78 existiert nicht (69 Einheiten, letzte Art. 69) [Bezeichnung nachgestellt (ohne Artikel)]"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisDreistufig zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide +kernel

theorem zertifikat_gilt :
    pruefeVerweisDreistufig zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Muenchen.Certs.M_muc_A10_5_Abs_1_Nr_7_by_bayfischg_Art_78_7b0bef9d
