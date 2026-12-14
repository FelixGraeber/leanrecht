<!-- ENTWURF ZUR PRÜFUNG — NICHT AUTOMATISCH VERSANDT -->

# Bereinigungsdossier: Münchner Stadtrecht

**Stand:** 14.12.2026  
**Gegenstand:** 7 ausgewählte Kernbefunde (aus 14 live bestätigten Vorschriften mit 21 veralteten Rechtsverweisen)  
**Online-Dokumentation mit Lean-4-Zertifikaten:** https://felixgraeber.github.io/leanrecht/muenchen/  
**Quellcode (Open Source):** https://github.com/FelixGraeber/leanrecht

## 1. Kurzzusammenfassung

Im Rahmen des offenen Forschungs- und Dokumentationsprojekts `leanrecht.de/muenchen` wurden alle **348 Satzungen und Verordnungen** des Münchner Stadtrechts (ARS `091620000000`) automatisiert gegen **36 bayerische Landesgesetze** (BAYERN.RECHT) und **6.153 Bundesgesetze und Bundesverordnungen** (gesetze-im-internet.de) auf Verweisintegrität geprüft. Die stärksten Treffer wurden in **Lean 4** (131 Sätze, 0 `sorry`, 0 `native_decide`, 0 eigene Axiome) formalisiert und am **14.12.2026** einzeln gegen die veröffentlichten Live-Fassungen auf `stadt.muenchen.de` abgeglichen.

Das Ergebnis zeigt einen gut eingrenzbaren, redaktionell leicht bereinigbaren Bestand:

- **14 städtische Vorschriften** enthalten **21 live bestätigte Verweisfehler** (aufgehobene Gesetze oder nicht mehr existierende Paragrafen bzw. Absätze).
- **5 weitere geprüfte Vorschriften** wurden bewusst **nicht** als Fehler der Landeshauptstadt eingestuft: zwei Verordnungen fremder Erlassbehörden (Nr. A10 Regierung von Oberbayern, Nr. A18 Landratsamt Dachau), zwei Vorschriften mit wirksamer Fortgeltung oder Bestandsschutz (Nr. 250, Nr. 880114) sowie ein redaktioneller Herausgeberhinweis (Nr. A17).
- Ein Verweisfehler bedeutet nicht automatisch die Unwirksamkeit einer Satzung oder die Rechtswidrigkeit eines Bescheids. Eine Sammelbereinigung erhöht jedoch Rechtssicherheit, Lesbarkeit und Zitiergenauigkeit für Bürgerinnen, Bürger und Verwaltung.

## 2. Die 7 Kernbefunde (live bestätigt am 14.12.2026)

| Nr. | Vorschrift (Live-Version) | Fundstelle und Wortlaut (Auszug) | Befund | Nachfolgenorm / Handlungsbedarf |
|---|---|---|---|---|
| **A19** | Geschäftsordnung des Stadtrats (GeschO, Fassung 30.09.2026, Version 32) | § 4 Nr. 26: "Darlehen nach dem Bundessozialhilfegesetz und dem Bundesversorgungsgesetz" | BSHG zum 01.01.2005 aufgehoben (selbst in der 2026 geänderten GeschO stehen geblieben) | **SGB XII** (Hinweis: auch BVG zum 01.01.2024 durch SGB XIV abgelöst) |
| **155** | Dante-Stadionverordnung (Fassung 10.12.2016, Version 2) | § 9 Abs. 2: "insbesondere § 55 Abs. 1 Nr. 25 Waffengesetz über den Gebrauch von Schusswaffen und § 53 Abs. 3 Nr. 5 in Verbindung mit § 39 Waffengesetz" | § 55 Abs. 1 WaffG hat heute nur Nrn. 1 bis 4 und regelt Ausnahmen; historische WaffG-Nummerierung | Redaktionelle Streichung des überholten Beispielhinweises oder Anpassung an geltendes WaffG (§ 42, § 53 WaffG) |
| **840** | Ländeanlagesatzung (Fassung 29.11.2000, Version 1) | § 9 Abs. 2: "Verstöße gegen § 6 Abs. 1 Ziffer 8 nach § 61 Abs. 1 Nr. 1/Nr. 2 und Abs. 3 Kreislaufwirtschafts- und Abfallgesetz mit Geldbuße geahndet werden" | KrW-/AbfG zum 01.06.2012 aufgehoben | **§ 69 KrWG** (Tatbestandszuordnung im Einzelnen prüfen) |
| **997** | Zweitwohnungsteuersatzung (ZwStS, Fassung 01.01.2022, Version 2) | § 8 Abs. 1 Satz 2: "Die Anmeldung oder Abmeldung von Personen nach dem Bayerischen Meldegesetz gilt als Anzeige im Sinne dieser Vorschrift." | Bayerisches Meldegesetz zum 01.11.2015 aufgehoben (im Vollzug durch Formularversand abgemildert) | **§ 17 Bundesmeldegesetz (BMG)** |
| **580** | Kita-Gebührensatzung (Fassung 31.08.2024, Version 6) | § 4: "§ 58a des Achten Buchs Sozialgesetzbuch ist zum Nachweis des alleinigen Sorgerechts vorzulegen."<br>§ 5 Abs. 2: "(Art. 23a Abs. 8 Bayerisches Kinderbildungs- und -betreuungsgesetz)" | § 58a SGB VIII existiert nicht mehr.<br>Art. 23a BayKiBiG aufgehoben; Weiteranwendung nach Art. 34 Abs. 4 BayKiBiG nur für **vor dem 01.01.2025 geborene Kinder** (Gegenbeleg für Altjahrgänge, Klarstellungsbedarf ab 01.01.2025) | § 4: **§ 58 Abs. 2 SGB VIII**<br>§ 5 Abs. 2: Jahrgangsabgrenzung nach Art. 34 Abs. 4 BayKiBiG prüfen und klarstellen |
| **740** | Heimatpflegersatzung (Fassung 01.01.2021, Version 2) | § 2 Abs. 4: "Die Abberufung sowie die Niederlegung des Amtes (Art. 19 Abs. 4 GO) ist nur bei Vorliegen eines wichtigen Grundes möglich." | Art. 19 Abs. 4 GO existiert nicht | **Art. 19 Abs. 1 Satz 2 und Abs. 2 Satz 1 GO** |
| **680 / 705** | FachschulS Schnitt und Entwurf (Nr. 680, Version 1) & FachakademieS Darstellende Kunst (Nr. 705, Version 1) | Nr. 680 § 22 Abs. 3, 4: "Art. 54 Abs. 6 Satz 1 / Satz 2 BayEUG"<br>Nr. 705 § 34 Abs. 2: "ihrer Rechte nach Art. 86 Abs. 9 BayEUG" | Art. 54 BayEUG hat heute 5 Absätze; Art. 86 BayEUG hat heute 4 Absätze | Nr. 680: **Art. 54 Abs. 5 Satz 1 und Satz 2 BayEUG**<br>Nr. 705: **Art. 88 Abs. 4 BayEUG** |

### Amtliche Live-URLs (abgerufen am 14.12.2026)

- Nr. A19: `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/A19/version32/0.html`
- Nr. 155: `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/155/version2/0.html`
- Nr. 840: `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/840/version1/0.html`
- Nr. 997: `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/997/version2/0.html`
- Nr. 580: `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/580/version6/0.html`
- Nr. 740: `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/740/version2/0.html`
- Nr. 680: `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/680/version1/0.html`
- Nr. 705: `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/705/version1/0.html`

## 3. Vorschlag zur redaktionellen Bereinigung (Textbausteine)

Hinweis zur Rechtsform: Satzungen (Nr. 580, 680, 705, 740, 840, 997) können gebündelt in einer **Sammel-Änderungssatzung** angepasst werden. Die **Geschäftsordnung des Stadtrats** (Nr. A19, Art. 45 GO) und die **Dante-Stadionverordnung** (Nr. 155, LStVG-Verordnung) erfordern jeweils die eigene Beschlussform (Geschäftsordnungsbeschluss bzw. Änderungsverordnung).

### A. Entwurf einer Sammel-Änderungssatzung (redaktionelle Bereinigung von Rechtsverweisen)

- **Artikel 1 (Änderung der Kita-Gebührensatzung, Stadtrecht Nr. 580):**
  In § 4 werden die Wörter "§ 58a des Achten Buchs Sozialgesetzbuch" durch die Wörter "§ 58 Abs. 2 des Achten Buchs Sozialgesetzbuch" ersetzt.
  *(Prüfhinweis zu § 5 Abs. 2: Klärung der Bezugnahme auf Art. 23a Abs. 8 BayKiBiG angesichts der auf vor dem 01.01.2025 geborene Kinder beschränkten Übergangsregel in Art. 34 Abs. 4 BayKiBiG.)*
- **Artikel 2 (Änderung der Schul- und Prüfungsordnung der Städtischen Fachschule für Schnitt und Entwurf, Stadtrecht Nr. 680):**
  In § 22 Abs. 3 wird die Angabe "Art. 54 Abs. 6 Satz 1 BayEUG" durch die Angabe "Art. 54 Abs. 5 Satz 1 BayEUG" ersetzt. In § 22 Abs. 4 wird die Angabe "Art. 54 Abs. 6 Satz 2 BayEUG" durch die Angabe "Art. 54 Abs. 5 Satz 2 BayEUG" ersetzt.
- **Artikel 3 (Änderung der Studien- und Prüfungssatzung für die Otto-Falckenberg-Schule, Stadtrecht Nr. 705):**
  In § 34 Abs. 2 Satz 2 wird die Angabe "Art. 86 Abs. 9 BayEUG" durch die Angabe "Art. 88 Abs. 4 BayEUG" ersetzt.
- **Artikel 4 (Änderung der Heimatpflegersatzung, Stadtrecht Nr. 740):**
  In § 2 Abs. 4 wird die Angabe "Art. 19 Abs. 4 GO" durch die Angabe "Art. 19 Abs. 1 Satz 2 und Abs. 2 Satz 1 GO" ersetzt.
- **Artikel 5 (Änderung der Ländeanlagesatzung, Stadtrecht Nr. 840):**
  In § 9 Abs. 2 wird der Verweis auf "§ 61 Abs. 1 Nr. 1/Nr. 2 und Abs. 3 Kreislaufwirtschafts- und Abfallgesetz" nach fachlicher Prüfung der Einzelzuordnung an die einschlägigen Bußgeldtatbestände des **§ 69 Kreislaufwirtschaftsgesetz (KrWG)** angepasst.
- **Artikel 6 (Änderung der Zweitwohnungsteuersatzung, Stadtrecht Nr. 997):**
  In § 8 Abs. 1 Satz 2 werden die Wörter "nach dem Bayerischen Meldegesetz" durch die Wörter "nach § 17 Bundesmeldegesetz" ersetzt.
- **Artikel 7 (Inkrafttreten):**
  Diese Satzung tritt am Tag nach ihrer Bekanntmachung in Kraft.

### B. Gesonderte Beschlussformen

- **Geschäftsordnung des Stadtrats (Nr. A19):** In § 4 Nr. 26 wird "Bundessozialhilfegesetz" durch "Zwölften Buch Sozialgesetzbuch (SGB XII)" ersetzt (optional Mitprüfung von "Bundesversorgungsgesetz" -> SGB XIV).
- **Dante-Stadionverordnung (Nr. 155):** In § 9 Abs. 2 wird der unzutreffende Hinweis auf "§ 55 Abs. 1 Nr. 25 Waffengesetz" (sowie die veraltete Paragrafenfolge "§ 53 Abs. 3 Nr. 5 in Verbindung mit § 39 Waffengesetz") gestrichen oder auf die geltenden Vorschriften des Waffengesetzes (§ 42, § 53 WaffG) umgestellt.

## 4. Weitere 6 live bestätigte Vorschriften (kompakter Anhang)

Alle folgenden Vorschriften sind ebenfalls am 14.12.2026 live auf `stadt.muenchen.de` verifiziert und im Online-Register unter `https://felixgraeber.github.io/leanrecht/muenchen/` mit SHA-256, Zitat und Lean-4-Zertifikat hinterlegt:

| Nr. | Vorschrift | Fundstelle(n) | Veralteter Verweis | Aktuelle Norm / Hinweis |
|---|---|---|---|---|
| **51** | SozialhilfeausschussS (v1) | § 1, § 2 | §§ 1, 8, 10 BSHG; Art. 2 AGBSHG | SGB XII; AGSG |
| **277** | Hausratsperrmüll-, Wertstoff- und ProblemmüllS (v5) | § 2 Abs. 13 | Kreislaufwirtschafts- und Abfallgesetz (Definition) | § 3 Nr. 5 ElektroG |
| **591** | Heilpädagogische TagesstätteS Allescherstraße (v1) | § 3, § 5, § 7 | §§ 39, 40 BSHG; § 45 Bundesseuchengesetz | § 99 SGB IX; § 34 IfSG |
| **672** | Schul- und PrüfungsO Werklehrer/-innen (v1) | §§ 30, 36, 42, 45 | BayEUG-Gliederung von 1988 (Art. 33, 40, 63) | Redaktionelle Überholung prüfen |
| **852** | Notquartiere-BenutzungsS (v1) | § 1 Abs. 2 | § 4 DVO zu § 72 BSHG | BSHG§72DV 2001 (§ 4 regelt dort Wohnungsbeschaffung, keine Einrichtungen) |
| **930** | Besondere SiedlungsgebieteVO (v1) | § 7 | Art. 88 BayBO (Fassung 1979) | Art. 63 BayBO (Abweichungen) |

---

*Hinweis: Dieses Dossier ist Teil eines unabhängigen, quelloffenen Forschungs- und Dokumentationsprojekts. Es stellt keine Rechtsdienstleistung im Sinne von § 2 RDG dar. Alle Angaben sind gegen die amtlichen Veröffentlichungen der Landeshauptstadt München und des Bundes bzw. Freistaats Bayern eigenständig zu prüfen.*

**Kontakt:** [Name / Funktion] · [E-Mail] · [Telefon]
