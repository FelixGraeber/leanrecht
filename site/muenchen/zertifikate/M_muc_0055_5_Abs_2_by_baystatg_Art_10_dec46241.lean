-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0055:§ 5 Abs. 2->by_baystatg:Art. 10`

StatistikS § 5 Abs. 2 verweist (München → Freistaat Bayern) auf Art. 10 BayStatG — Prüfstatus .zielAufgehoben.

* Satzung: Stadtrecht Nr. 55 (StatistikS) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/55.html
* Kategorie: `LandVerweis`, Konfidenz: `Hoch`
* Fundtext: „Art. 10 BayStatG“
* Zitat: „1 BayStatG bedarf die Statistik einer Genehmigung durch den Statistischen Genehmigungsausschuss (Art. 10 BayStatG).“
* Quelle: `data/muenchen/ortsrecht/0055.md` (SHA-256 `ba5f14644c3c52e32c19fd0f161a945c738a70a29a82b794f5d59a69c84cb64b`), Bytes [6883, 6899)
* Ziel: BayStatG Art. 10 — Art. 10 ist aufgehoben (Art. 10 (aufgehoben)) (SHA-256 `d3474d7d12f79b2b4d74cd5afd40418e935c373e3cfb186b80eb3cbb4429e556`, Datei `baystatg/art-010.md` SHA-256 `ee731c0715fa93dfc08ce84193ba0f2167cc06ab1c30fc78c56409d1d92b8a6e`)
* Fassung des Ziels: Stand unbekannt
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/55/version1/0.html): `echter_fehler` — Art. 10 BayStatG (Statistischer Genehmigungsausschuss) ist im Bayerischen Statistikgesetz ersatzlos aufgehoben; der Genehmigungsvorbehalt in § 5 Abs. 2 verweist ins Leere.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.M_muc_0055_5_Abs_2_by_baystatg_Art_10_dec46241
open LeanRecht LeanRecht.Muenchen

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BayStatG"
    giiSlug := "by_baystatg"
    sourceSha256 := "d3474d7d12f79b2b4d74cd5afd40418e935c373e3cfb186b80eb3cbb4429e556"
    fassungStand := "Stand unbekannt"
    vollstaendig := true
    einheiten := [
      { enbez := "Art. 1" },
      { enbez := "Art. 2" },
      { enbez := "Art. 3" },
      { enbez := "Art. 4" },
      { enbez := "Art. 5" },
      { enbez := "Art. 6" },
      { enbez := "Art. 7", status := .weggefallen },
      { enbez := "Art. 8" },
      { enbez := "Art. 9" },
      { enbez := "Art. 10", status := .weggefallen },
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
      { enbez := "Art. 25a" },
      { enbez := "Art. 25b" },
      { enbez := "Art. 25c" },
      { enbez := "Art. 25d" },
      { enbez := "Art. 25e" },
      { enbez := "Art. 26" },
      { enbez := "Art. 27" },
      { enbez := "Art. 28" },
      { enbez := "Art. 28a" },
      { enbez := "Art. 28b" },
      { enbez := "Art. 29" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "MUC-55", giiSlug := "muc_0055", eli := none, jurabk := "StatistikS", fassungStand := "Stadtrecht Nr. 55, Fassung gültig ab 1992-06-10", sourceSha256 := "ba5f14644c3c52e32c19fd0f161a945c738a70a29a82b794f5d59a69c84cb64b", einheit := "§ 5", pfad := { absatz := (some "2") }, byteSpan := (6883, 6899) },
    zitat := "1 BayStatG bedarf die Statistik einer Genehmigung durch den Statistischen Genehmigungsausschuss (Art. 10 BayStatG).",
    zielSlug := "by_baystatg", zielEinheit := "Art. 10", zielPfad := {},
    zielEbene := .land, zeitbindung := .dynamisch, funktion := .sonstig }

def zertifikat : Zertifikat :=
  { befundId := "muc_0055:§ 5 Abs. 2->by_baystatg:Art. 10", verweis := verweis, status := .zielAufgehoben,
    gegenbeleg := .keiner,
    hinweise := ["Art. 10 ist aufgehoben (Art. 10 (aufgehoben))"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisDreistufig zielIndex verweis = .zielAufgehoben := by decide +kernel

theorem zertifikat_gilt :
    pruefeVerweisDreistufig zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Muenchen.Certs.M_muc_0055_5_Abs_2_by_baystatg_Art_10_dec46241
