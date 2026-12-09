# Normfehler-Meldung: BörsG § 50 Abs. 2 Nr. 22 → § 26e S. 1

> **Entwurf zur Prüfung vor Versand — kein automatischer Versand.**

| | |
|---|---|
| Meldung | `boersg-50-2-22` |
| Status | Offen (Scanner meldet den Befund weiterhin) |
| Zuständig | Bundesministerium der Finanzen (BMF) |
| Normgeber | Bundestag (Gesetz); federführend BMF |
| Prüfrunde | Referenz (Stand 2026-12-09) |

## Befund

**BörsG 2007 § 50 Abs. 2 Nr. 22** verweist auf **§ 26e Satz 1** – `zielAufgehoben` (BörsG 2007 § 26e ist weggefallen).

> „als Börsenträger entgegen § 26e Satz 1 die dort genannte Veröffentlichung nicht mindestens einmal jährlich vornimmt,“

Nr. 22 ahndet weiterhin Verstöße „entgegen § 26e Satz 1“; § 26e ist weggefallen (seit 10.02.2026, vgl. Runde 1 zu WpHG § 120). Die Übergangsregel § 53 („findet bis zum 27. Februar 2023 keine Anwendung“) ist abgelaufen und erklärt den Verweis nicht.

## Provenienz

- Quelle `data/gii/xml/b_rsg_2007/BJNR135100007.xml`, SHA-256 `0f04580da25b8e91778e85dc68ad7a75b12fe4fcbda88df80464dfd2979aa7e9`, Fassung: Stand: Zuletzt geändert durch Art. 21 G v. 4.2.2026 I Nr. 33
- BörsG 2007 § 50 Abs. 2 Nr. 22: Bytes [221046, 221213) – Wortlaut gegen Roh-XML gegengelesen
- Beleg (gii): [BörsG § 50](https://www.gesetze-im-internet.de/b_rsg_2007/__50.html)
- Beleg (gii): [BörsG § 26e (weggefallen)](https://www.gesetze-im-internet.de/b_rsg_2007/__26e.html)
- Beleg (gii): [BörsG § 53](https://www.gesetze-im-internet.de/b_rsg_2007/__53.html)
- Lean 4: `lean/LeanRecht/Certs/B_b_rsg_2007_50_Abs_2_Nr_22_b_rsg_2007_26e_Satz_1_IntraBezugsn_04a23f66.lean` (Modul `LeanRecht.Certs.B_b_rsg_2007_50_Abs_2_Nr_22_b_rsg_2007_26e_Satz_1_IntraBezugsn_04a23f66`)
  - `theorem LeanRecht.Certs.B_b_rsg_2007_50_Abs_2_Nr_22_b_rsg_2007_26e_Satz_1_IntraBezugsn_04a23f66.befund : pruefeVerweisIn zielIndex verweis = .zielAufgehoben` – `by decide`
  - `theorem LeanRecht.Certs.B_b_rsg_2007_50_Abs_2_Nr_22_b_rsg_2007_26e_Satz_1_IntraBezugsn_04a23f66.zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status` – `by decide`

## Reparaturvorschlag (HdR)

Quelle: leanrecht-Entwurf nach HdR (4. Aufl.), maschinell gegengeprüft

```text
Artikel 1
Änderung des Börsengesetzes
§ 50 Absatz 2 Nummer 22 des Börsengesetzes vom 16. Juli 2007 (BGBl. I S. 1330, 1351), das zuletzt durch Artikel 21 des Gesetzes vom 4. Februar 2026 (BGBl. 2026 I Nr. 33) geändert worden ist, wird aufgehoben.

Artikel 2
Inkrafttreten
Dieses Gesetz tritt am Tag nach der Verkündung in Kraft.
```

Nummer 22 ahndet ausschließlich Verstöße gegen § 26e Satz 1, der aufgehoben ist. Ohne Bezugsnorm hat der Tatbestand keinen Anwendungsbereich; die Nummer wird aufgehoben (bleibt als „(weggefallen)“ stehen, keine Umnummerierung).

**Maschinelle Gegenprobe** (`hdr.rs` + `ci-lint` gegen alle Gesetze, Entwurf SHA-256 `fd8e9e1c8ffce309`): 1 Befehle, 0 nicht unterstützt; behoben 1 (davon 1/1 Verweise dieses Befunds), neu eingeführt 0, unentscheidbar 0 → **bestanden**.

---
*Erzeugt von leanrecht 0.1.0 aus `fixtures/audit_verifiziert.json`, `results/sanctions_report.json` und dem GII-XML. Redaktioneller Hinweis, keine Rechtsberatung. Entwurf zur Prüfung vor Versand — kein automatischer Versand.*
