# Normfehler-Meldung: EnEfG § 19 Abs. 1 Nr. 3 → § 9 Abs. 2 S. 1

> **Entwurf zur Prüfung vor Versand — kein automatischer Versand.**

| | |
|---|---|
| Meldung | `enefg-19-1-3` |
| Status | Offen (Scanner meldet den Befund weiterhin) |
| Zuständig | Bundesministerium für Wirtschaft und Energie (BMWE; bis 2025 BMWK) |
| Normgeber | Bundestag (Gesetz); federführend BMWE |
| Prüfrunde | R1 (Stand 2026-12-09) |

## Befund

**EnEfG § 19 Abs. 1 Nr. 3** verweist auf **§ 9 Abs. 2 Satz 1** – `zielFehltInVollstaendigemDokument` (EnEfG § 9 hat: ungezählt Nr. 1,2,3).

> „entgegen § 9 Absatz 2 Satz 1 einen Umsetzungsplan nicht, nicht richtig, nicht vollständig oder nicht rechtzeitig bestätigen lässt,“

§ 9 EnEfG enthält die Bestätigungspflicht, aber keinen Abs. 2. Auch die amtliche Verkündung läuft nach der Aufzählung ohne Absatznummer weiter; ein XML-Importfehler ist damit ausgeschlossen.

## Provenienz

- Quelle `data/gii/xml/enefg/BJNR1350B0023.xml`, SHA-256 `d8da24fa6c8cf6cf3a8d125e2cb9322e4f6ef40254fa01077fb8ede486085391`, Fassung: builddate 20260506175431
- EnEfG § 19 Abs. 1 Nr. 3: Bytes [62427, 62593) – Wortlaut gegen Roh-XML gegengelesen
- Beleg (gii): [EnEfG § 19](https://www.gesetze-im-internet.de/enefg/__19.html)
- Beleg (gii): [EnEfG § 9](https://www.gesetze-im-internet.de/enefg/__9.html)
- Beleg (amtlich): [BGBl. 2023 I Nr. 309, S. 8](https://www.recht.bund.de/bgbl/1/2023/309/regelungstext.pdf?__blob=publicationFile#page=8)
- Lean 4: `lean/LeanRecht/Certs/B_enefg_19_Abs_1_Nr_3_enefg_9_Abs_2_Satz_1_IntraBezugsnormGebr_5e39e293.lean` (Modul `LeanRecht.Certs.B_enefg_19_Abs_1_Nr_3_enefg_9_Abs_2_Satz_1_IntraBezugsnormGebr_5e39e293`)
  - `theorem LeanRecht.Certs.B_enefg_19_Abs_1_Nr_3_enefg_9_Abs_2_Satz_1_IntraBezugsnormGebr_5e39e293.befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument` – `by decide`
  - `theorem LeanRecht.Certs.B_enefg_19_Abs_1_Nr_3_enefg_9_Abs_2_Satz_1_IntraBezugsnormGebr_5e39e293.zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status` – `by decide`

## Reparaturvorschlag (HdR)

Quelle: leanrecht-Entwurf nach HdR (4. Aufl.), maschinell gegengeprüft

```text
Artikel 1
Änderung des Energieeffizienzgesetzes
In § 19 Absatz 1 Nummer 3 des Energieeffizienzgesetzes vom 13. November 2023 (BGBl. 2023 I Nr. 309), wird die Angabe „§ 9 Absatz 2 Satz 1“ durch die Angabe „§ 9 Satz 5“ ersetzt.

Artikel 2
Inkrafttreten
Dieses Gesetz tritt am Tag nach der Verkündung in Kraft.
```

§ 9 hat keine Absatznummern. Die Pflicht, sich die Umsetzungspläne bestätigen zu lassen, steht im fünften Satz („Unternehmen sind verpflichtet, sich die Vollständigkeit und Richtigkeit … bestätigen zu lassen.“).

**Prüfhinweis:** Satzzählung vor Versand am amtlichen Wortlaut gegenzählen: Satz 1 (Erstellungspflicht mit Aufzählung Nummer 1 bis 3), Satz 2 (Wirtschaftlichkeit), Satz 3 (Nutzungsdauer), Satz 4 (Fristbeginn), Satz 5 (Bestätigungspflicht).

**Maschinelle Gegenprobe** (`hdr.rs` + `ci-lint` gegen alle Gesetze, Entwurf SHA-256 `7f251001eee27ee2`): 1 Befehle, 0 nicht unterstützt; behoben 1 (davon 1/1 Verweise dieses Befunds), neu eingeführt 0, unentscheidbar 0 → **bestanden**.

---
*Erzeugt von leanrecht 0.1.0 aus `fixtures/audit_verifiziert.json`, `results/sanctions_report.json` und dem GII-XML. Redaktioneller Hinweis, keine Rechtsberatung. Entwurf zur Prüfung vor Versand — kein automatischer Versand.*
