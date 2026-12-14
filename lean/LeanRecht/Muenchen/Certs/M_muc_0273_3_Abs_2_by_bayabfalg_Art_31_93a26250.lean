-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0273:§ 3 Abs. 2->by_bayabfalg:Art. 31`

Gewerbe- und Bauabfallentsorgungssatzung § 3 Abs. 2 verweist (München → Freistaat Bayern) auf Art. 31 BayAbfG — Prüfstatus .zielFehltInVollstaendigemDokument.

* Satzung: Stadtrecht Nr. 273 (Gewerbe- und Bauabfallentsorgungssatzung) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/273.html
* Kategorie: `LandVerweis`, Konfidenz: `Hoch`
* Fundtext: „Art. 31 BayAbfG“
* Zitat: „Art. 31 BayAbfG in der Fassung der Neubekanntmachung vom 09.08.1996 bleibt unberührt.“
* Quelle: `data/muenchen/ortsrecht/0273.md` (SHA-256 `ed3c83e09f83beb20b7c8b437b93edb3d22c9d990013cab27fff3888af88dcf1`), Bytes [9054, 9069)
* Ziel: BayAbfG Art. 31 — Art. 31 existiert nicht (30 Einheiten, letzte Art. 30) (SHA-256 `7303f8e661118a1dce0ff515c3f1651303c2f3242f8d0fd219a4601cbb9f981b`)
* Fassung des Ziels: Stand unbekannt
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/273/version9/0.html): `echter_fehler`, Nachfolgenorm Art. 27 BayAbfG — Das BayAbfG umfasst seit der Neubekanntmachung vom 09.08.1996 nur 30 Artikel (Art. 30 Inkrafttreten). Die gemeinte Vorschrift zur Beseitigung verbotener Ablagerungen ist seit 1996 Art. 27 BayAbfG; der Verweis auf Art. 31 überlebte bis in die Fassung vom 01.07.2026.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.M_muc_0273_3_Abs_2_by_bayabfalg_Art_31_93a26250
open LeanRecht LeanRecht.Muenchen

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BayAbfAlG"
    giiSlug := "by_bayabfalg"
    sourceSha256 := "7303f8e661118a1dce0ff515c3f1651303c2f3242f8d0fd219a4601cbb9f981b"
    fassungStand := "Stand unbekannt"
    vollstaendig := true
    einheiten := [
      { enbez := "Art. 1" },
      { enbez := "Art. 2" },
      { enbez := "Art. 3" },
      { enbez := "Art. 4" },
      { enbez := "Art. 5" },
      { enbez := "Art. 6", status := .weggefallen },
      { enbez := "Art. 7" },
      { enbez := "Art. 8" },
      { enbez := "Art. 9" },
      { enbez := "Art. 10" },
      { enbez := "Art. 11" },
      { enbez := "Art. 12" },
      { enbez := "Art. 13" },
      { enbez := "Art. 14" },
      { enbez := "Art. 15", status := .weggefallen },
      { enbez := "Art. 16", status := .weggefallen },
      { enbez := "Art. 17", status := .weggefallen },
      { enbez := "Art. 18", status := .weggefallen },
      { enbez := "Art. 19", status := .weggefallen },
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
      { enbez := "Art. 30" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "MUC-273", giiSlug := "muc_0273", eli := none, jurabk := "Gewerbe- und Bauabfallentsorgungssatzung", fassungStand := "Stadtrecht Nr. 273, Fassung gültig ab 2026-07-01", sourceSha256 := "ed3c83e09f83beb20b7c8b437b93edb3d22c9d990013cab27fff3888af88dcf1", einheit := "§ 3", pfad := { absatz := (some "2") }, byteSpan := (9054, 9069) },
    zitat := "Art. 31 BayAbfG in der Fassung der Neubekanntmachung vom 09.08.1996 bleibt unberührt.",
    zielSlug := "by_bayabfalg", zielEinheit := "Art. 31", zielPfad := {},
    zielEbene := .land, zeitbindung := .dynamisch, funktion := .sonstig }

def zertifikat : Zertifikat :=
  { befundId := "muc_0273:§ 3 Abs. 2->by_bayabfalg:Art. 31", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["Art. 31 existiert nicht (30 Einheiten, letzte Art. 30)"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisDreistufig zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide +kernel

theorem zertifikat_gilt :
    pruefeVerweisDreistufig zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Muenchen.Certs.M_muc_0273_3_Abs_2_by_bayabfalg_Art_31_93a26250
