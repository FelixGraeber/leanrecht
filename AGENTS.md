# AGENTS.md (leanrecht.de)

## Projektziel
`leanrecht.de` verifiziert deutsches Bundesrecht stichtagsbezogen mit einer deterministischen Rust-Engine und minimalen, eigenständigen Lean-4-Zertifikaten je Befund.

## Harte Regeln
1. **Kein Schein-Rigor:** Jedes Lean-Zertifikat muss mit `lake build` ohne `sorry`, ohne `native_decide` und ohne eigene `axiom`-Deklarationen kompilieren (`lean/scripts/audit.sh`).
2. **Vierwertiger Prüfstatus (nie binär `active`):**
   `zielVorhanden | zielAufgehoben | zielFehltInVollstaendigemDokument | datenlageOffen`.
   Ohne Vollständigkeitsnachweis für das Zieldokument darf niemals ein fehlender Paragraf behauptet werden.
3. **Orthogonale Verweistypen:** `zielEbene`, `zeitbindung` und `funktion` getrennt modellieren (mit jeweils `unbekannt`).
4. **Provenienz & Gegenbeleg:** Jeder Befund trägt Quelldatei-SHA-256, Byte-Span, Fassungsstand und ein explizites Feld `Gegenbeleg` (Herausgeber-Hinweis, Entsprechungsklausel, Fortgeltungsanordnung).
5. **Rust zuerst:** Fetching, XML-Parsing, Indexierung, Zitationsanalyse, Rückwärtsgraph und Zertifikatsgenerierung laufen in Rust (`crates/`). Lean 4 prüft kleine Einzelzertifikate je Befund statt eines 30-GB-Monolithen.
6. **Stichtags-Atomarität:** Änderungsartikel mit gleichem Wirksamkeitszeitpunkt (z. B. Art. 10 und Art. 19 in BR-Drs. 692/26) werden stets gemeinsam angewendet. Ereignisabhängige Termine (z. B. Art. 9, Art. 13 Nr. 1 Buchst. b und Art. 23 Abs. 9 nach Art. 26) werden als `unentscheidbar` markiert.
