-- leanrecht:generated (muenchen-scan) — nicht von Hand bearbeiten
import LeanRecht.Muenchen.Kernel

/-!
# Münchner Befund `muc_0705:§ 34 Abs. 2->by_bayeug:Art. 86 Abs. 9`

FachakademieS (Darstellende Kunst, Studien- und PrüfungsS) § 34 Abs. 2 verweist (München → Freistaat Bayern) auf Art. 86 Abs. 9 BayEUG — Prüfstatus .zielFehltInVollstaendigemDokument.

* Satzung: Stadtrecht Nr. 705 (FachakademieS (Darstellende Kunst, Studien- und PrüfungsS)) — https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/705.html
* Kategorie: `LandVerweis`, Konfidenz: `Hoch`
* Fundtext: „Art. 86 Abs. 9 BayEUG“
* Zitat: „seine/ihre Erziehungsberechtigten sind gleichzeitig unter angemessener Fristsetzung auf die Möglichkeit zur Stellungnahme und ihrer Rechte nach Art. 86 Abs. 9 BayEUG hinzuweisen.“
* Quelle: `data/muenchen/ortsrecht/0705.md` (SHA-256 `54db172df1fd4e87673b1a3275508fca76b51c044be0c28fa7f976b23ca8a127`), Bytes [32236, 32257)
* Ziel: BayEUG Art. 86 Abs. 9 — Art. 86 hat: (1); (2); (3); (4) (SHA-256 `5aa3ea105d07e09ad51a5cb598b66cece65c26be1e9504506e30f7955fd37b34`, Datei `bayeug/art-086.md` SHA-256 `c9aaed7a3e9b37e4bde65689045a27ddb42ec680d84e8d09aa24433771a7c622`)
* Fassung des Ziels: Stand unbekannt
* Gegenbeleg: .keiner
* Live-Audit 2026-12-14 (https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/705/version1/0.html): `echter_fehler`, Nachfolgenorm Art. 88 Abs. 4 BayEUG — Die Anhörung bei Ordnungsmaßnahmen regelt heute Art. 88 Abs. 4 BayEUG.
* Reichweite: Der Satz beweist den Prüfstatus gegen den gespeicherten Zielindex; das juristische Urteil stammt aus dem Live-Audit, nicht aus Lean.
-/

namespace LeanRecht.Muenchen.Certs.M_muc_0705_34_Abs_2_by_bayeug_Art_86_Abs_9_05d2fca4
open LeanRecht LeanRecht.Muenchen

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BayEUG"
    giiSlug := "by_bayeug"
    sourceSha256 := "5aa3ea105d07e09ad51a5cb598b66cece65c26be1e9504506e30f7955fd37b34"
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
      { enbez := "Art. 32a" },
      { enbez := "Art. 33" },
      { enbez := "Art. 34" },
      { enbez := "Art. 35" },
      { enbez := "Art. 36" },
      { enbez := "Art. 37" },
      { enbez := "Art. 37a", status := .weggefallen },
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
      { enbez := "Art. 57a" },
      { enbez := "Art. 58" },
      { enbez := "Art. 59" },
      { enbez := "Art. 60" },
      { enbez := "Art. 60a" },
      { enbez := "Art. 61" },
      { enbez := "Art. 62" },
      { enbez := "Art. 62a" },
      { enbez := "Art. 63" },
      { enbez := "Art. 64" },
      { enbez := "Art. 65" },
      { enbez := "Art. 66" },
      { enbez := "Art. 67" },
      { enbez := "Art. 68" },
      { enbez := "Art. 69" },
      { enbez := "Art. 70" },
      { enbez := "Art. 71", status := .weggefallen },
      { enbez := "Art. 72", status := .weggefallen },
      { enbez := "Art. 73" },
      { enbez := "Art. 74" },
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
      { enbez := "Art. 85a" },
      { enbez := "Art. 86", gliederungBekannt := true, absaetze := [
        { label := "1" },
        { label := "2", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" },
          { label := "5" },
          { label := "6" },
          { label := "7" },
          { label := "8" },
          { label := "9" },
          { label := "10" }] },
        { label := "3", nummern := [
          { label := "1" },
          { label := "2" },
          { label := "3" },
          { label := "4" }] },
        { label := "4" }] },
      { enbez := "Art. 87" },
      { enbez := "Art. 88" },
      { enbez := "Art. 88a", status := .weggefallen },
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
      { enbez := "Art. 101" },
      { enbez := "Art. 102" },
      { enbez := "Art. 103" },
      { enbez := "Art. 104" },
      { enbez := "Art. 105" },
      { enbez := "Art. 106" },
      { enbez := "Art. 107" },
      { enbez := "Art. 108" },
      { enbez := "Art. 109" },
      { enbez := "Art. 110" },
      { enbez := "Art. 110a" },
      { enbez := "Art. 111" },
      { enbez := "Art. 112" },
      { enbez := "Art. 113" },
      { enbez := "Art. 113a" },
      { enbez := "Art. 113b" },
      { enbez := "Art. 113c" },
      { enbez := "Art. 114" },
      { enbez := "Art. 115" },
      { enbez := "Art. 116" },
      { enbez := "Art. 117" },
      { enbez := "Art. 118" },
      { enbez := "Art. 119" },
      { enbez := "Art. 120" },
      { enbez := "Art. 121" },
      { enbez := "Art. 122" },
      { enbez := "Art. 123" },
      { enbez := "Art. 124" },
      { enbez := "Art. 125" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "MUC-705", giiSlug := "muc_0705", eli := none, jurabk := "FachakademieS (Darstellende Kunst, Studien- und PrüfungsS)", fassungStand := "Stadtrecht Nr. 705, Fassung gültig ab 2008-12-01", sourceSha256 := "54db172df1fd4e87673b1a3275508fca76b51c044be0c28fa7f976b23ca8a127", einheit := "§ 34", pfad := { absatz := (some "2") }, byteSpan := (32236, 32257) },
    zitat := "seine/ihre Erziehungsberechtigten sind gleichzeitig unter angemessener Fristsetzung auf die Möglichkeit zur Stellungnahme und ihrer Rechte nach Art. 86 Abs. 9 BayEUG hinzuweisen.",
    zielSlug := "by_bayeug", zielEinheit := "Art. 86", zielPfad := { absatz := (some "9") },
    zielEbene := .land, zeitbindung := .dynamisch, funktion := .sonstig }

def zertifikat : Zertifikat :=
  { befundId := "muc_0705:§ 34 Abs. 2->by_bayeug:Art. 86 Abs. 9", verweis := verweis, status := .zielFehltInVollstaendigemDokument,
    gegenbeleg := .keiner,
    hinweise := ["Art. 86 hat: (1); (2); (3); (4)"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisDreistufig zielIndex verweis = .zielFehltInVollstaendigemDokument := by decide +kernel

theorem zertifikat_gilt :
    pruefeVerweisDreistufig zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Muenchen.Certs.M_muc_0705_34_Abs_2_by_bayeug_Art_86_Abs_9_05d2fca4
