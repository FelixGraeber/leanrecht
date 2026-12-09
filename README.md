# leanrecht.de

Stichtagsbezogene formale Verifikation deutschen Bundesrechts in Rust und Lean 4.

## Architektur
- **Rust-Engine (`crates/leanrecht-core`, Binary `leanrecht` aus `crates/leanrecht-cli`):**
  - `fetch`: höflicher HTTP/1.1-GII-Fetcher mit Retry/Backoff (429/5xx), atomaren Schreibvorgängen und SHA-256-Manifest (`manifest.jsonl`, `manifest.json`).
  - `gii`: paralleler `rayon`-XML-Parser (`BJNR-doknr` + GII-Slug, Byte-Spans, Vollständigkeitsnachweis je Dokument).
  - `citations`: Zitationsparser mit drei orthogonalen Achsen (`zielEbene`, `zeitbindung`, `funktion`).
  - `patch`: stichtagsatomare Anwendung von Änderungsartikeln (gleicher Stichtag = ein Batch, ereignisabhängig = `unentscheidbar`).
  - `sanctions`: Sanktionsketten (intra/extern), GII-Goldlabels („nicht ausführbar“), Rückwärtsindex.
  - `lean_gen`: ein Lean-4-Zertifikat je Befund.
  - `model`: vierwertige Prüfung, 1:1 gespiegelt zu `lean/LeanRecht/Kernel.lean`.
- **Lean-4-Kernel (`lean/LeanRecht/Kernel.lean`):** vierwertiger Prüfstatus (`zielVorhanden`, `zielAufgehoben`, `zielFehltInVollstaendigemDokument`, `datenlageOffen`), orthogonale Verweistypen, `Gegenbeleg`. Jedes Zertifikat in `LeanRecht/Certs/` beweist das Rust-Urteil per `decide` neu – ohne `sorry`, ohne `native_decide`, ohne eigene Axiome.

## Schnellstart
```bash
cargo test
cargo build --release
./target/release/leanrecht fetch --data-dir data/gii              # optional, lädt ~6 150 Normen
./target/release/leanrecht anchor-check --data-dir data/gii --lean-dir lean
./target/release/leanrecht scan-sanctions --data-dir data/gii --lean-dir lean --out results/sanctions_report.json
./target/release/leanrecht stats --data-dir data/gii
cd lean && lake build && ./scripts/audit.sh
```

`anchor-check` und `scan-sanctions` erzeugen die Zertifikate in `lean/LeanRecht/Certs/` neu, entfernen veraltete und schreiben `AllCerts.lean`.

## Audit (`lean/scripts/audit.sh`)
1. Textprüfung aller Lean-Quellen auf `sorry`, `admit`, `native_decide` und `axiom`-Deklarationen.
2. Kernelprüfung: `#print axioms` für jedes Theorem in `Kernel.lean` und `Certs/*.lean`. Zulässig sind nur `propext`, `Classical.choice` und `Quot.sound`. Ein `native_decide` würde als Axiom `…native_decide.ax_…` sichtbar und den Lauf scheitern lassen.

## Designentscheidungen
- **Kein Fehlen ohne Vollständigkeit:** Ist das Zieldokument nicht nachweislich vollständig importiert, lautet das Ergebnis `datenlageOffen`. Dasselbe gilt für EU-, Landes- und unbekannte Ziele, für statische und unbekannte Zeitbindung und für Satz-Ebene (Sätze werden nicht geprüft). „Absatz 1“ auf einer Einheit mit einem einzigen unnummerierten Absatz bleibt offen.
- **Teilimport-Schutz:** `anchor-check` kürzt das GwG im Speicher vor § 50. Alle betroffenen Verweise werden `datenlageOffen`; ohne Schutz entstünden drei falsche „FEHLT“-Befunde.
- **BR-Drs. 692/26 (`fixtures/br_drs_692_26.json`):** Wortlaut von Art. 10 (S. 68), Art. 19 Nr. 30 (S. 104) und Art. 26 (S. 206–207) wörtlich aus der amtlichen PDF (URL und SHA-256 in der Fixture). Art. 10 fasst AO § 31b Abs. 3a neu (`ReplaceAbsatz`, nennt § 50a und § 50 Nr. 9 GwG je zweimal); Art. 19 Nr. 30 fügt GwG § 50a mit drei Absätzen ein (Abs. 2 mit drei Nummern). Art. 26 ist als sechs Absätze erfasst; `laden` prüft, dass jeder modellierte Artikel genau den dort bestimmten Zeitpunkt trägt. Art. 10 und 19 (Tag nach der Verkündung) werden atomar angewendet; Art. 9, Art. 13 Nr. 1 Buchst. b und Art. 23 Abs. 9 sind ereignisabhängig (`unentscheidbar`), Art. 13 Nr. 2–4 (1. Januar 2028) ist am Stichtag nicht wirksam. Die Reihenfolge innerhalb des Batches ist nachweislich egal.
- **Lean-Übersetzung der Änderungsbefehle:** Jeder Befehl wird auf eine Kopie des Zieldokuments angewendet und genau so nach Lean übertragen (`replaceAbsatz` trägt die aus dem neuen Wortlaut extrahierten Verweise). Ein nicht übersetzbarer Befehl bricht die Zertifikatserzeugung mit Fehler ab, statt still zu entfallen. `naiv_nur_art10` beweist, dass die Zielliste von AO § 31b Abs. 3a von § 50c auf § 50a umgestellt ist, § 50a vor Art. 19 fehlt und nach Art. 10 + Art. 19 vorhanden ist.
- **Präzisionswächter im Sanktionsscan:** Bezeichnungspräfix (§ vs. Art.), statische Fassung (auch „Waffengesetz von 1972“ oder „vom <Datum>“, wenn das Jahr nicht dem Ausfertigungsjahr des Korpusgesetzes entspricht), Fremdlisten, Punktnummern in Anlagen (z. B. „§ 12.19“), Mehrdeutigkeit bei im Absatz genannten Fremdgesetzen, verneinte Strafnormen („wird nicht … bestraft“), Einschübe wie „, auch in Verbindung mit Satz 2,“. `KetteKlauselFehlt` hat Konfidenz „niedrig“ und entfällt, wenn ein Geschwisteranker oder eine Schlussklausel die Rückverweisung trägt.
- **Rückverweisungsanker nur mit Sanktionsbezug:** Ein Verweis gilt nur dann als Anker einer Sanktionskette, wenn der Text die Sanktion an ihn bindet: „Ordnungswidrig/Straftat im Sinne des …“ (auch „… oder im Sinne des …“), „Nach § … wird bestraft“ oder ein externer Verweis im einleitenden Satz vor „handelt, wer“. Definitorische Verweise („als Geschäftsleiter im Sinne des § 1 Absatz 2 des KWG“) und Verweise aus anderen Sätzen des Absatzes („Die §§ 55, 56 Abs. 1 des VAG sind nicht anzuwenden.“) bilden keine Kette.
- **Zertifikatsauswahl:** höchstens 40 Scan-Zertifikate (`--max-certs`), Referenzfälle zuerst, dann nach Konfidenz.

## Grenzen
- Die Pfadanzeige im Bericht ist kosmetisch (z. B. „Abs. 1 Satz 2 Nr. 3“). Satzebene wird nicht verifiziert.
- Befunde in historischen Texten (EinigVtr, DMBilG) sind formal korrekt, praktisch aber gegenstandslos.
- `KetteKlauselFehlt` beruht überwiegend auf alten Katalogformen (z. B. AMG §§ 95/96) und ist ein formaler Hinweis, kein Rechtsfehler.
