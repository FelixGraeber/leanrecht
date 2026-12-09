# Normfehler-Meldung: PAngV § 20 Nr. 1 → § 18

> **Entwurf zur Prüfung vor Versand — kein automatischer Versand.**

| | |
|---|---|
| Meldung | `pangv-20-1` |
| Status | Offen (Scanner meldet den Befund weiterhin) |
| Zuständig | Bundesministerium für Wirtschaft und Energie (BMWE; bis 2025 BMWK) |
| Normgeber | BMWE (Verordnung; zuletzt durch Gesetz geändert) |
| Prüfrunde | R2 (Stand 2026-12-09) |

## Befund

**PAngV 2022 § 20 Nr. 1** verweist auf **§ 18** – `zielAufgehoben` (PAngV 2022 § 18 ist weggefallen).

> „entgegen § 1 Absatz 3 Satz 1 Nummer 2, § 3 Absatz 1, auch in Verbindung mit Absatz 2 Satz 1 oder Absatz 3, entgegen § 4 Absatz 1 Satz 1 oder Absatz 2, § 6 Absatz 1 oder 2, § 7 Satz 1, § 10 Absatz 1 Satz 1, auch in Verbindung mit Satz 2, entgegen § 10 Absatz 2, 3 oder 4, § 11 Absatz 1, auch in Verbindung mit Absatz 3, entgegen § 13 Absatz 1 Satz 1 oder Absatz 4, § 14 Absatz 1, 2 oder 3, § 15 Absatz 1 Satz 1, § 17 Absatz 2 Satz 1, auch in Verbindung mit Absatz 3, oder entgegen § 18 eine Angabe oder Auszeichnung nicht, nicht richtig oder nicht vollständig macht,“

§ 18 wurde zum 20.11.2026 gestrichen. Das Änderungsgesetz passte § 20 Nr. 5 an; in Nr. 1 blieb „oder entgegen § 18“ stehen. Jüngster Fehler im Bestand.

## Provenienz

- Quelle `data/gii/xml/pangv_2022/BJNR492110021.xml`, SHA-256 `45d7719009286003f2be9494143159f56fc129a24d480d4c72f493d0f1e8e43c`, Fassung: Stand: Zuletzt geändert durch Art. 3 G v. 19.10.2026 I Nr. 314
- PAngV 2022 § 20 Nr. 1: Bytes [44413, 45024) – Wortlaut gegen Roh-XML gegengelesen
- Beleg (amtlich): [Änderungsbefehl, Art. 8 Nr. 4–6 (EUR-Lex, nationale Umsetzung)](https://eur-lex.europa.eu/legal-content/DE/TXT/PDF/?uri=CELEX%3A72023L2225DEU_202603294#page=28)
- Beleg (gii): [PAngV (geltende Fassung)](https://www.gesetze-im-internet.de/pangv_2022/BJNR492110021.html)
- Lean 4: `lean/LeanRecht/Certs/B_pangv_2022_20_Nr_1_pangv_2022_18_IntraBezugsnormGebrochen_a11de7e1.lean` (Modul `LeanRecht.Certs.B_pangv_2022_20_Nr_1_pangv_2022_18_IntraBezugsnormGebrochen_a11de7e1`)
  - `theorem LeanRecht.Certs.B_pangv_2022_20_Nr_1_pangv_2022_18_IntraBezugsnormGebrochen_a11de7e1.befund : pruefeVerweisIn zielIndex verweis = .zielAufgehoben` – `by decide`
  - `theorem LeanRecht.Certs.B_pangv_2022_20_Nr_1_pangv_2022_18_IntraBezugsnormGebrochen_a11de7e1.zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status` – `by decide`
  - `theorem LeanRecht.Certs.B_pangv_2022_20_Nr_1_pangv_2022_18_IntraBezugsnormGebrochen_a11de7e1.rueckverweis_status : pruefeVerweisIn gesetzIndex rueckverweis = .zielVorhanden` – `by decide`

## Reparaturvorschlag (HdR)

Quelle: leanrecht-Entwurf nach HdR (4. Aufl.), maschinell gegengeprüft

```text
Artikel 1
Änderung der Preisangabenverordnung
§ 20 Nummer 1 der Preisangabenverordnung vom 12. November 2021 (BGBl. I S. 4921), die zuletzt durch Artikel 3 des Gesetzes vom 19. Oktober 2026 (BGBl. 2026 I Nr. 314) geändert worden ist, wird wie folgt geändert:
1. Die Angabe „§ 15 Absatz 1 Satz 1, § 17 Absatz 2 Satz 1“ wird durch die Angabe „§ 15 Absatz 1 Satz 1 oder § 17 Absatz 2 Satz 1“ ersetzt.
2. Die Angabe „oder entgegen § 18“ wird gestrichen.

Artikel 2
Inkrafttreten
Diese Verordnung tritt am Tag nach der Verkündung in Kraft.
```

§ 18 ist zum 20.11.2026 gestrichen worden. Das Änderungsgesetz passte § 20 Nummer 5 an, in Nummer 1 blieb „oder entgegen § 18“ stehen. Die Alternative wird gestrichen, das „oder“ rückt vor das letzte verbleibende Glied.

**Maschinelle Gegenprobe** (`hdr.rs` + `ci-lint` gegen alle Gesetze, Entwurf SHA-256 `3b7ee296d8af1635`): 2 Befehle, 0 nicht unterstützt; behoben 1 (davon 1/1 Verweise dieses Befunds), neu eingeführt 0, unentscheidbar 0 → **bestanden**.

---
*Erzeugt von leanrecht 0.1.0 aus `fixtures/audit_verifiziert.json`, `results/sanctions_report.json` und dem GII-XML. Redaktioneller Hinweis, keine Rechtsberatung. Entwurf zur Prüfung vor Versand — kein automatischer Versand.*
