# Normfehler-Meldung: AO § 31b Abs. 3a → GwG § 50c

> **Entwurf zur Prüfung vor Versand — kein automatischer Versand.**

| | |
|---|---|
| Meldung | `ao-31b-3a` |
| Status | ImEntwurf (Gesetzentwurf repariert den Befund) |
| Zuständig | Bundesministerium der Finanzen (BMF) |
| Normgeber | Bundestag (Gesetz); federführend BMF |
| Prüfrunde | Anker (Stand 2026-12-09) |

## Befund

**AO 1977 § 31b Abs. 3a** verweist auf **§ 50c GwG** – `zielFehltInVollstaendigemDokument` (GwG (vollständig importiert) enthält keinen § 50c).

> „(3a) Die Finanzbehörden übermitteln einer Koordinierenden Stelle eines Landes nach § 50c des Geldwäschegesetzes auf Ersuchen Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder Nummer 16 des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden an die zuständigen Koordinierenden Stellen nach § 50c des Geldwäschegesetzes übermittelten Daten können von diesen an die zuständigen Aufsichtsbehörden nach § 50 Nummer 9 des Geldwäschegesetzes zur Erfüllung ihrer Aufgaben nach dem Geldwäschegesetz weitergegeben werden.“

AO § 31b Abs. 3a nennt zweimal eine Koordinierende Stelle „nach § 50c des Geldwäschegesetzes“; das vollständig importierte GwG enthält keinen § 50c. BR-Drs. 692/26 fasst Abs. 3a neu (Art. 10, S. 68) und fügt GwG § 50a ein (Art. 19 Nr. 30, S. 104). Beide gelten ab dem Tag nach der Verkündung; nur gemeinsam angewendet löst der neue Verweis auf (Stichtags-Atomarität, in Lean bewiesen).

## Provenienz

- Quelle `data/gii/xml/ao_1977/BJNR006130976.xml`, SHA-256 `01215acde0a41fa75fe49924f03ef2d69f217f69e699f48668562076d0c8c597`, Fassung: Neuf: Neugefasst durch Bek. v. 23.1.2025 I Nr. 24;
- AO 1977 § 31b Abs. 3a: Bytes [172307, 173046) – Wortlaut gegen Roh-XML gegengelesen
- Beleg (gii): [AO § 31b (geltende Fassung)](https://www.gesetze-im-internet.de/ao_1977/__31b.html)
- Beleg (gii): [GwG (geltende Fassung, ohne § 50c)](https://www.gesetze-im-internet.de/gwg_2017/BJNR182210017.html)
- Beleg (amtlich): [BR-Drs. 692/26, Art. 10 (S. 68): Neufassung AO § 31b Abs. 3a](https://dserver.bundestag.de/brd/2026/0692-26.pdf#page=70)
- Beleg (amtlich): [BR-Drs. 692/26, Art. 19 Nr. 30 (S. 104): GwG § 50a](https://dserver.bundestag.de/brd/2026/0692-26.pdf#page=106)
- Lean 4: `lean/LeanRecht/Certs/Anchor_AO31b3a_GwG50c.lean` (Modul `LeanRecht.Certs.Anchor_AO31b3a_GwG50c`)
  - `theorem LeanRecht.Certs.Anchor_AO31b3a_GwG50c.ist_stand : pruefeAlle stand = [.zielFehltInVollstaendigemDokument, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden]` – `by decide`
  - `theorem LeanRecht.Certs.Anchor_AO31b3a_GwG50c.atomar : pruefeAlle (anwendeBatch stand [art10, art19] tag) = [.zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden]` – `by decide`
  - `theorem LeanRecht.Certs.Anchor_AO31b3a_GwG50c.stichtag_alle : pruefeAlle (anwendeBatch stand alle tag) = [.zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden, .zielVorhanden]` – `by decide`
- Lean 4: `lean/LeanRecht/Certs/CI_BR_Drs_692_26_4199d73b.lean` (Modul `LeanRecht.Certs.CI_BR_Drs_692_26_4199d73b`)
  - `theorem LeanRecht.Certs.CI_BR_Drs_692_26_4199d73b.stichtag1_unentscheidbar : unentscheidbareArtikel alle tag1 = ["Art. 26 Abs. 3", "Art. 26 Abs. 5", "Art. 26 Abs. 6"]` – `by decide`
  - `theorem LeanRecht.Certs.CI_BR_Drs_692_26_4199d73b.unentscheidbare_wirkungslos : anwendeBatch stand0 [offen_art_26_abs_3, offen_art_26_abs_5, offen_art_26_abs_6] tag1 = stand0` – `by decide`

## Reparaturvorschlag (HdR)

Quelle: BR-Drs. 692/26 (Gesetzesbeschluss, amtliche PDF; fixtures/br_drs_692_26_hdr.txt)

```text
# leanrecht HdR-Fixture (Wortlaut aus amtlicher PDF, nicht von Hand bearbeitet)
# Drucksache: BR-Drs. 692/26
# Titel: Gesetz für mehr Gerechtigkeit durch die Stärkung der Zollverwaltung und die Bekämpfung der Finanzkriminalität (Gesetzesbeschluss des Deutschen Bundestages vom 12. November 2026)
# Quelle: https://dserver.bundestag.de/brd/2026/0692-26.pdf
# Quelle-SHA256: 6810cb23dc066047737877eac7b67894a398979d10c016793c853c287fe68380
# Abgerufen: 2026-12-09
# Extraktion: pdftotext 26.12.0 (Poppler) ohne -layout; Zeilen 35–40, 4047–4061, 5665–5666, 5677–5679, 6429–6430, 6437–6456, 14538–14539, 14596–14611; Seitenvorschübe entfernt
# Auszug: Gesetzestitel, Art. 10 (S. 68), Art. 19 Eingangssatz (S. 92) und Nr. 30 (S. 104), Art. 26 (S. 206–207); Auslassungen als Zeile „[…]“

Drucksache 692/26
Gesetz für mehr Gerechtigkeit durch die Stärkung der Zollverwaltung und
die Bekämpfung der Finanzkriminalität
Vom ...

Der Bundestag hat mit Zustimmung des Bundesrates das folgende Gesetz beschlossen:

[…]

Drucksache 692/26
– 68 –

Artikel 10
Änderung der Abgabenordnung
Die Abgabenordnung in der Fassung der Bekanntmachung vom 23. Januar 2025 (BGBl. 2025 I Nr. 24), die
zuletzt durch Artikel 6 des Gesetzes vom 22. Oktober 2026 (BGBl. 2026 I Nr. 320) geändert worden ist, wird wie
folgt geändert:
§ 31b Absatz 3a wird durch den folgenden Absatz 3a ersetzt:
„(3a) Die Finanzbehörden übermitteln einer Aufsichtsbehörde der Länder nach § 50 Nummer 9 des Geldwäschegesetzes oder einer Koordinierenden Stelle eines Landes nach § 50a des Geldwäschegesetzes auf Ersuchen
Name und Anschrift der bei ihnen geführten Steuerpflichtigen im Sinne des § 2 Absatz 1 Nummer 13, 14 oder 16
des Geldwäschegesetzes nach Maßgabe des § 55 Absatz 3b des Geldwäschegesetzes, geordnet nach Wirtschaftszweigen und Betriebsgrößenklassen. Sammelersuchen sind zulässig. Die von den Finanzbehörden an die zuständigen Koordinierenden Stellen nach § 50a des Geldwäschegesetzes übermittelten Daten können von diesen an die
zuständigen Aufsichtsbehörden nach § 50 Nummer 9 des Geldwäschegesetzes zur Erfüllung ihrer Aufgaben nach
dem Geldwäschegesetz weitergegeben werden.“

Drucksache 692/26
– 92 –

Artikel 19
Änderung des Geldwäschegesetzes
Das Geldwäschegesetz vom 23. Juni 2017 (BGBl. I S. 1822), das zuletzt durch Artikel 12 Absatz 4 des Gesetzes vom 29. Juni 2026 (BGBl. 2026 I Nr. 197) geändert worden ist, wird wie folgt geändert:

[…]

Drucksache 692/26
– 104 –
30. Nach § 50 wird der folgende § 50a eingefügt:

„§ 50a
Koordinierende Stellen von Bund und Ländern
(1) Die Länder unterhalten eine zentrale Stelle zur Koordinierung der strategischen und risikobasierten
Ausrichtung der Verhinderung und Bekämpfung von Geldwäsche und Terrorismusfinanzierung der zuständigen Stellen des jeweiligen Landes (Koordinierende Stelle).
(2) Die Koordinierenden Stellen der Länder haben insbesondere folgende Aufgaben:
1.

Sicherstellung eines laufenden Informationsaustauschs auf Landesebene zwischen den betroffenen Ressorts aus den Bereichen Strafverfolgung, Finanzverwaltung und Aufsicht zur Verhinderung und Bekämpfung von Geldwäsche und Terrorismusfinanzierung,

2.

Zusammenarbeit mit den für die Verhinderung und Bekämpfung von Geldwäsche und Terrorismusfinanzierung zuständigen Behörden und Gremien,

3.

Unterstützung der jeweils zuständigen Stellen nach § 50 Nummer 9 bei der Bestimmung der Verpflichteten nach § 2 Absatz 1 Nummer 13, 14 und 16 durch Datenabrufe nach § 55 Absatz 3b und Übermittlung dieser Daten zur Aufsichtswahrnehmung nach § 51.

(3) Das Bundesministerium der Finanzen unterhält eine Koordinierende Stelle Bund, die die Koordinierenden Stellen der Länder bei der Aufgabenwahrnehmung nach den Absätzen 1 und 2 unterstützt.“

[…]

Drucksache 692/26
– 206 –

Artikel 26
Inkrafttreten
(1) Dieses Gesetz tritt vorbehaltlich der Absätze 2 bis 6 am 1. Januar 2027 in Kraft.
(2) Die Artikel 10, 17, 19 und 23 Absatz 10 treten am Tag nach der Verkündung in Kraft.

Drucksache 692/26
– 207 –
(3) Artikel 13 Nummer 1 Buchstabe b tritt an dem Tag in Kraft, an dem die Generalzolldirektion ihre
innerorganisatorische Zielstruktur eingenommen hat. Das Bundesministerium der Finanzen gibt diesen Tag im
Bundesanzeiger bekannt.
(4) Artikel 13 Nummer 2 bis 4 tritt am 1. Januar 2028 in Kraft.
(5) Artikel 23 Absatz 9 tritt an dem Tag in Kraft, an dem die technischen Voraussetzungen zur Speicherung
der Daten nach § 3 Absatz 1 Nummer 11 und § 29 Nummer 4 des AZR-Gesetzes im Ausländerzentralregister
vorliegen. Das Bundesministerium des Innern gibt den Tag des Inkrafttretens im Bundesgesetzblatt bekannt.
(6) Artikel 9 tritt am Tag der Inbetriebnahme des Europäischen Reiseinformations- und -genehmigungssystems, das durch Beschluss der Kommission gemäß Artikel 88 Absatz 1 der Verordnung (EU) 2018/1240 festgelegt wird, in Kraft. Das Bundesministerium des Innern gibt den Tag des Inkrafttretens im Bundesgesetzblatt
bekannt.
```

Die Reparatur liegt bereits im Gesetzgebungsverfahren: BR-Drs. 692/26 fasst § 31b Absatz 3a neu (Art. 10, S. 68) und fügt GwG § 50a ein (Art. 19 Nr. 30, S. 104). Beide Artikel treten am Tag nach der Verkündung in Kraft und lösen den Verweis nur gemeinsam auf (Stichtags-Atomarität, Lean-Satz im CI-Zertifikat). Eine eigene Meldung ist nicht nötig, solange der Beschluss nicht scheitert oder Art. 10 und Art. 19 getrennt werden.

**Prüfhinweis:** Falls Art. 10 oder Art. 19 Nr. 30 im weiteren Verfahren entfällt, bleibt der Verweis auf den nicht existierenden § 50c GwG bestehen; dann Meldung an das BMF.

**Maschinelle Gegenprobe** (`hdr.rs` + `ci-lint` gegen alle Gesetze, Entwurf SHA-256 `22b8618c911a8154`): 2 Befehle, 0 nicht unterstützt; behoben 1 (davon 1/1 Verweise dieses Befunds), neu eingeführt 0, unentscheidbar 3 → **bestanden**.

---
*Erzeugt von leanrecht 0.1.0 aus `fixtures/audit_verifiziert.json`, `results/sanctions_report.json` und dem GII-XML. Redaktioneller Hinweis, keine Rechtsberatung. Entwurf zur Prüfung vor Versand — kein automatischer Versand.*
