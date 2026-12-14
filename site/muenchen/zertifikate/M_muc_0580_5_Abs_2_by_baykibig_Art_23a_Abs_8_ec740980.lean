-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0580:§ 5 Abs. 2->by_baykibig:Art. 23a Abs. 8`

Gebührensatzung § 5 Abs. 2 verweist (München → Freistaat Bayern) auf Art. 23a Abs. 8 Bayerisches Kinderbildungs- und -betreuungsgesetz — Prüfstatus .zielAufgehoben.

* Satzung: Stadtrecht Nr. 580 (Gebührensatzung) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/580.html
* Kategorie: `LandVerweis`, Konfidenz: `Hoch`
* Fundtext: „Art. 23a Abs. 8“
* Zitat: „in dem das Kind das dritte Lebensjahr vollendet (Art. 23a Abs. 8 Bayerisches Kinderbildungs- und -betreuungsgesetz).“
* Quelle: `data/muenchen/ortsrecht/0580.md` (SHA-256 `80daf29aaf3912fa6d1669662dd202466ef2dea0227b4192083d8df17c891278`), Bytes [9121, 9136)
* Ziel: BayKiBiG Art. 23a Abs. 8 — Art. 23a ist aufgehoben (Art. 23a (aufgehoben)) [Bezeichnung nachgestellt (ohne Artikel)] (SHA-256 `77fa3296df72fa180f304d3880eef275ede07c9a06c1ea9fa4b9dc746ab3347c`, Datei `baykibig/art-023a.md` SHA-256 `a594e98a12e3c8382d37f406adc71145ce6b12dddf18ea3b238ec6558b71fea3`)
* Fassung des Ziels: Stand unbekannt
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/580/version6/0.html): `gegenbeleg`, Nachfolgenorm Art. 34 Abs. 4 BayKiBiG (Weiteranwendung) — Art. 23a BayKiBiG ist aufgehoben; Art. 34 Abs. 4 ordnet seine Weiteranwendung für vor dem 1. Januar 2025 geborene Kinder ausdrücklich an. Für diesen Jahrgangsbereich trägt die Übergangsvorschrift den Verweis.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.M_muc_0580_5_Abs_2_by_baykibig_Art_23a_Abs_8_ec740980
open LeanRecht LeanRecht.Muenchen

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BayKiBiG"
    giiSlug := "by_baykibig"
    sourceSha256 := "77fa3296df72fa180f304d3880eef275ede07c9a06c1ea9fa4b9dc746ab3347c"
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
      { enbez := "Art. 9a" },
      { enbez := "Art. 9b" },
      { enbez := "Art. 10" },
      { enbez := "Art. 11" },
      { enbez := "Art. 12" },
      { enbez := "Art. 13" },
      { enbez := "Art. 14" },
      { enbez := "Art. 14a" },
      { enbez := "Art. 15" },
      { enbez := "Art. 16" },
      { enbez := "Art. 17" },
      { enbez := "Art. 18" },
      { enbez := "Art. 19" },
      { enbez := "Art. 20" },
      { enbez := "Art. 20a" },
      { enbez := "Art. 21" },
      { enbez := "Art. 22" },
      { enbez := "Art. 23" },
      { enbez := "Art. 23a", status := .weggefallen },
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
      { enbez := "Art. 34" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "MUC-580", giiSlug := "muc_0580", eli := none, jurabk := "Gebührensatzung", fassungStand := "Stadtrecht Nr. 580, Fassung gültig ab 2024-08-31", sourceSha256 := "80daf29aaf3912fa6d1669662dd202466ef2dea0227b4192083d8df17c891278", einheit := "§ 5", pfad := { absatz := (some "2") }, byteSpan := (9121, 9136) },
    zitat := "in dem das Kind das dritte Lebensjahr vollendet (Art. 23a Abs. 8 Bayerisches Kinderbildungs- und -betreuungsgesetz).",
    zielSlug := "by_baykibig", zielEinheit := "Art. 23a", zielPfad := { absatz := (some "8") },
    zielEbene := .land, zeitbindung := .dynamisch, funktion := .sonstig }

def zertifikat : Zertifikat :=
  { befundId := "muc_0580:§ 5 Abs. 2->by_baykibig:Art. 23a Abs. 8", verweis := verweis, status := .zielAufgehoben,
    gegenbeleg := .keiner,
    hinweise := ["Art. 23a ist aufgehoben (Art. 23a (aufgehoben)) [Bezeichnung nachgestellt (ohne Artikel)]"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisDreistufig zielIndex verweis = .zielAufgehoben := by decide +kernel

theorem zertifikat_gilt :
    pruefeVerweisDreistufig zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Muenchen.Certs.M_muc_0580_5_Abs_2_by_baykibig_Art_23a_Abs_8_ec740980
