-- leanrecht:generated (scan-sanctions) — nicht von Hand bearbeiten
import LeanRecht.Kernel

/-!
# Befund `b_rsg_2007:§ 50 Abs. 2 Nr. 22->b_rsg_2007:§ 26e Satz 1#IntraBezugsnormGebrochen`

BörsG 2007 § 50 Abs. 2 Nr. 22 verweist auf § 26e Satz 1 b_rsg_2007 – Ziel 
  zielAufgehoben

* Kategorie: `IntraBezugsnormGebrochen`, Konfidenz: hoch
* Fundtext: „§ 26e Satz 1“
* Quelle: `data/gii/xml/b_rsg_2007/BJNR135100007.xml` (SHA-256 `0f04580da25b8e91778e85dc68ad7a75b12fe4fcbda88df80464dfd2979aa7e9`), Bytes [221046, 221213)
* Fassung: Stand: Zuletzt geändert durch Art. 21 G v. 4.2.2026 I Nr. 33
* Ziel: BörsG 2007 § 26e ist weggefallen
* Gegenbeleg: (.uebergangsvorschrift "BörsG 2007 § 53: § 26e findet bis zum 27. Februar 2023 keine Anwendung.")
-/

namespace LeanRecht.Certs.B_b_rsg_2007_50_Abs_2_Nr_22_b_rsg_2007_26e_Satz_1_IntraBezugsn_04a23f66
open LeanRecht

def zielIndex : DokumentIndex :=
  { bjnrDoknr := "BJNR135100007"
    giiSlug := "b_rsg_2007"
    sourceSha256 := "0f04580da25b8e91778e85dc68ad7a75b12fe4fcbda88df80464dfd2979aa7e9"
    fassungStand := "Stand: Zuletzt geändert durch Art. 21 G v. 4.2.2026 I Nr. 33"
    vollstaendig := true
    einheiten := [
      { enbez := "Inhaltsübersicht" },
      { enbez := "§ 1" },
      { enbez := "§ 2" },
      { enbez := "§ 3" },
      { enbez := "§ 3a" },
      { enbez := "§ 3b" },
      { enbez := "§ 3c" },
      { enbez := "§ 3d" },
      { enbez := "§ 4" },
      { enbez := "§ 4a" },
      { enbez := "§ 4b" },
      { enbez := "§ 5" },
      { enbez := "§ 6" },
      { enbez := "§ 7" },
      { enbez := "§ 8" },
      { enbez := "§ 9" },
      { enbez := "§ 10" },
      { enbez := "§ 11" },
      { enbez := "§ 12" },
      { enbez := "§ 13" },
      { enbez := "§ 14", status := .weggefallen },
      { enbez := "§ 15" },
      { enbez := "§ 16" },
      { enbez := "§ 17" },
      { enbez := "§ 18" },
      { enbez := "§ 19" },
      { enbez := "§ 19a" },
      { enbez := "§ 20" },
      { enbez := "§ 21" },
      { enbez := "§ 22" },
      { enbez := "§ 22a", status := .weggefallen },
      { enbez := "§ 22b" },
      { enbez := "§ 23" },
      { enbez := "§ 24" },
      { enbez := "§ 25" },
      { enbez := "§ 26" },
      { enbez := "§ 26a" },
      { enbez := "§ 26b" },
      { enbez := "§ 26c" },
      { enbez := "§ 26d" },
      { enbez := "§ 26e", status := .weggefallen },
      { enbez := "§ 26f" },
      { enbez := "§ 26g" },
      { enbez := "§ 26h" },
      { enbez := "§ 27" },
      { enbez := "§ 28" },
      { enbez := "§ 29" },
      { enbez := "§ 30" },
      { enbez := "§ 31", status := .weggefallen },
      { enbez := "§ 32" },
      { enbez := "§ 33" },
      { enbez := "§ 34" },
      { enbez := "§ 35" },
      { enbez := "§ 36" },
      { enbez := "§ 37" },
      { enbez := "§ 38" },
      { enbez := "§ 39" },
      { enbez := "§ 40" },
      { enbez := "§ 41" },
      { enbez := "§ 42" },
      { enbez := "§ 43" },
      { enbez := "§ 44" },
      { enbez := "§ 45" },
      { enbez := "§ 46" },
      { enbez := "§ 47" },
      { enbez := "§ 47a" },
      { enbez := "§ 47b" },
      { enbez := "§ 48" },
      { enbez := "§ 48a" },
      { enbez := "§ 48b" },
      { enbez := "§ 48c" },
      { enbez := "§ 49" },
      { enbez := "§ 50" },
      { enbez := "§ 50a" },
      { enbez := "§ 51" },
      { enbez := "§ 52" },
      { enbez := "§ 53" },
      { enbez := "§ 54" }] }

def verweis : Verweis :=
  { quelle := { bjnrDoknr := "BJNR135100007", giiSlug := "b_rsg_2007", eli := none, jurabk := "BörsG 2007", fassungStand := "Stand: Zuletzt geändert durch Art. 21 G v. 4.2.2026 I Nr. 33", sourceSha256 := "0f04580da25b8e91778e85dc68ad7a75b12fe4fcbda88df80464dfd2979aa7e9", einheit := "§ 50", pfad := { absatz := (some "2"), nummer := (some "22") }, byteSpan := (221046, 221213) },
    zitat := "als Börsenträger entgegen § 26e Satz 1 die dort genannte Veröffentlichung nicht mindestens einmal jährlich vornimmt,",
    zielSlug := "b_rsg_2007", zielEinheit := "§ 26e", zielPfad := { satzHeuristik := (some "1") },
    zielEbene := .intern, zeitbindung := .dynamisch, funktion := .blankettBussgeld }

def zertifikat : Zertifikat :=
  { befundId := "b_rsg_2007:§ 50 Abs. 2 Nr. 22->b_rsg_2007:§ 26e Satz 1#IntraBezugsnormGebrochen", verweis := verweis, status := .zielAufgehoben,
    gegenbeleg := (.uebergangsvorschrift "BörsG 2007 § 53: § 26e findet bis zum 27. Februar 2023 keine Anwendung."),
    hinweise := ["BörsG 2007 § 26e ist weggefallen"] }

set_option maxRecDepth 200000 in
theorem befund : pruefeVerweisIn zielIndex verweis = .zielAufgehoben := by decide

theorem zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status :=
  befund

end LeanRecht.Certs.B_b_rsg_2007_50_Abs_2_Nr_22_b_rsg_2007_26e_Satz_1_IntraBezugsn_04a23f66
