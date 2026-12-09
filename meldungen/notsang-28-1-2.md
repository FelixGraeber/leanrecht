# Normfehler-Meldung: NotSanG § 28 Abs. 1 Nr. 2 → § 30 Abs. 2

> **Entwurf zur Prüfung vor Versand — kein automatischer Versand.**

| | |
|---|---|
| Meldung | `notsang-28-1-2` |
| Status | Offen (Scanner meldet den Befund weiterhin) |
| Zuständig | Bundesministerium für Gesundheit (BMG) |
| Normgeber | Bundestag (Gesetz); federführend BMG |
| Prüfrunde | R1 (Stand 2026-12-09) |

## Befund

**NotSanG § 28 Abs. 1 Nr. 2** verweist auf **§ 30 Abs. 2** – `zielFehltInVollstaendigemDokument` (NotSanG § 30 hat: ungezählt).

> „entgegen § 30 Absatz 2 die Berufsbezeichnung „Rettungsassistentin“ oder „Rettungsassistent““

Schon die Verkündung nennt „Absatz 2“. § 30 besteht aus einem unnummerierten Absatz mit zwei Sätzen; das einschlägige Verbot steht in Satz 2. Die Verwechslung steht im Gesetz selbst.

## Provenienz

- Quelle `data/gii/xml/notsang/BJNR134810013.xml`, SHA-256 `fb77496061aa8f9406850221cb92392d86986f359646fef85a93caa1ba9b40f3`, Fassung: Stand: Zuletzt geändert Art. 7c G v. 19.7.2023 I Nr. 197
- NotSanG § 28 Abs. 1 Nr. 2: Bytes [61048, 61180) – Wortlaut gegen Roh-XML gegengelesen
- Beleg (gii): [NotSanG § 28](https://www.gesetze-im-internet.de/notsang/__28.html)
- Beleg (gii): [NotSanG § 30](https://www.gesetze-im-internet.de/notsang/__30.html)
- Beleg (amtlich): [BGBl. 2013 I S. 1355–1356 (Dokumentenarchiv Landtag NRW)](https://www.landtag.nrw.de/portal/WWW/dokumentenarchiv/Dokument/XBCBGI1325.pdf?von=01348#page=84)
- Lean 4: `lean/LeanRecht/Certs/B_notsang_28_Abs_1_Nr_2_notsang_30_Abs_2_IntraBezugsnormGebroc_0aa7ce70.lean` (Modul `LeanRecht.Certs.B_notsang_28_Abs_1_Nr_2_notsang_30_Abs_2_IntraBezugsnormGebroc_0aa7ce70`)
  - `theorem LeanRecht.Certs.B_notsang_28_Abs_1_Nr_2_notsang_30_Abs_2_IntraBezugsnormGebroc_0aa7ce70.befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument` – `by decide`
  - `theorem LeanRecht.Certs.B_notsang_28_Abs_1_Nr_2_notsang_30_Abs_2_IntraBezugsnormGebroc_0aa7ce70.zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status` – `by decide`

## Reparaturvorschlag (HdR)

Quelle: leanrecht-Entwurf nach HdR (4. Aufl.), maschinell gegengeprüft

```text
Artikel 1
Änderung des Notfallsanitätergesetzes
In § 28 Absatz 1 Nummer 2 des Notfallsanitätergesetzes vom 22. Mai 2013 (BGBl. I S. 1348), das zuletzt durch Artikel 7c des Gesetzes vom 19. Juli 2023 (BGBl. 2023 I Nr. 197) geändert worden ist, wird die Angabe „§ 30 Absatz 2“ durch die Angabe „§ 30 Satz 2“ ersetzt.

Artikel 2
Inkrafttreten
Dieses Gesetz tritt am Tag nach der Verkündung in Kraft.
```

§ 30 besteht aus einem unnummerierten Absatz mit zwei Sätzen; das Verbot, die Berufsbezeichnung zu führen, steht in Satz 2. Der Fehler steht schon in der Verkündungsfassung (BGBl. 2013 I S. 1348).

**Maschinelle Gegenprobe** (`hdr.rs` + `ci-lint` gegen alle Gesetze, Entwurf SHA-256 `ba8056ab941b1a5c`): 1 Befehle, 0 nicht unterstützt; behoben 1 (davon 1/1 Verweise dieses Befunds), neu eingeführt 0, unentscheidbar 0 → **bestanden**.

---
*Erzeugt von leanrecht 0.1.0 aus `fixtures/audit_verifiziert.json`, `results/sanctions_report.json` und dem GII-XML. Redaktioneller Hinweis, keine Rechtsberatung. Entwurf zur Prüfung vor Versand — kein automatischer Versand.*
