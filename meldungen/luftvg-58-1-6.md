# Normfehler-Meldung: LuftVG § 58 Abs. 1 Nr. 6 → § 21 Abs. 4 S. 1

> **Entwurf zur Prüfung vor Versand — kein automatischer Versand.**

| | |
|---|---|
| Meldung | `luftvg-58-1-6` |
| Status | Offen (Scanner meldet den Befund weiterhin) |
| Zuständig | Bundesministerium für Verkehr (BMV; bis 2025 BMDV) |
| Normgeber | Bundestag (Gesetz); federführend BMV |
| Prüfrunde | R1 (Stand 2026-12-09) |

## Befund

**LuftVG § 58 Abs. 1 Nr. 6** verweist auf **§ 21 Abs. 4 Satz 1** – `zielAufgehoben` (LuftVG § 21 hat: (1); (2); (3); (4) weggefallen).

> „entgegen § 21 Abs. 1 oder 4 Satz 1 oder § 21a ohne die erforderliche Genehmigung Fluglinienverkehr betreibt,“

Die Bußgeldnorm nennt ausdrücklich die Alternative „4 Satz 1“; § 21 Abs. 4 ist als weggefallen ausgewiesen. Die weiteren Alternativen in Nr. 6 sind von diesem Befund unberührt.

## Provenienz

- Quelle `data/gii/xml/luftvg/BJNR006810922.xml`, SHA-256 `3f2367ca48ec6a495d74dcf06eccc67fe871e47a98663f1039c1fff856c8c2b2`, Fassung: Neuf: Neugefasst durch Bek. v. 10.5.2007 I 698;
- LuftVG § 58 Abs. 1 Nr. 6: Bytes [266881, 267037) – Wortlaut gegen Roh-XML gegengelesen
- Beleg (gii): [LuftVG § 58](https://www.gesetze-im-internet.de/luftvg/__58.html)
- Beleg (gii): [LuftVG § 21](https://www.gesetze-im-internet.de/luftvg/__21.html)
- Lean 4: `lean/LeanRecht/Certs/B_luftvg_58_Abs_1_Nr_6_luftvg_21_Abs_4_Satz_1_IntraBezugsnormG_4185dbc9.lean` (Modul `LeanRecht.Certs.B_luftvg_58_Abs_1_Nr_6_luftvg_21_Abs_4_Satz_1_IntraBezugsnormG_4185dbc9`)
  - `theorem LeanRecht.Certs.B_luftvg_58_Abs_1_Nr_6_luftvg_21_Abs_4_Satz_1_IntraBezugsnormG_4185dbc9.befund : pruefeVerweisIn zielIndex verweis = .zielAufgehoben` – `by decide`
  - `theorem LeanRecht.Certs.B_luftvg_58_Abs_1_Nr_6_luftvg_21_Abs_4_Satz_1_IntraBezugsnormG_4185dbc9.zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status` – `by decide`

## Reparaturvorschlag (HdR)

Quelle: leanrecht-Entwurf nach HdR (4. Aufl.), maschinell gegengeprüft

```text
Artikel 1
Änderung des Luftverkehrsgesetzes
In § 58 Absatz 1 Nummer 6 des Luftverkehrsgesetzes in der Fassung der Bekanntmachung vom 10. Mai 2007 (BGBl. I S. 698), das zuletzt durch Artikel 1 des Gesetzes vom 3. Dezember 2026 (BGBl. 2026 I Nr. 368) geändert worden ist, wird die Angabe „§ 21 Abs. 1 oder 4 Satz 1“ durch die Angabe „§ 21 Abs. 1“ ersetzt.

Artikel 2
Inkrafttreten
Dieses Gesetz tritt am Tag nach der Verkündung in Kraft.
```

§ 21 Absatz 4 ist weggefallen. Die Alternative „4 Satz 1“ wird gestrichen; die übrigen Alternativen der Nummer 6 bleiben unberührt.

**Maschinelle Gegenprobe** (`hdr.rs` + `ci-lint` gegen alle Gesetze, Entwurf SHA-256 `22eedd605dcd5979`): 1 Befehle, 0 nicht unterstützt; behoben 1 (davon 1/1 Verweise dieses Befunds), neu eingeführt 0, unentscheidbar 0 → **bestanden**.

---
*Erzeugt von leanrecht 0.1.0 aus `fixtures/audit_verifiziert.json`, `results/sanctions_report.json` und dem GII-XML. Redaktioneller Hinweis, keine Rechtsberatung. Entwurf zur Prüfung vor Versand — kein automatischer Versand.*
