-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0055:§ 1 Abs. 2 Nr. 2->by_baystatg:Art. 2 Abs. 22`

StatistikS § 1 Abs. 2 Nr. 2 verweist (München → Freistaat Bayern) auf Art. 2 Abs. 22 BayStatG — Prüfstatus .zielFehltInVollstaendigemDokument.

* Satzung: Stadtrecht Nr. 55 (StatistikS) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/55.html
* Kategorie: `LandVerweis`, Konfidenz: `Niedrig`
* Fundtext: „Art. 2, Abs. 2, 22 und 23 BayStatG“
* Zitat: „Erstellung von Statistiken zur Wahrnehmung eigener oder übertragener Aufgaben der Landeshauptstadt München (kommunale Statistik, Art. 2, Abs. 2, 22 und 23 BayStatG), insbesondere Erarbeiten der Datenbasis für Forschungs- und Entwicklungsvorhaben der Stadtverwaltung durch Erfassen, Aufbereiten und Verarbeiten von Daten nach örtlichem Bedür“
* Quelle: `data/muenchen/ortsrecht/0055.md` (SHA-256 `ba5f14644c3c52e32c19fd0f161a945c738a70a29a82b794f5d59a69c84cb64b`), Bytes [1540, 1574)
* Ziel: BayStatG Art. 2 Abs. 22 — Art. 2 hat: (1); (2); (3); (4); (5) (SHA-256 `d3474d7d12f79b2b4d74cd5afd40418e935c373e3cfb186b80eb3cbb4429e556`, Datei `baystatg/art-002.md` SHA-256 `f3b6cf17e0283c5e96fdcdfb006494b90ccd04873991fc97af683d3e46431727`)
* Fassung des Ziels: Stand unbekannt
* Gegenbeleg: (.herausgeberHinweis "Mehrdeutige Aufzählung im Wortlaut: „Art. 2, Abs. 2, 22 und 23 BayStatG“ meint mutmaßlich Art. 22 (aktiv im Zielgesetz), nicht Art. 2 Abs. 22.")
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/55/version1/0.html): `fehlalarm` — Parser-Fehlalarm: Die Satzung nennt Art. 2 Abs. 2 sowie Art. 22 und Art. 23 BayStatG (Zulässigkeit und Anordnung kommunaler Statistiken); alle drei Artikel existieren.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.M_muc_0055_1_Abs_2_Nr_2_by_baystatg_Art_2_Abs_22_322f5c12
open LeanRecht LeanRecht.Muenchen

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BayStatG"
    giiSlug := "by_baystatg"
    sourceSha256 := "d3474d7d12f79b2b4d74cd5afd40418e935c373e3cfb186b80eb3cbb4429e556"
    fassungStand := "Stand unbekannt"
    vollstaendig := true
    einheiten := [
      { enbez := "Art. 1" },
      { enbez := "Art. 2", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2" },
        { label := "3" },
        { label := "4" },
        { label := "5" }] },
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
  { quelle := { bjnrDoknr := "MUC-55", giiSlug := "muc_0055", eli := none, jurabk := "StatistikS", fassungStand := "Stadtrecht Nr. 55, Fassung gültig ab 1992-06-10", sourceSha256 := "ba5f14644c3c52e32c19fd0f161a945c738a70a29a82b794f5d59a69c84cb64b", einheit := "§ 1", pfad := { absatz := (some "2"), nummer := (some "2") }, byteSpan := (1540, 1574) },
    zitat := "Erstellung von Statistiken zur Wahrnehmung eigener oder übertragener Aufgaben der Landeshauptstadt München (kommunale Statistik, Art. 2, Abs. 2, 22 und 23 BayStatG), insbesondere Erarbeiten der Datenbasis für Forschungs- und Entwicklungsvorhaben der Stadtverwaltung durch Erfassen, Aufbereiten und Verarbeiten von Daten nach örtlichem Bedür",
    zielSlug := "by_baystatg", zielEinheit := "Art. 2", zielPfad := { absatz := (some "22") },
    zielEbene := .land, zeitbindung := .dynamisch, funktion := .sonstig }

def zertifikat : Zertifikat :=
  { befundId := "muc_0055:§ 1 Abs. 2 Nr. 2->by_baystatg:Art. 2 Abs. 22", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := (.herausgeberHinweis "Mehrdeutige Aufzählung im Wortlaut: „Art. 2, Abs. 2, 22 und 23 BayStatG“ meint mutmaßlich Art. 22 (aktiv im Zielgesetz), nicht Art. 2 Abs. 22."),
    hinweise := ["Art. 2 hat: (1); (2); (3); (4); (5)"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisDreistufig zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide +kernel

theorem zertifikat_gilt :
    pruefeVerweisDreistufig zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Muenchen.Certs.M_muc_0055_1_Abs_2_Nr_2_by_baystatg_Art_2_Abs_22_322f5c12
