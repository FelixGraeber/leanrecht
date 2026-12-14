#!/usr/bin/env bash
# Audit of every Lean file under LeanRecht/ (Kernel, Certs, Transfer, Gitter2026, Fristen,
# Muenchen with its certificates).
# Expects a finished `lake build`. Fails on sorry/admit/native_decide, custom axioms, kernel
# bypasses, any axiom beyond propext/Classical.choice/Quot.sound, or a Lean file under
# LeanRecht/ that LeanRecht.lean does not import (and the kernel check would therefore miss).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[audit] Quelltext unter LeanRecht/ auf verbotene Konstrukte prüfen ..."
fail=0
if grep -rnE '\b(sorry|admit|native_decide)\b' LeanRecht/; then
  echo "[audit] FAIL: sorry, admit oder native_decide gefunden."
  fail=1
fi
if grep -rnE '^\s*(private |protected |noncomputable )*(axiom|opaque)\b' LeanRecht/; then
  echo "[audit] FAIL: eigene axiom- oder opaque-Deklaration gefunden."
  fail=1
fi
if grep -rnE 'skipKernelTC|implemented_by|@\[extern|\bunsafe\b' LeanRecht/; then
  echo "[audit] FAIL: Kernel-Umgehung (skipKernelTC, implemented_by, extern, unsafe) gefunden."
  fail=1
fi
[ "$fail" -eq 0 ] || exit 1

files=$(find LeanRecht -name '*.lean' | wc -l | tr -d ' ')
echo "[audit] Kernel nach den Achsen jedes Satzes fragen ($files Dateien, scripts/Audit.lean) ..."
start=$(date +%s)
if ! OUT="$(lake env lean scripts/Audit.lean 2>&1)"; then
  printf '%s\n' "$OUT" | tail -40
  echo "[audit] FAIL: Achsenprüfung fehlgeschlagen."
  exit 1
fi
printf '%s\n' "$OUT" | grep -E '^\s+LeanRecht\.' | grep -vE 'LeanRecht\.(Muenchen\.)?Certs\.' || true
certs=$(printf '%s\n' "$OUT" | grep -cE '^\s+LeanRecht\.Certs\.' || true)
echo "  LeanRecht.Certs.*: $certs Zertifikatsmodule"
mcerts=$(printf '%s\n' "$OUT" | grep -cE '^\s+LeanRecht\.Muenchen\.Certs\.' || true)
echo "  LeanRecht.Muenchen.Certs.*: $mcerts Zertifikatsmodule"

modules="$(printf '%s\n' "$OUT" | sed -n 's/^AUDIT MODULE //p' | tr -d ' ' | tr ',' '\n')"
missing=0
while IFS= read -r f; do
  m="${f%.lean}"
  m="${m//\//.}"
  if ! printf '%s\n' "$modules" | grep -qxF "$m"; then
    echo "[audit] FAIL: $f ist nicht in LeanRecht.lean importiert und bliebe ungeprüft."
    missing=1
  fi
done < <(find LeanRecht -name '*.lean' | sort)
[ "$missing" -eq 0 ] || exit 1

pass="$(printf '%s\n' "$OUT" | grep -E '^AUDIT PASS ' || true)"
if [ -z "$pass" ]; then
  printf '%s\n' "$OUT" | tail -20
  echo "[audit] FAIL: keine AUDIT-PASS-Zeile."
  exit 1
fi
wert() { printf '%s\n' "$pass" | sed -nE "s/.* $1=([0-9]+).*/\1/p"; }
echo "[audit] PASS: 0 sorry, 0 admit, 0 native_decide, 0 eigene Achsen; alle $files Dateien importiert."
echo "[audit]       $(wert quelltext) Sätze aus dem Quelltext in $(wert module) Modulen: $(wert ohne_achsen) ganz ohne Achsen, $(wert standardachsen) nur auf propext/Classical.choice/Quot.sound."
echo "[audit]       Zusätzlich geprüft: $(wert erzeugt) automatisch erzeugte Sätze und $(wert hilfssaetze) interne Hilfssätze ($(( $(date +%s) - start )) s; Liste: .lake/audit/achsen.tsv)."
