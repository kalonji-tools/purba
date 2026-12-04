#!/usr/bin/env bash
# Probe the raters' load-bearing claims after the rating, each on a fresh copy
# of benchmark/purba. Each run shows its output and its exit code.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
V="$E/.venv/bin"
K="$(cd "$(dirname "$0")/../benchmark" && pwd)"
D="$E/redteam"
rm -rf "$D"
mkdir -p "$D"

fresh() { # $1 = the name of the copy; prints its folder
  local C="$D/$1"
  mkdir -p "$C"
  (cd "$K/purba" && tar --exclude=__pycache__ -cf - .) | (cd "$C" && tar -xf -)
  echo "$C"
}

run() { # $1 = the folder, then the command
  local C="$1"
  shift
  printf '\n$ %s\n' "${*//$E/<eval>}"
  (cd "$C" && env "$@" 2>&1)
  printf '[exit %s]\n' "$?"
}

echo "== 1. wording 2, then line 1 deleted as the line reads (raters 1 and 2)"
C="$(fresh one)"
printf '%s\n' '# purba: suppress-module[assert-before-expectation] each test checks states in turn' 'import os' >"$C/tests/test_wrapped.py"
run "$C" PURBA_WORDS=2 "$V/purba" tests/test_wrapped.py
sed -i '1d' "$C/tests/test_wrapped.py"
run "$C" PURBA_WORDS=2 "$V/purba" tests

echo
echo "== 2. wording 1 is also the line of a module whose test does not break the check (rater 3)"
C="$(fresh two)"
printf '%s\n' '# purba: suppress-module[assert-before-expectation] each test checks states in turn' '' '' 'def test_one():' '    value = 1' '    assert value == 1' >"$C/tests/test_wrapped.py"
for words in 1 2; do
  run "$C" PURBA_WORDS="$words" "$V/purba" tests/test_wrapped.py
done

echo
echo "== 3. a name bound to a literal as the expected value (the porter, raters 2 and 3)"
C="$(fresh three)"
printf '%s\n' 'EXPECTED = "a"' '' '' 'def test_module_name():' '    value = "a"' '    assert value == EXPECTED' '' '' 'def test_local_name():' '    value = "a"' '    expected = "a"' '    assert value == expected' >"$C/tests/test_named.py"
run "$C" "$V/purba" tests/test_named.py

echo
echo "== 4. a project error of a file prints no rerun line (rater 3)"
C="$(fresh four)"
printf '%s\n' '# purba: suppress-module[assert-before-expectation] each test checks states in turn' 'import os' >"$C/tests/test_wrapped.py"
run "$C" PURBA_WORDS=2 "$V/purba" tests
