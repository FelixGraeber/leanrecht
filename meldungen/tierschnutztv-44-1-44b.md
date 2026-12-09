# Normfehler-Meldung: TierSchNutztV § 44 Abs. 1 Nr. 44b → § 35 Abs. 7

> **Entwurf zur Prüfung vor Versand — kein automatischer Versand.**

| | |
|---|---|
| Meldung | `tierschnutztv-44-1-44b` |
| Status | Offen (Scanner meldet den Befund weiterhin) |
| Zuständig | Bundesministerium für Landwirtschaft, Ernährung und Heimat (BMLEH; bis 2025 BMEL) |
| Normgeber | BMLEH (Verordnung) |
| Prüfrunde | Referenz (Stand 2026-12-09) |

## Befund

**TierSchNutztV § 44 Abs. 1 Nr. 44b** verweist auf **§ 35 Abs. 7** – `zielFehltInVollstaendigemDokument` (TierSchNutztV § 35 hat: (1) Nr. 1,1a,2,3,4,5,6,7,8; (2); (3); (4) Nr. 1,2,3,4; (5)).

> „entgegen § 35 Absatz 7 nicht sicherstellt, dass eine dort genannte Person in den dort genannten Kenntnissen und Fertigkeiten angewiesen und angeleitet wird,“

§ 35 TierSchNutztV hat nur die Absätze 1 bis 5; Nr. 44b zitiert „entgegen § 35 Absatz 7“. Das Dokument ist vollständig importiert, daher ist das Fehlen beweisbar.

## Provenienz

- Quelle `data/gii/xml/tierschnutztv/BJNR275800001.xml`, SHA-256 `027d713cfe336b1f4ecfa5f00609d31074a36c64b9605141e3f43f28642ef16b`, Fassung: Neuf: Neugefasst durch Bek. v. 22.8.2006 I 2043;
- TierSchNutztV § 44 Abs. 1 Nr. 44b: Bytes [138678, 138881) – Wortlaut gegen Roh-XML gegengelesen
- Beleg (gii): [TierSchNutztV § 44](https://www.gesetze-im-internet.de/tierschnutztv/__44.html)
- Beleg (gii): [TierSchNutztV § 35 (Abs. 1–5)](https://www.gesetze-im-internet.de/tierschnutztv/__35.html)
- Lean 4: `lean/LeanRecht/Certs/B_tierschnutztv_44_Abs_1_Nr_44b_tierschnutztv_35_Abs_7_IntraBe_a916c84b.lean` (Modul `LeanRecht.Certs.B_tierschnutztv_44_Abs_1_Nr_44b_tierschnutztv_35_Abs_7_IntraBe_a916c84b`)
  - `theorem LeanRecht.Certs.B_tierschnutztv_44_Abs_1_Nr_44b_tierschnutztv_35_Abs_7_IntraBe_a916c84b.befund : pruefeVerweisIn zielIndex verweis = .zielFehltInVollstaendigemDokument` – `by decide`
  - `theorem LeanRecht.Certs.B_tierschnutztv_44_Abs_1_Nr_44b_tierschnutztv_35_Abs_7_IntraBe_a916c84b.zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status` – `by decide`
  - `theorem LeanRecht.Certs.B_tierschnutztv_44_Abs_1_Nr_44b_tierschnutztv_35_Abs_7_IntraBe_a916c84b.rueckverweis_status : pruefeVerweisIn gesetzIndex rueckverweis = .zielVorhanden` – `by decide`

## Reparaturvorschlag (HdR)

Quelle: leanrecht-Entwurf nach HdR (4. Aufl.), maschinell gegengeprüft

```text
Artikel 1
Änderung der Tierschutz-Nutztierhaltungsverordnung
§ 44 Absatz 1 Nummer 44b der Tierschutz-Nutztierhaltungsverordnung in der Fassung der Bekanntmachung vom 22. August 2006 (BGBl. I S. 2043), die zuletzt durch Artikel 1a der Verordnung vom 29. Januar 2021 (BGBl. I S. 146) geändert worden ist, wird aufgehoben.

Artikel 2
Inkrafttreten
Diese Verordnung tritt am Tag nach der Verkündung in Kraft.
```

§ 35 hat nur die Absätze 1 bis 5; keiner enthält eine Pflicht zur Anweisung und Anleitung von Personen. Der Tatbestand hat keine Bezugsnorm und wird aufgehoben.

**Prüfhinweis:** Ist die Anweisungspflicht an anderer Stelle geregelt, ist diese statt der Aufhebung als Bezugsnorm einzusetzen.

**Maschinelle Gegenprobe** (`hdr.rs` + `ci-lint` gegen alle Gesetze, Entwurf SHA-256 `6aba0efd581121e0`): 1 Befehle, 0 nicht unterstützt; behoben 1 (davon 1/1 Verweise dieses Befunds), neu eingeführt 0, unentscheidbar 0 → **bestanden**.

---
*Erzeugt von leanrecht 0.1.0 aus `fixtures/audit_verifiziert.json`, `results/sanctions_report.json` und dem GII-XML. Redaktioneller Hinweis, keine Rechtsberatung. Entwurf zur Prüfung vor Versand — kein automatischer Versand.*
