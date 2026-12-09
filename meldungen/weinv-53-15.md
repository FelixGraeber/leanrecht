# Normfehler-Meldung: WeinV § 53 Nr. 15 → § 34c Abs. 3

> **Entwurf zur Prüfung vor Versand — kein automatischer Versand.**

| | |
|---|---|
| Meldung | `weinv-53-15` |
| Status | Offen (Scanner meldet den Befund weiterhin) |
| Zuständig | Bundesministerium für Landwirtschaft, Ernährung und Heimat (BMLEH; bis 2025 BMEL) |
| Normgeber | BMLEH (Verordnung) |
| Prüfrunde | R2 (Stand 2026-12-09) |

## Befund

**WeinV 1995 § 53 Nr. 15** verweist auf **§ 34c Abs. 3** – `zielFehltInVollstaendigemDokument` (WeinV 1995 § 34c hat: (1); (2)).

> „entgegen § 34b, § 34c Absatz 1 oder 3 oder § 38 Absatz 4, 5 oder 6 eine Angabe, eine Bezeichnung oder einen Begriff verwendet oder gebraucht,“

§ 53 Nr. 15 nennt ausdrücklich „§ 34c Absatz 1 oder 3“; die Neufassung des § 34c enthält nur Abs. 1 und 2.

## Provenienz

- Quelle `data/gii/xml/weinv_1995/BJNR063010995.xml`, SHA-256 `40da4d19c707ab0fa223a711e0481b3a22130c2392fc585ae6e0319a9050d59b`, Fassung: Neuf: Neugefasst durch Bek. v. 21.4.2009 I 827;
- WeinV 1995 § 53 Nr. 15: Bytes [159185, 159375) – Wortlaut gegen Roh-XML gegengelesen
- Beleg (gii): [WeinV § 53](https://www.gesetze-im-internet.de/weinv_1995/__53.html)
- Beleg (gii): [WeinV § 34c](https://www.gesetze-im-internet.de/weinv_1995/__34c.html)
- Lean 4: `lean/LeanRecht/Certs/B_weinv_1995_53_Nr_15_weinv_1995_34c_Abs_3_IntraBezugsnormGebr_dded0afe.lean` (Modul `LeanRecht.Certs.B_weinv_1995_53_Nr_15_weinv_1995_34c_Abs_3_IntraBezugsnormGebr_dded0afe`)
  - `theorem LeanRecht.Certs.B_weinv_1995_53_Nr_15_weinv_1995_34c_Abs_3_IntraBezugsnormGebr_dded0afe.befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument` – `by decide`
  - `theorem LeanRecht.Certs.B_weinv_1995_53_Nr_15_weinv_1995_34c_Abs_3_IntraBezugsnormGebr_dded0afe.zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status` – `by decide`
  - `theorem LeanRecht.Certs.B_weinv_1995_53_Nr_15_weinv_1995_34c_Abs_3_IntraBezugsnormGebr_dded0afe.rueckverweis_status : pruefeVerweisIn gesetzIndex rueckverweis = .datenlageOffen` – `by decide`

## Reparaturvorschlag (HdR)

Quelle: leanrecht-Entwurf nach HdR (4. Aufl.), maschinell gegengeprüft

```text
Artikel 1
Änderung der Weinverordnung
In § 53 Nummer 15 der Weinverordnung in der Fassung der Bekanntmachung vom 21. April 2009 (BGBl. I S. 827), die zuletzt durch Artikel 2 der Verordnung vom 24. August 2026 (BGBl. 2026 I Nr. 243) geändert worden ist, wird die Angabe „§ 34c Absatz 1 oder 3“ durch die Angabe „§ 34c Absatz 1“ ersetzt.

Artikel 2
Inkrafttreten
Diese Verordnung tritt am Tag nach der Verkündung in Kraft.
```

Die Neufassung des § 34c enthält nur die Absätze 1 und 2; die Alternative „3“ wird gestrichen.

**Prüfhinweis:** Entspricht der heutige § 34c Absatz 2 inhaltlich dem früheren Absatz 3, ist statt der Streichung „Absatz 1 oder 2“ einzusetzen.

**Maschinelle Gegenprobe** (`hdr.rs` + `ci-lint` gegen alle Gesetze, Entwurf SHA-256 `82917f9df087cefe`): 1 Befehle, 0 nicht unterstützt; behoben 1 (davon 1/1 Verweise dieses Befunds), neu eingeführt 0, unentscheidbar 0 → **bestanden**.

---
*Erzeugt von leanrecht 0.1.0 aus `fixtures/audit_verifiziert.json`, `results/sanctions_report.json` und dem GII-XML. Redaktioneller Hinweis, keine Rechtsberatung. Entwurf zur Prüfung vor Versand — kein automatischer Versand.*
