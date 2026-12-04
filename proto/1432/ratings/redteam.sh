#!/usr/bin/env bash
# Probe the raters' claims about purba after the round, on a copy of the port.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
V="$E/.venv/bin"
K="$(cd "$(dirname "$0")/../benchmark" && pwd)"
D="$E/probe-redteam"
rm -rf "$D"
mkdir -p "$D"

fresh() { # $1 = the name of the copy; prints its folder
  local C="$D/$1"
  mkdir -p "$C"
  (cd "$K/purba" && tar --exclude=__pycache__ --exclude=CHECKERS.txt.gz -cf - .) | (cd "$C" && tar -xf -)
  echo "$C"
}

run() { # $1 = the folder, then the command; the lines of a fault, the last two lines, the exit code
  local C="$1"
  shift
  local out code
  printf '\n$ %s\n' "${*//$E/<eval>}"
  out="$(cd "$C" && env "$@" 2>&1)"
  code=$?
  printf '%s\n' "$out" | awk -v n="$(printf '%s\n' "$out" | wc -l)" '/error|Error|⚠|EXPECTED|expected/ || NR > n - 2'
  printf '[exit %s]\n' "$code"
}

append() { # $1 = the folder, $2 = the text to append to the loguru file
  printf '\n\n%s\n' "$2" >>"$1/tests/test_add_option_format.py"
  printf '%s\n' "$2"
}

echo "== 1. fixed from the line alone: the literal in place of the name, the names left behind"
C="$(fresh inlined)"
append "$C" "$(
  cat <<'PY'
EXPECTED = "a\n"


def test_module_name():
    assert format_output("a", "{message}") == "a\n"


def test_local_name():
    expected = "".join(["a", "\n"])
    assert format_output("a", "{message}") == "a\n"
PY
)"
for words in 1 2; do
  run "$C" PURBA_WORDS="$words" "$V/purba" tests
done

echo
echo "== 2. a registered tag that no test carries"
C="$(fresh untagged)"
rm "$C"/tests/test_*.py
printf '%s\n' 'def test_one():' '    assert 1 + 1 == 2' >"$C/tests/test_one.py"
grep -n -A2 'tags' "$C/pyproject.toml"
run "$C" "$V/purba" tests

echo
echo "== 3. the port's notes against the rules"
cd "$K/.." || exit 1
grep -n 'name bound to a literal' benchmark/purba/NOTES.md rules/TESTS.md
grep -c 'computes MARKUP_ERROR' benchmark/purba/NOTES.md
