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
- **BR-Drs. 692/26 (`fixtures/br_drs_692_26.json`):** nach Plan-B-Vorlage modelliert und **nicht** gegen die Original-Drucksache geprüft; der Text von GwG § 50a ist ein Platzhalter. Art. 10 und Art. 19 werden atomar angewendet; Art. 26 ist ereignisabhängig und damit `unentscheidbar`. Die Reihenfolge innerhalb des Batches ist nachweislich egal.
- **Präzisionswächter im Sanktionsscan:** Bezeichnungspräfix (§ vs. Art.), statische Fassung, Fremdlisten, Punktnummern in Anlagen (z. B. „§ 12.19“), Mehrdeutigkeit bei im Absatz genannten Fremdgesetzen, verneinte Strafnormen („wird nicht … bestraft“), Einschübe wie „, auch in Verbindung mit Satz 2,“. `KetteKlauselFehlt` hat Konfidenz „niedrig“ und entfällt, wenn ein Geschwisteranker oder eine Schlussklausel die Rückverweisung trägt.
- **Zertifikatsauswahl:** höchstens 40 Scan-Zertifikate (`--max-certs`), Referenzfälle zuerst, dann nach Konfidenz.

## Grenzen
- Die Pfadanzeige im Bericht ist kosmetisch (z. B. „Abs. 1 Satz 2 Nr. 3“). Satzebene wird nicht verifiziert.
- Befunde in historischen Texten (EinigVtr, DMBilG) sind formal korrekt, praktisch aber gegenstandslos.
- `KetteKlauselFehlt` beruht überwiegend auf alten Katalogformen (z. B. AMG §§ 95/96) und ist ein formaler Hinweis, kein Rechtsfehler.
