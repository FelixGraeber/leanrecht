<!-- ENTWURF ZUR PRÜFUNG — NICHT AUTOMATISCH VERSANDT -->

# E-Mail-Entwurf 02: IT-Referat der Landeshauptstadt München (Open Source / Open Data)

- **An:** `rit@muenchen.de`
- **z. Hd.:** Frau Dr. Laura Dornheim, IT-Referentin der Landeshauptstadt München (und Team Open Source / Open Data)
- **Betreff:** Open-Source-Verweisprüfer für das Münchner Stadtrecht (348 × 773 × 6.153 Normen in <1 s) & Anregung für Open Data
- **Anlage:** `01-bereinigungsdossier.pdf` (2 Seiten)

---

Sehr geehrte Frau Dr. Dornheim,
sehr geehrtes Team im IT-Referat,

die Landeshauptstadt München ist mit "Public Money, Public Code", `muenchen.digital` und dem Open-Data-Portal bundesweit Vorreiterin für offene Verwaltungssoftware. Genau daran knüpft ein kleines Open-Source-Projekt an, das ich gerade für München gebaut und veröffentlicht habe:

**`leanrecht.de/muenchen`** (Live-Ansicht: https://leanrecht.vercel.app/muenchen/ · Spiegel: https://felixgraeber.github.io/leanrecht/muenchen/ · Quellcode: https://github.com/FelixGraeber/leanrecht)

Was das Werkzeug heute konkret leistet:

1. **Dreistufige Verweis- und Rangordnungsprüfung in unter einer Sekunde:** Ein in Rust geschriebener Scanner prüft alle 348 Münchner Satzungen und Verordnungen gegen alle 773 bayerischen Landesgesetze und alle 6.153 Bundesgesetze sowie deterministische Rangordnungs-Invarianten (LStVG-Befristung, Bußgeld-Obergrenzen, unmittelbare EU-Verordnungen). Die stärksten Befunde und 10 deontische Kollisionsfälle sind als maschinell geprüfte Lean-4-Beweise hinterlegt (169 Sätze für München, 0 `sorry`, 0 `native_decide`).
2. **Konkreter Nutzen für das Stadtrecht:** Im Live-Abgleich gegen `stadt.muenchen.de` (Stand 14.12.2026) wurden 18 städtische Vorschriften mit 25 veralteten Rechtsverweisen bestätigt, darunter erst 2026 geänderte Vorschriften (Geschäftsordnung Nr. A19, Gewerbe- und Bauabfallentsorgungssatzung Nr. 273), die Kita-Gebührensatzung (Nr. 580) und die Zweitwohnungsteuersatzung (Nr. 997). Zudem zeigt die automatische LStVG-Verfallsuhr, dass Nr. 331 (ACVV) am 14.01.2027 (in 31 Tagen) automatisch außer Kraft tritt. Eine zweiseitige Übersicht habe ich beigefügt und ebenfalls als Hinweis für das Direktorium vorbereitet.
3. **Formal geprüfter Zweitwohnungsteuer-Rechner:** Ein kleiner, vollständig deterministischer Rechner zur Münchner Zweitwohnungsteuersatzung und Art. 3 Abs. 3 BayKAG (inkl. Drittel-Gleitzone und Folgemonatsregel), dessen JavaScript-Kern per Test bitgleich gegen Lean 4 und Rust geprüft ist.

Aus technischer Sicht sehe ich zwei naheliegende Anknüpfungspunkte für das IT-Referat und das Direktorium:

- **Münchner Stadtrecht als strukturiertes Open Data:** Aktuell liegen die Satzungstexte auf `stadt.muenchen.de` als Word-HTML vor. Ein laufend aktualisierter Export als strukturiertes XML, JSON oder Markdown auf `opendata.muenchen.de` (mit stabiler Vorschriftsnummer und Fassungsstand) würde automatische Qualitätsprüfungen, Suchwerkzeuge und Civic-Tech-Anwendungen massiv erleichtern.
- **Automatischer "Stadtrecht-Linter" vor Stadtratsbeschluss:** Das Open-Source-Werkzeug könnte als leichter, lokal laufender CI-Prüfschritt im Redaktionsprozess des Direktoriums neue Satzungsentwürfe vor der Einbringung automatisch auf tote Verweise gegen Stadt-, Landes- und Bundesrecht prüfen.

Das gesamte Projekt steht unter offener Lizenz zur freien Verfügung. Falls Interesse an einem kurzen 20-minütigen Austausch mit dem Open-Source- oder Open-Data-Team besteht, bin ich sehr gerne dabei.

Mit freundlichen Grüßen

[Vorname Nachname]  
[E-Mail-Adresse]  
[Telefonnummer]  
[GitHub / Web-Link]
