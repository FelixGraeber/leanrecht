<!-- ENTWURF ZUR PRÜFUNG — NICHT AUTOMATISCH VERSANDT -->

# E-Mail-Entwurf 04: Code for Munich / München Transparent (OParl-Austausch + Bug-Report)

- **An:** `info@muenchen-transparent.de`
- **Betreff:** Dankeschön für eure OParl-API (Nutzung in leanrecht.de/muenchen) + kleiner Bug-Report zu `/oparl/v1.0/list/paper`
- **Anlage:** keine erforderlich (Links im Text)

---

Hallo liebes München-Transparent-Team,

vielen Dank für eure Arbeit an `muenchen-transparent.de` und der OParl-Schnittstelle! Ohne euren sauberen OParl-Zugang zu den Münchner Stadtratsvorlagen wäre die Live-Anbindung in meinem neuen Open-Source-Projekt deutlich aufwendiger gewesen.

Kurz zum Kontext: Unter https://leanrecht.vercel.app/muenchen/ (Spiegel: https://felixgraeber.github.io/leanrecht/muenchen/, Quellcode: https://github.com/FelixGraeber/leanrecht) prüfe ich alle 348 Münchner Satzungen und Verordnungen automatisiert dreistufig gegen alle 773 bayerischen Landesgesetze und 6.153 Bundesgesetze (Rust + Lean 4). Dabei nutze ich eure OParl-API als Live-Monitor, um aktuelle Stadtratsvorlagen mit Satzungsbezug automatisch den betroffenen Vorschriften im Stadtrecht zuzuordnen.

Beim Anbinden ist mir ein kleiner, leicht reproduzierbarer Bug in eurem OParl-Body-Objekt aufgefallen, den ich euch kurz melden wollte:

- Das Body-Objekt unter `https://www.muenchen-transparent.de/oparl/v1.0/body/0` gibt im Feld `"paper"` die URL `https://www.muenchen-transparent.de/oparl/v1.0/list/paper` zurück.
- Ein Abruf dieser URL liefert aktuell **HTTP 404**.
- Der tatsächlich funktionierende Endpunkt liegt unter `https://www.muenchen-transparent.de/oparl/v1.0/body/0/list/paper` (mit `/body/0/` im Pfad) und funktioniert dort inklusive `created_since`-Filter einwandfrei.

In meinem OParl-Client nutze ich derzeit direkt `/oparl/v1.0/body/0/list/paper` als Workaround; vielleicht hilft der Hinweis, den Link im Body-Objekt bei Gelegenheit geradezuziehen, damit generische OParl-Clients nicht ins Leere laufen.

Wenn ihr Lust auf einen kurzen kollegialen Austausch habt, zum Beispiel zur Frage, wie man Stadtratsvorlagen, RIS-Vorlagen und das Münchner Stadtrecht dauerhaft besser maschinenlesbar verknüpfen oder als Open Data bei der Stadt anregen kann, meldet euch sehr gerne.

Viele Grüße

[Vorname Nachname]  
[E-Mail-Adresse]  
[GitHub / Link]
