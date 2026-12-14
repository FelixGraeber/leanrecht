<!-- ENTWURF ZUR PRÜFUNG — NICHT AUTOMATISCH VERSANDT -->

# E-Mail-Entwurf 02: IT-Referat der Landeshauptstadt München (Open Source / Open Data)

- **An:** `rit@muenchen.de`
- **z. Hd.:** Frau Dr. Laura Dornheim, IT-Referentin der Landeshauptstadt München (und Team Open Source / Open Data)
- **Betreff:** Open-Source-Verweisprüfer für das Münchner Stadtrecht (348 Satzungen in <2 s) & Anregung für Open Data
- **Anlage:** `01-bereinigungsdossier.pdf` (2 Seiten)

---

Sehr geehrte Frau Dr. Dornheim,
sehr geehrtes Team im IT-Referat,

die Landeshauptstadt München ist mit "Public Money, Public Code", `muenchen.digital` und dem Open-Data-Portal bundesweit Vorreiterin für offene Verwaltungssoftware. Genau daran knüpft ein kleines Open-Source-Projekt an, das ich gerade für München gebaut und veröffentlicht habe:

**`leanrecht.de/muenchen`** (Live-Ansicht: https://felixgraeber.github.io/leanrecht/muenchen/ · Quellcode: https://github.com/FelixGraeber/leanrecht)

Was das Werkzeug heute konkret leistet:

1. **Dreistufige Verweisprüfung in unter 2 Sekunden:** Ein in Rust geschriebener Scanner prüft alle 348 Münchner Satzungen und Verordnungen gegen 36 bayerische Landesgesetze und alle 6.153 Bundesgesetze. Die stärksten Befunde werden zusätzlich als maschinell geprüfte Lean-4-Zertifikate erzeugt (131 Sätze, 0 `sorry`, 0 `native_decide`).
2. **Konkreter Nutzen für das Stadtrecht:** Im Live-Abgleich gegen `stadt.muenchen.de` (Stand 14.12.2026) wurden 14 städtische Vorschriften mit 21 veralteten Rechtsverweisen bestätigt, darunter die 2026 geänderte Geschäftsordnung des Stadtrats (Nr. A19), die Kita-Gebührensatzung (Nr. 580) und die Zweitwohnungsteuersatzung (Nr. 997). Eine zweiseitige Übersicht habe ich beigefügt und ebenfalls als Hinweis für das Direktorium vorbereitet.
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
