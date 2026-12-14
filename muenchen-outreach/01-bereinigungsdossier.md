<!-- ENTWURF ZUR PRÜFUNG — NICHT AUTOMATISCH VERSANDT -->

# Bereinigungsdossier: Münchner Stadtrecht

**Stand:** 14.12.2026  
**Gegenstand:** 8 ausgewählte Kernbefunde (aus 18 live bestätigten städtischen Vorschriften mit 25 veralteten Rechtsverweisen) sowie akute 31-Tage-Fristwarnung zu Nr. 331 (ACVV)  
**Online-Dokumentation mit Lean-4-Zertifikaten:** https://leanrecht.vercel.app/muenchen/ (Spiegel: https://felixgraeber.github.io/leanrecht/muenchen/)  
**Quellcode (Open Source):** https://github.com/FelixGraeber/leanrecht

## 1. Kurzzusammenfassung

Im Rahmen des offenen Forschungs- und Dokumentationsprojekts `leanrecht.de/muenchen` wurden alle **348 Satzungen und Verordnungen** des Münchner Stadtrechts (ARS `091620000000`) automatisiert gegen alle **773 bayerischen Landesgesetze und Verordnungen** (BAYERN.RECHT) und **6.153 Bundesgesetze und Bundesverordnungen** (gesetze-im-internet.de) auf Verweisintegrität und Rangordnungs-Invarianten geprüft. Die stärksten Treffer wurden in **Lean 4** (169 Sätze für München, 0 `sorry`, 0 `native_decide`, 0 eigene Axiome) formalisiert und am **14.12.2026** einzeln gegen die veröffentlichten Live-Fassungen auf `stadt.muenchen.de` und `gesetze-bayern.de` abgeglichen.

Das Ergebnis zeigt einen gut eingrenzbaren, redaktionell bereinigbaren Bestand und eine konkrete kurzfristige Frist:

- **Akute Fristwarnung (31 Tage):** Die Alkohol- und Cannabisverbotsverordnung (**Nr. 331 ACVV**, Alter Botanischer Garten / Karl-Stützel-Platz, Live-Version 1) tritt nach § 6 ACVV am **14.01.2027** automatisch außer Kraft (4-Jahres-Höchstgrenze nach Art. 30 Abs. 1 Satz 2 LStVG). Zudem fehlt bei **10 weiteren** bewehrten LStVG-Verordnungen die nach Art. 50 Abs. 2 Satz 1 LStVG vorgesehene ausdrückliche Befristungsklausel.
- **18 städtische Vorschriften** enthalten **25 live bestätigte Verweisfehler** (aufgehobene Gesetze oder nicht mehr existierende Paragrafen bzw. Absätze), darunter selbst im Jahr 2026 geänderte Vorschriften (Geschäftsordnung Nr. A19 und Gewerbe- und Bauabfallentsorgungssatzung Nr. 273).
- **5 weitere geprüfte Vorschriften** sowie **2 mehrdeutige Aufzählungen** (Nr. 55 § 1 Abs. 2 Nr. 2) wurden bewusst **nicht** als Fehler der Landeshauptstadt eingestuft: zwei Verordnungen fremder Erlassbehörden (Nr. A10 Regierung von Oberbayern, Nr. A18 Landratsamt Dachau), zwei Vorschriften mit wirksamer Fortgeltung oder Bestandsschutz (Nr. 250, Nr. 880114) sowie ein redaktioneller Herausgeberhinweis (Nr. A17).
- Ein Verweisfehler bedeutet nicht automatisch die Unwirksamkeit einer Satzung oder die Rechtswidrigkeit eines Bescheids. Eine Sammelbereinigung erhöht jedoch Rechtssicherheit, Lesbarkeit und Zitiergenauigkeit für Bürgerschaft und Verwaltung.

## 2. Die 8 wichtigsten Verweisbefunde (live bestätigt am 14.12.2026)

| Nr. | Vorschrift (Live-Version) | Fundstelle und Wortlaut (Auszug) | Befund | Nachfolgenorm / Handlungsbedarf |
|---|---|---|---|---|
| **A19** | Geschäftsordnung des Stadtrats (GeschO, Fassung 30.09.2026, Version 32) | § 4 Nr. 26: "Darlehen nach dem Bundessozialhilfegesetz und dem Bundesversorgungsgesetz" | BSHG zum 01.01.2005 aufgehoben (selbst in der 2026 geänderten GeschO stehen geblieben) | **SGB XII** (Hinweis: auch BVG zum 01.01.2024 durch SGB XIV abgelöst) |
| **273** | Gewerbe- und Bauabfallentsorgungssatzung (Fassung 01.07.2026, Version 9) | § 3 Abs. 2: "Art. 31 BayAbfG in der Fassung der Neubekanntmachung vom 09.08.1996 bleibt unberührt." | Bereits das BayAbfG 1996 endet mit Art. 30 (Inkrafttreten); Art. 31 war die alte Nummer von 1991 | **Art. 27 BayAbfG** (Beseitigung verbotener Ablagerungen) |
| **155** | Dante-Stadionverordnung (Fassung 10.12.2016, Version 2) | § 9 Abs. 2: "insbesondere § 55 Abs. 1 Nr. 25 Waffengesetz über den Gebrauch von Schusswaffen und § 53 Abs. 3 Nr. 5 in Verbindung mit § 39 Waffengesetz" | § 55 Abs. 1 WaffG hat heute nur Nrn. 1 bis 4 und regelt Ausnahmen; historische WaffG-Nummerierung | Redaktionelle Streichung des überholten Beispielhinweises oder Anpassung an geltendes WaffG (§ 42, § 53 WaffG) |
| **840** | Ländeanlagesatzung (Fassung 29.11.2000, Version 1) | § 9 Abs. 2: "Verstöße gegen § 6 Abs. 1 Ziffer 8 nach § 61 Abs. 1 Nr. 1/Nr. 2 und Abs. 3 Kreislaufwirtschafts- und Abfallgesetz mit Geldbuße geahndet werden" | KrW-/AbfG zum 01.06.2012 aufgehoben | **§ 69 KrWG** (Tatbestandszuordnung im Einzelnen prüfen) |
| **997** | Zweitwohnungsteuersatzung (ZwStS, Fassung 01.01.2022, Version 2) | § 8 Abs. 1 Satz 2: "Die Anmeldung oder Abmeldung von Personen nach dem Bayerischen Meldegesetz gilt als Anzeige im Sinne dieser Vorschrift." | Bayerisches Meldegesetz zum 01.11.2015 aufgehoben (im Vollzug durch Formularversand abgemildert) | **§ 17 Bundesmeldegesetz (BMG)** |
| **580** | Kita-Gebührensatzung (Fassung 31.08.2024, Version 6) | § 4: "§ 58a des Achten Buchs Sozialgesetzbuch ist zum Nachweis des alleinigen Sorgerechts vorzulegen."<br>§ 5 Abs. 2: "(Art. 23a Abs. 8 Bayerisches Kinderbildungs- und -betreuungsgesetz)" | § 58a SGB VIII existiert nicht mehr.<br>Art. 23a BayKiBiG aufgehoben; Weiteranwendung nach Art. 34 Abs. 4 BayKiBiG nur für **vor dem 01.01.2025 geborene Kinder** | § 4: **§ 58 Abs. 2 SGB VIII**<br>§ 5 Abs. 2: Jahrgangsabgrenzung nach Art. 34 Abs. 4 BayKiBiG klarstellen |
| **740** | Heimatpflegersatzung (Fassung 01.01.2021, Version 2) | § 2 Abs. 4: "Die Abberufung sowie die Niederlegung des Amtes (Art. 19 Abs. 4 GO) ist nur bei Vorliegen eines wichtigen Grundes möglich." | Art. 19 Abs. 4 GO existiert nicht | **Art. 19 Abs. 1 Satz 2 und Abs. 2 Satz 1 GO** |
| **680 / 705** | FachschulS Schnitt und Entwurf (Nr. 680, v1) & FachakademieS Darstellende Kunst (Nr. 705, v1) | Nr. 680 § 22 Abs. 3, 4: "Art. 54 Abs. 6 Satz 1 / Satz 2 BayEUG"<br>Nr. 705 § 34 Abs. 2: "ihrer Rechte nach Art. 86 Abs. 9 BayEUG" | Art. 54 BayEUG hat heute 5 Absätze; Art. 86 BayEUG hat heute 4 Absätze | Nr. 680: **Art. 54 Abs. 5 Satz 1 und Satz 2 BayEUG**<br>Nr. 705: **Art. 88 Abs. 4 BayEUG** |

### Amtliche Live-URLs (abgerufen am 14.12.2026)

- Nr. 331 (ACVV, Frist 14.01.2027): `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/331/version1/0.html`
- Nr. A19: `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/A19/version32/0.html`
- Nr. 273: `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/273/version9/0.html`
- Nr. 155: `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/155/version2/0.html`
- Nr. 840: `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/840/version1/0.html`
- Nr. 997: `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/997/version2/0.html`
- Nr. 580: `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/580/version6/0.html`
- Nr. 740: `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/740/version2/0.html`
- Nr. 680 / 705: `https://stadt.muenchen.de/rathaus/stadtrecht/vorschrift/680/version1/0.html` · `.../705/version1/0.html`
- Nr. 55 / 606 / 614: `.../55/version1/0.html` · `.../606/version1/0.html` · `.../614/version1/0.html`

## 3. Vorschlag zur redaktionellen Bereinigung (Textbausteine)

Hinweis zur Rechtsform: Satzungen (Nr. 55, 273, 580, 606, 614, 680, 705, 740, 840, 997) können gebündelt in einer **Sammel-Änderungssatzung** angepasst werden. Die **Geschäftsordnung des Stadtrats** (Nr. A19, Art. 45 GO) sowie die **LStVG-Verordnungen** (Nr. 155 Dante-StadionV und ggf. Nr. 331 ACVV) erfordern jeweils die eigene Beschlussform.

### A. Entwurf einer Sammel-Änderungssatzung (redaktionelle Bereinigung von Rechtsverweisen)

- **Artikel 1 (Statistiksatzung, Stadtrecht Nr. 55):** In § 5 Abs. 2 wird der Verweis auf den ersatzlos aufgehobenen `Art. 10 BayStatG` (Statistischer Genehmigungsausschuss) gestrichen bzw. angepasst.
- **Artikel 2 (Gewerbe- und Bauabfallentsorgungssatzung, Stadtrecht Nr. 273):** In § 3 Abs. 2 wird die Angabe "Art. 31 BayAbfG in der Fassung der Neubekanntmachung vom 09.08.1996" durch die Angabe "Art. 27 BayAbfG" ersetzt.
- **Artikel 3 (Kita-Gebührensatzung, Stadtrecht Nr. 580):** In § 4 werden die Wörter "§ 58a des Achten Buchs Sozialgesetzbuch" durch die Wörter "§ 58 Abs. 2 des Achten Buchs Sozialgesetzbuch" ersetzt. *(Prüfhinweis zu § 5 Abs. 2: Klärung der Bezugnahme auf Art. 23a Abs. 8 BayKiBiG angesichts Art. 34 Abs. 4 BayKiBiG für ab 01.01.2025 Geborene.)*
- **Artikel 4 (Eingangsklassen an städtischen Realschulen und Gymnasien, Stadtrecht Nr. 606 und Nr. 614):** In Nr. 606 § 2 Abs. 3 wird "§ 26 Abs. 7 der Schulordnung für die Realschulen in Bayern (RSO)" durch "§ 2 Abs. 7 BayRSO" ersetzt; in Nr. 614 § 2 Abs. 3 wird "§ 26 Abs. 6 der Schulordnung für die Gymnasien in Bayern (GSO)" durch "§ 2 Abs. 6 BayGSO" ersetzt.
- **Artikel 5 (Fachschulsatzung Nr. 680 und Fachakademiesatzung Nr. 705):** In Nr. 680 § 22 Abs. 3, 4 wird "Art. 54 Abs. 6 Satz 1 / Satz 2 BayEUG" durch "Art. 54 Abs. 5 Satz 1 / Satz 2 BayEUG" ersetzt; in Nr. 705 § 34 Abs. 2 Satz 2 wird "Art. 86 Abs. 9 BayEUG" durch "Art. 88 Abs. 4 BayEUG" ersetzt.
- **Artikel 6 (Heimatpflegersatzung, Stadtrecht Nr. 740):** In § 2 Abs. 4 wird "Art. 19 Abs. 4 GO" durch "Art. 19 Abs. 1 Satz 2 und Abs. 2 Satz 1 GO" ersetzt.
- **Artikel 7 (Ländeanlagesatzung Nr. 840 und Zweitwohnungsteuersatzung Nr. 997):** In Nr. 840 § 9 Abs. 2 wird der Verweis auf `§ 61 KrW-/AbfG` nach fachlicher Prüfung an `§ 69 KrWG` angepasst; in Nr. 997 § 8 Abs. 1 Satz 2 werden die Wörter "nach dem Bayerischen Meldegesetz" durch die Wörter "nach § 17 Bundesmeldegesetz" ersetzt.
- **Artikel 8 (Inkrafttreten):** Diese Satzung tritt am Tag nach ihrer Bekanntmachung in Kraft.

### B. Gesonderte Beschlussformen & akute Fristprüfung

- **Fristprüfung Nr. 331 (ACVV):** Die Verordnung tritt am **14.01.2027** (§ 6 ACVV, Art. 30 Abs. 1 Satz 2 LStVG) außer Kraft; Entscheidung über Neuerlass, Verlängerung oder Auslaufen rechtzeitig vor dem 14.01.2027.
- **Geschäftsordnung des Stadtrats (Nr. A19):** In § 4 Nr. 26 wird "Bundessozialhilfegesetz" durch "Zwölften Buch Sozialgesetzbuch (SGB XII)" ersetzt (optional Mitprüfung von "Bundesversorgungsgesetz").
- **Dante-Stadionverordnung (Nr. 155):** In § 9 Abs. 2 wird der unzutreffende Hinweis auf "§ 55 Abs. 1 Nr. 25 Waffengesetz" gestrichen oder auf die geltenden Vorschriften des Waffengesetzes (§ 42, § 53 WaffG) umgestellt.

## 4. Weitere 9 live bestätigte Vorschriften (kompakter Anhang)

Alle folgenden Vorschriften sind ebenfalls am 14.12.2026 live auf `stadt.muenchen.de` verifiziert und mit SHA-256, Zitat und Lean-4-Zertifikat hinterlegt:

| Nr. | Vorschrift | Fundstelle(n) | Veralteter Verweis | Aktuelle Norm / Hinweis |
|---|---|---|---|---|
| **55** | Statistiksatzung (v1, 1992) | § 5 Abs. 2 | Art. 10 BayStatG (Statistischer Genehmigungsausschuss) | Art. 10 BayStatG ersatzlos aufgehoben |
| **606** | Festlegung der Zahl der Eingangsklassen an Realschulen (v1, 2014) | § 2 Abs. 3 | § 26 Abs. 7 RSO (Bewerberüberhang) | **§ 2 Abs. 7 BayRSO** (§ 26 regelt heute Vorrücken auf Probe, nur 3 Absätze) |
| **614** | Festlegung der Zahl der Eingangsklassen an Gymnasien (v1, 2014) | § 2 Abs. 3 | § 26 Abs. 6 GSO (Bewerberüberhang) | **§ 2 Abs. 6 BayGSO** (§ 26 regelt heute Leistungsbewertung, nur 5 Absätze) |
| **51** | SozialhilfeausschussS (v1, 1990) | § 1, § 2 | §§ 1, 8, 10 BSHG; Art. 2 AGBSHG | SGB XII; AGSG |
| **277** | Hausratsperrmüll-, Wertstoff- und ProblemmüllS (v5) | § 2 Abs. 13 | Kreislaufwirtschafts- und Abfallgesetz (Definition) | § 3 Nr. 5 ElektroG |
| **591** | Heilpädagogische TagesstätteS Allescherstraße (v1) | § 3, § 5, § 7 | §§ 39, 40 BSHG; § 45 Bundesseuchengesetz | § 99 SGB IX; § 34 IfSG |
| **672** | Schul- und PrüfungsO Werklehrer/-innen (v1) | §§ 30, 36, 42, 45 | BayEUG-Gliederung von 1988 (Art. 33, 40, 63) | Redaktionelle Überholung prüfen |
| **852** | Notquartiere-BenutzungsS (v1, 2014) | § 1 Abs. 2 | § 4 DVO zu § 72 BSHG | BSHG§72DV 2001 (§ 4 regelt dort Wohnungsbeschaffung, keine Einrichtungen) |
| **930** | Besondere SiedlungsgebieteVO (v1, 2008) | § 7 | Art. 88 BayBO (Fassung 1979) | Art. 63 BayBO (Abweichungen) |

---

*Hinweis: Dieses Dossier ist Teil eines unabhängigen, quelloffenen Forschungs- und Dokumentationsprojekts. Es stellt keine Rechtsdienstleistung im Sinne von § 2 RDG und keine Steuerberatung im Sinne von §§ 2, 5 StBerG dar. Alle Angaben sind gegen die amtlichen Veröffentlichungen der Landeshauptstadt München sowie des Bundes und des Freistaats Bayern eigenständig zu prüfen.*

**Kontakt:** [Name / Funktion] · [E-Mail] · [Telefon]
