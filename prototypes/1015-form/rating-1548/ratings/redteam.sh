#!/usr/bin/env bash
# Probe the claims that the raters share, with a fresh run of each seed in each form.
# $1 = a python with flask and loguru. Writes what it found to stdout.
set -euo pipefail
H="$(cd "$(dirname "$0")" && pwd)"
echo "== the text of an AttributeError, alone and as the traceback prints it"
"$1" - <<'PY'
import traceback
class Flask:
    def test_client(self): ...
try:
    Flask().test_clint()
except AttributeError as e:
    print("str      :", f"{type(e).__name__}: {e}")
    print("traceback:", traceback.format_exception_only(e)[-1].strip())
PY
out="$(mktemp)"
"$1" "${H}/seed.py" "$1" >"${out}"
echo "== in each run: the lines 'random was seeded', and the count line"
awk '/^== seed/ { if (h) print h " | random lines: " n " | " c; h = $0; n = 0; c = "" }
  /random was seeded/ { n++ }
  /^══/ { c = $0 }
  END { print h " | random lines: " n " | " c }' "${out}" | sed -E 's/ · seed [0-9]+.*//'
rm -f "${out}"
