#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[audit] Checking Lean sources under LeanRecht/ for forbidden constructs..."

if grep -rnE '\b(sorry|admit|native_decide)\b' LeanRecht/; then
  echo "[audit] FAIL: Found forbidden tactic/keyword (sorry, admit, or native_decide)."
  exit 1
fi

if grep -rnE '^\s*(axiom|opaque)\b' LeanRecht/; then
  echo "[audit] FAIL: Found custom axiom or opaque declaration."
  exit 1
fi

echo "[audit] Asking the Lean kernel which axioms every theorem depends on..."

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
PROBE="$TMP/AxiomProbe.lean"
echo "import LeanRecht" > "$PROBE"
count=0
for f in LeanRecht/Kernel.lean LeanRecht/Certs/*.lean; do
  [ -e "$f" ] || continue
  ns="$(grep -m1 -E '^namespace ' "$f" | awk '{print $2}')"
  while read -r name; do
    echo "#print axioms ${ns:+$ns.}$name" >> "$PROBE"
    count=$((count + 1))
  done < <(grep -E '^theorem ' "$f" | awk '{print $2}')
done

OUT="$(lake env lean "$PROBE" 2>&1)"
# Allowed: Lean's standard axioms only. Forbidden: sorryAx, Lean.ofReduceBool (native_decide),
# Lean.trustCompiler and anything declared in this project.
FLAT="$(printf '%s\n' "$OUT" | tr '\n' ' ')"
bad="$(printf '%s' "$FLAT" | { grep -oE 'depends on axioms: \[[^]]*\]' || true; } \
  | sed -E 's/depends on axioms: \[(.*)\]/\1/' | tr ',' '\n' | tr -d ' ' \
  | grep -vE '^(propext|Classical\.choice|Quot\.sound)$' || true)"
if printf '%s\n' "$OUT" | grep -qE '^.*error'; then
  printf '%s\n' "$OUT" | grep -E 'error' | head -5
  echo "[audit] FAIL: axiom probe did not compile."
  exit 1
fi
if [ -n "$bad" ]; then
  echo "[audit] FAIL: non-standard axioms used: $(echo "$bad" | sort -u | tr '\n' ' ')"
  exit 1
fi
clean="$(printf '%s' "$FLAT" | { grep -oE 'does not depend on any axioms' || true; } | wc -l | tr -d ' ')"
std="$(printf '%s' "$FLAT" | { grep -oE 'depends on axioms:' || true; } | wc -l | tr -d ' ')"
if [ $((clean + std)) -ne "$count" ]; then
  echo "[audit] FAIL: expected $count axiom reports, got $((clean + std))."
  exit 1
fi

echo "[audit] PASS: Zero sorry, zero admit, zero native_decide, zero custom axioms."
echo "[audit]       $count theorems: $clean axiom-free, $std only on Lean's standard axioms."
