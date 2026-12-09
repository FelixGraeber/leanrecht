# Normfehler-Meldung: BmTierSSchV § 41 Abs. 2 Nr. 11 → § 13 Abs. 5

> **Entwurf zur Prüfung vor Versand — kein automatischer Versand.**

| | |
|---|---|
| Meldung | `bmtierssch-41-2-11` |
| Status | Offen (Scanner meldet den Befund weiterhin) |
| Zuständig | Bundesministerium für Landwirtschaft, Ernährung und Heimat (BMLEH; bis 2025 BMEL) |
| Normgeber | BMLEH (Verordnung) |
| Prüfrunde | R2 (Stand 2026-12-09) |

## Befund

**TierSeuchSchBMV § 41 Abs. 2 Nr. 11** verweist auf **§ 13 Abs. 5** – `zielAufgehoben` (TierSeuchSchBMV § 13 hat: (1); (2) Nr. 1,2; (3); (4); (5) weggefallen).

> „entgegen § 13 Absatz 5, auch in Verbindung mit § 23 Absatz 1, § 13a Absatz 1, auch in Verbindung mit § 23 Absatz 1 oder § 34a Absatz 1, oder § 14 Absatz 4, auch in Verbindung mit § 23 Absatz 3 oder Absatz 4, einen Hund, eine Katze, ein Frettchen, einen Affen, einen Halbaffen oder einen Fisch verbringt, einführt oder ausführt,“

§ 41 nennt § 13 Abs. 5 ausdrücklich, auch in Verbindung mit § 23 Abs. 1. Im Ziel steht „(5) (weggefallen)“. Die weiteren Alternativen in Nr. 11 bleiben gesondert lesbar.

## Provenienz

- Quelle `data/gii/xml/tierseuchschbmv/BJNR024370992.xml`, SHA-256 `ffd8128e64898df5c4fd2924894b0ea21df9b6610f735f2db4b3c09f39ae8c33`, Fassung: Neuf: Neugefasst durch Bek. v. 6.4.2005 I 997;
- TierSeuchSchBMV § 41 Abs. 2 Nr. 11: Bytes [136257, 136625) – Wortlaut gegen Roh-XML gegengelesen
- Beleg (gii): [BmTierSSchV § 41](https://www.gesetze-im-internet.de/tierseuchschbmv/__41.html)
- Beleg (gii): [BmTierSSchV § 13](https://www.gesetze-im-internet.de/tierseuchschbmv/__13.html)
- Lean 4: `lean/LeanRecht/Certs/B_tierseuchschbmv_41_Abs_2_Nr_11_tierseuchschbmv_13_Abs_5_Intr_11bc1b09.lean` (Modul `LeanRecht.Certs.B_tierseuchschbmv_41_Abs_2_Nr_11_tierseuchschbmv_13_Abs_5_Intr_11bc1b09`)
  - `theorem LeanRecht.Certs.B_tierseuchschbmv_41_Abs_2_Nr_11_tierseuchschbmv_13_Abs_5_Intr_11bc1b09.befund : pruefeVerweisIn zielIndex verweis = .zielAufgehoben` – `by decide`
  - `theorem LeanRecht.Certs.B_tierseuchschbmv_41_Abs_2_Nr_11_tierseuchschbmv_13_Abs_5_Intr_11bc1b09.zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status` – `by decide`
  - `theorem LeanRecht.Certs.B_tierseuchschbmv_41_Abs_2_Nr_11_tierseuchschbmv_13_Abs_5_Intr_11bc1b09.rueckverweis_status : pruefeVerweisIn gesetzIndex rueckverweis = .zielVorhanden` – `by decide`

## Reparaturvorschlag (HdR)

Quelle: leanrecht-Entwurf nach HdR (4. Aufl.), maschinell gegengeprüft

```text
Artikel 1
Änderung der Binnenmarkt-Tierseuchenschutzverordnung
In § 41 Absatz 2 Nummer 11 der Binnenmarkt-Tierseuchenschutzverordnung in der Fassung der Bekanntmachung vom 6. April 2005 (BGBl. I S. 997), die zuletzt durch Artikel 2 des Gesetzes vom 8. Dezember 2024 (BGBl. 2024 I Nr. 405) geändert worden ist, wird die Angabe „§ 13 Absatz 5, auch in Verbindung mit § 23 Absatz 1, § 13a“ durch die Angabe „§ 13a“ ersetzt.

Artikel 2
Inkrafttreten
Diese Verordnung tritt am Tag nach der Verkündung in Kraft.
```

§ 13 Absatz 5 ist „(weggefallen)“. Die Alternative samt ihrer Verbindung mit § 23 Absatz 1 wird gestrichen; die übrigen Alternativen der Nummer 11 bleiben unverändert.

**Maschinelle Gegenprobe** (`hdr.rs` + `ci-lint` gegen alle Gesetze, Entwurf SHA-256 `b5967987a745cbfb`): 1 Befehle, 0 nicht unterstützt; behoben 1 (davon 1/1 Verweise dieses Befunds), neu eingeführt 0, unentscheidbar 0 → **bestanden**.

---
*Erzeugt von leanrecht 0.1.0 aus `fixtures/audit_verifiziert.json`, `results/sanctions_report.json` und dem GII-XML. Redaktioneller Hinweis, keine Rechtsberatung. Entwurf zur Prüfung vor Versand — kein automatischer Versand.*
