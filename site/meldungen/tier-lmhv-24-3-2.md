# Normfehler-Meldung: Tier-LMHV § 24 Abs. 3 Nr. 2 → § 12 Abs. 2 S. 1

> **Entwurf zur Prüfung vor Versand — kein automatischer Versand.**

| | |
|---|---|
| Meldung | `tier-lmhv-24-3-2` |
| Status | Offen (Scanner meldet den Befund weiterhin) |
| Zuständig | Bundesministerium für Landwirtschaft, Ernährung und Heimat (BMLEH; bis 2025 BMEL) |
| Normgeber | BMLEH (Verordnung) |
| Prüfrunde | R2 (Stand 2026-12-09) |

## Befund

**Tier-LMHV § 24 Abs. 3 Nr. 2** verweist auf **§ 12 Abs. 2 Satz 1** – `zielFehltInVollstaendigemDokument` (Tier-LMHV § 12 hat: ungezählt).

> „entgegen § 12 Absatz 2 Satz 1 Fleisch von Huftieren in den Verkehr bringt,“

Der heutige § 12 besteht aus einem unnummerierten Absatz über den Begleitschein bei der Beförderung. Die frühere Fassung enthielt tatsächlich den zitierten Abs. 2 über das Inverkehrbringen von Fleisch.

## Provenienz

- Quelle `data/gii/xml/tier-lmhv/BJNR182800007.xml`, SHA-256 `79f45b8d69ab89215f6a12d16a114a2600ca82417bd822011bb41118d1619ec7`, Fassung: Neuf: Neugefasst durch Bek. v. 18.4.2018 I 480, 619, 1844
- Tier-LMHV § 24 Abs. 3 Nr. 2: Bytes [67532, 67653) – Wortlaut gegen Roh-XML gegengelesen
- Beleg (gii): [Tier-LMHV § 24](https://www.gesetze-im-internet.de/tier-lmhv/__24.html)
- Beleg (gii): [Tier-LMHV § 12](https://www.gesetze-im-internet.de/tier-lmhv/__12.html)
- Beleg (sekundaer): [Fassungsvergleich § 12 (buzer.de)](https://www.buzer.de/gesetz/7852/al0-53749.htm)
- Lean 4: `lean/LeanRecht/Certs/B_tier_lmhv_24_Abs_3_Nr_2_tier_lmhv_12_Abs_2_Satz_1_IntraBezug_b7e3486a.lean` (Modul `LeanRecht.Certs.B_tier_lmhv_24_Abs_3_Nr_2_tier_lmhv_12_Abs_2_Satz_1_IntraBezug_b7e3486a`)
  - `theorem LeanRecht.Certs.B_tier_lmhv_24_Abs_3_Nr_2_tier_lmhv_12_Abs_2_Satz_1_IntraBezug_b7e3486a.befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument` – `by decide`
  - `theorem LeanRecht.Certs.B_tier_lmhv_24_Abs_3_Nr_2_tier_lmhv_12_Abs_2_Satz_1_IntraBezug_b7e3486a.zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status` – `by decide`
  - `theorem LeanRecht.Certs.B_tier_lmhv_24_Abs_3_Nr_2_tier_lmhv_12_Abs_2_Satz_1_IntraBezug_b7e3486a.rueckverweis_status : pruefeVerweisIn gesetzIndex rueckverweis = .zielVorhanden` – `by decide`

## Reparaturvorschlag (HdR)

Quelle: leanrecht-Entwurf nach HdR (4. Aufl.), maschinell gegengeprüft

```text
Artikel 1
Änderung der Tierischen Lebensmittel-Hygieneverordnung
§ 24 Absatz 3 Nummer 2 der Tierischen Lebensmittel-Hygieneverordnung in der Fassung der Bekanntmachung vom 18. April 2018 (BGBl. I S. 480, 619, 1844), die zuletzt durch Artikel 1 der Verordnung vom 11. April 2024 (BGBl. 2024 I Nr. 129) geändert worden ist, wird aufgehoben.

Artikel 2
Inkrafttreten
Diese Verordnung tritt am Tag nach der Verkündung in Kraft.
```

Der heutige § 12 regelt den Begleitschein bei der Beförderung und hat keinen Absatz 2. Die in Nummer 2 geahndete Pflicht zum Inverkehrbringen von Fleisch stand in einer früheren Fassung; der Tatbestand läuft leer.

**Maschinelle Gegenprobe** (`hdr.rs` + `ci-lint` gegen alle Gesetze, Entwurf SHA-256 `dd36e1844f50ad35`): 1 Befehle, 0 nicht unterstützt; behoben 1 (davon 1/1 Verweise dieses Befunds), neu eingeführt 0, unentscheidbar 0 → **bestanden**.

---
*Erzeugt von leanrecht 0.1.0 aus `fixtures/audit_verifiziert.json`, `results/sanctions_report.json` und dem GII-XML. Redaktioneller Hinweis, keine Rechtsberatung. Entwurf zur Prüfung vor Versand — kein automatischer Versand.*
