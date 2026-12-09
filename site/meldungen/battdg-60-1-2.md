# Normfehler-Meldung: BattDG § 60 Abs. 1 Nr. 2 → § 4 Abs. 3 Nr. 3

> **Entwurf zur Prüfung vor Versand — kein automatischer Versand.**

| | |
|---|---|
| Meldung | `battdg-60-1-2` |
| Status | Offen (Scanner meldet den Befund weiterhin) |
| Zuständig | Bundesministerium für Umwelt, Klimaschutz, Naturschutz und nukleare Sicherheit (BMUKN; bis 2025 BMUV) |
| Normgeber | Bundestag (Gesetz); federführend BMUKN |
| Prüfrunde | R2 (Stand 2026-12-09) |

## Befund

**BattDG § 60 Abs. 1 Nr. 2** verweist auf **§ 4 Abs. 3 Nr. 3** – `zielFehltInVollstaendigemDokument` (BattDG § 4 hat: (1); (2); (3) Nr. 1,2).

> „entgegen § 4 Absatz 3 Nummer 3 die Lagerhaltung, Verpackung, Adressierung oder den Versand einer Batterie vornimmt,“

§ 4 Abs. 3 endet bei Nr. 2; genau dort steht das in § 60 beschriebene Verbot für Fulfilment-Dienstleister. Im Gesetzgebungsverfahren wurde die dazwischenliegende Regel für Online-Plattformen gestrichen, der Bußgeldtatbestand blieb unangepasst. Die vom Scanner gefundene Übergangsvorschrift § 64 Abs. 10 betrifft Registrierungsanträge, nicht § 4 Abs. 3.

## Provenienz

- Quelle `data/gii/xml/battdg/BJNR0E90B0025.xml`, SHA-256 `cb6064987b9f259f78421ff0265f33a402c70da1bc0ea66c1b6b69d525c393f6`, Fassung: Stand: Geändert durch Art. 2 G v. 25.11.2025 I Nr. 286
- BattDG § 60 Abs. 1 Nr. 2: Bytes [158420, 158569) – Wortlaut gegen Roh-XML gegengelesen
- Beleg (gii): [BattDG (geltende Fassung)](https://www.gesetze-im-internet.de/battdg/BJNR0E90B0025.html)
- Beleg (amtlich): [Ausschussunterlagen zum BattDG, S. 114](https://www.bundestag.de/resource/blob/1116500/006_ak.pdf#page=114)
- Lean 4: `lean/LeanRecht/Certs/B_battdg_60_Abs_1_Nr_2_battdg_4_Abs_3_Nr_3_IntraBezugsnormGebr_d38a54ca.lean` (Modul `LeanRecht.Certs.B_battdg_60_Abs_1_Nr_2_battdg_4_Abs_3_Nr_3_IntraBezugsnormGebr_d38a54ca`)
  - `theorem LeanRecht.Certs.B_battdg_60_Abs_1_Nr_2_battdg_4_Abs_3_Nr_3_IntraBezugsnormGebr_d38a54ca.befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument` – `by decide`
  - `theorem LeanRecht.Certs.B_battdg_60_Abs_1_Nr_2_battdg_4_Abs_3_Nr_3_IntraBezugsnormGebr_d38a54ca.zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status` – `by decide`

## Reparaturvorschlag (HdR)

Quelle: leanrecht-Entwurf nach HdR (4. Aufl.), maschinell gegengeprüft

```text
Artikel 1
Änderung des Batterierecht-Durchführungsgesetzes
In § 60 Absatz 1 Nummer 2 des Batterierecht-Durchführungsgesetzes vom 30. September 2025 (BGBl. 2025 I Nr. 233), das durch Artikel 2 des Gesetzes vom 25. November 2025 (BGBl. 2025 I Nr. 286) geändert worden ist, wird die Angabe „§ 4 Absatz 3 Nummer 3“ durch die Angabe „§ 4 Absatz 3 Nummer 2“ ersetzt.

Artikel 2
Inkrafttreten
Dieses Gesetz tritt am Tag nach der Verkündung in Kraft.
```

§ 4 Absatz 3 endet bei Nummer 2; dort steht das Verbot für Fulfilment-Dienstleister, das § 60 Absatz 1 Nummer 2 beschreibt. Im Verfahren entfiel die frühere Nummer 2 (Online-Plattformen), der Bußgeldtatbestand wurde nicht nachgezogen.

**Maschinelle Gegenprobe** (`hdr.rs` + `ci-lint` gegen alle Gesetze, Entwurf SHA-256 `c8b713618ff1d636`): 1 Befehle, 0 nicht unterstützt; behoben 1 (davon 1/1 Verweise dieses Befunds), neu eingeführt 0, unentscheidbar 0 → **bestanden**.

---
*Erzeugt von leanrecht 0.1.0 aus `fixtures/audit_verifiziert.json`, `results/sanctions_report.json` und dem GII-XML. Redaktioneller Hinweis, keine Rechtsberatung. Entwurf zur Prüfung vor Versand — kein automatischer Versand.*
