# Normfehler-Meldung: AWaffV § 34 Nr. 11 → § 12 Abs. 2 S. 2

> **Entwurf zur Prüfung vor Versand — kein automatischer Versand.**

| | |
|---|---|
| Meldung | `awaffv-34-11` |
| Status | Offen (Scanner meldet den Befund weiterhin) |
| Zuständig | Bundesministerium des Innern (BMI) |
| Normgeber | Bundesministerium des Innern (Verordnung, Eingangsformel) |
| Prüfrunde | Referenz (Stand 2026-12-09) |

## Befund

**AWaffV § 34 Nr. 11** verweist auf **§ 12 Abs. 2 Satz 2** – `zielAufgehoben` (AWaffV § 12 ist weggefallen).

> „entgegen § 12 Abs. 2 Satz 2 eine Schießstätte betreibt oder benutzt,“

§ 12 AWaffV ist weggefallen; § 34 Nr. 11 ahndet weiterhin, wer „entgegen § 12 Abs. 2 Satz 2 eine Schießstätte betreibt oder benutzt“. Die Kette zur Ermächtigung (WaffG § 53 Abs. 1 Nr. 23) ist intakt, gebrochen ist nur die Bezugsnorm.

## Provenienz

- Quelle `data/gii/xml/awaffv/BJNR212300003.xml`, SHA-256 `292f3c24a478c77d556a5cf1be1a0393993efe6fdf1bb54d02883a107ac6563c`, Fassung: Stand: Zuletzt geändert durch Art. 1 V v. 11.7.2025 I Nr. 162
- AWaffV § 34 Nr. 11: Bytes [126625, 126742) – Wortlaut gegen Roh-XML gegengelesen
- Beleg (gii): [AWaffV § 34](https://www.gesetze-im-internet.de/awaffv/__34.html)
- Beleg (gii): [AWaffV § 12 (weggefallen)](https://www.gesetze-im-internet.de/awaffv/__12.html)
- Lean 4: `lean/LeanRecht/Certs/B_awaffv_34_Nr_11_awaffv_12_Abs_2_Satz_2_IntraBezugsnormGebroc_ddf99d78.lean` (Modul `LeanRecht.Certs.B_awaffv_34_Nr_11_awaffv_12_Abs_2_Satz_2_IntraBezugsnormGebroc_ddf99d78`)
  - `theorem LeanRecht.Certs.B_awaffv_34_Nr_11_awaffv_12_Abs_2_Satz_2_IntraBezugsnormGebroc_ddf99d78.befund : pruefeVerweisIn zielIndex verweis = .zielAufgehoben` – `by decide`
  - `theorem LeanRecht.Certs.B_awaffv_34_Nr_11_awaffv_12_Abs_2_Satz_2_IntraBezugsnormGebroc_ddf99d78.zertifikat_gilt : pruefeVerweisIn zielIndex zertifikat.verweis = zertifikat.status` – `by decide`
  - `theorem LeanRecht.Certs.B_awaffv_34_Nr_11_awaffv_12_Abs_2_Satz_2_IntraBezugsnormGebroc_ddf99d78.rueckverweis_status : pruefeVerweisIn gesetzIndex rueckverweis = .zielVorhanden` – `by decide`

## Reparaturvorschlag (HdR)

Quelle: leanrecht-Entwurf nach HdR (4. Aufl.), maschinell gegengeprüft

```text
Artikel 1
Änderung der Allgemeinen Waffengesetz-Verordnung
§ 34 Nummer 11 der Allgemeinen Waffengesetz-Verordnung vom 27. Oktober 2003 (BGBl. I S. 2123), die zuletzt durch Artikel 1 der Verordnung vom 11. Juli 2025 (BGBl. 2025 I Nr. 162) geändert worden ist, wird aufgehoben.

Artikel 2
Inkrafttreten
Diese Verordnung tritt am Tag nach der Verkündung in Kraft.
```

§ 12 ist weggefallen; Nummer 11 knüpft allein an § 12 Absatz 2 Satz 2 an und läuft leer. Die Kette zur Ermächtigung (§ 53 Absatz 1 Nummer 23 WaffG) bleibt für die übrigen Nummern intakt.

**Prüfhinweis:** Soll das Betreiben oder Benutzen einer Schießstätte weiter bußgeldbewehrt sein, ist statt der Aufhebung die heute einschlägige Pflicht als Bezugsnorm einzusetzen.

**Maschinelle Gegenprobe** (`hdr.rs` + `ci-lint` gegen alle Gesetze, Entwurf SHA-256 `56835f7931d79fc6`): 1 Befehle, 0 nicht unterstützt; behoben 1 (davon 1/1 Verweise dieses Befunds), neu eingeführt 0, unentscheidbar 0 → **bestanden**.

---
*Erzeugt von leanrecht 0.1.0 aus `fixtures/audit_verifiziert.json`, `results/sanctions_report.json` und dem GII-XML. Redaktioneller Hinweis, keine Rechtsberatung. Entwurf zur Prüfung vor Versand — kein automatischer Versand.*
