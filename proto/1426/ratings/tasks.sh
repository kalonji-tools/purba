#!/usr/bin/env bash
# Probe criterion 8 on a copy of each version under benchmark/, before the
# raters run: a new file that holds a file-wide form, `import os`, and no test.
# Each run shows its last lines and its exit code.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
V="$E/.venv/bin"
K="$(cd "$(dirname "$0")/../benchmark" && pwd)"
D="$E/probe-tasks"
rm -rf "$D"
mkdir -p "$D"

fresh() { # $1 = the version; prints the copy's folder
  local C="$D/$1"
  mkdir -p "$C"
  (cd "$K/$1" && tar --exclude=__pycache__ --exclude=CHECKERS.txt.gz -cf - .) | (cd "$C" && tar -xf -)
  echo "$C"
}

run() { # $1 = the folder, then the command
  local C="$1"
  shift
  local out code
  printf '\n$ %s\n' "${*//$E/<eval>}"
  out="$(cd "$C" && env "$@" 2>&1)"
  code=$?
  # Each line that names an error, a fault or a suppression, then the last two lines.
  printf '%s\n' "$out" | awk -v n="$(printf '%s\n' "$out" | wc -l)" '/error|Error|suppress|warn|Warning|wrapped/ || NR > n - 2'
  printf '[exit %s]\n' "$code"
}

wrapped() { # $1 = the folder, $2 = the file-wide line; writes tests/test_wrapped.py
  printf '%s\n' "$2" 'import os' >"$1/tests/test_wrapped.py"
  cat "$1/tests/test_wrapped.py"
}

echo "== 8. a file-wide form in a file with no test"
C="$(fresh pytest)"
wrapped "$C" "$(printf '%s\n' 'import pytest' 'pytestmark = pytest.mark.smoke')"
run "$C" "$V/pytest" -p no:cacheprovider
C="$(fresh oxitest)"
wrapped "$C" "$(printf '%s\n' 'import oxitest as oxi' 'pytestmark = oxi.mark.smoke')"
run "$C" "$V/oxitest" --color=never
C="$(fresh purba)"
# The first suppression above the test, as the file's suppression of the same check.
wrapped "$C" "$(grep -m1 '^# purba: suppress\[' "$C/tests/test_internals.py" | sed 's/suppress\[/suppress-module[/')"
for words in 1 2; do
  run "$C" PURBA_WORDS="$words" "$V/purba" tests
done
