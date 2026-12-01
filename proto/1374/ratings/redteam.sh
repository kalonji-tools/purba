#!/usr/bin/env bash
# Probe, on a fresh copy of the purba port, each claim of the raters that
# decided a score of criterion 8 or 9, after the raters ran.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
V="$E/.venv/bin"
K="$(cd "$(dirname "$0")/../benchmark/purba" && pwd)"
D="$E/redteam"
rm -rf "$D"
mkdir -p "$D"

fresh() { # $1 = the claim; prints the copy's folder, with the test defined twice
  local C="$D/$1"
  mkdir -p "$C"
  (cd "$K" && tar --exclude=__pycache__ --exclude=CHECKERS.txt.gz -cf - .) | (cd "$C" && tar -xf -)
  echo "$C"
}

twice() { # $1 = the file; appends a copy of its one test, from the first line above its def
  local F="$1"
  {
    printf '\n\n'
    awk '/^(@|# purba:)/ { on = 1 } on' "$F"
  } >"$F.copy"
  cat "$F.copy" >>"$F"
  rm "$F.copy"
}

run() { # $1 = the folder, then the command
  local C="$1"
  shift
  printf '\n$ %s\n' "${*//$E/<eval>}"
  (cd "$C" && env "$@" 2>&1 | grep -v ' passed$\|^    \|^      ')
  printf '[exit %s]\n' "${PIPESTATUS[0]}"
}

echo "== 8. rename the copy alone: the run passes (raters 1, 2, 3)"
C="$(fresh rename)"
F="$C/tests/test_internals.py"
twice "$F"
sed -i '34s/def test_YMD_could_be_day/def test_YMD_could_be_day_again/' "$F"
run "$C" "$V/purba" tests

echo
echo "== 8. rename the copy and delete line 33, as wording 1 reads: a new error (raters 2, 3)"
C="$(fresh delete)"
F="$C/tests/test_internals.py"
twice "$F"
sed -i '34s/def test_YMD_could_be_day/def test_YMD_could_be_day_again/' "$F"
sed -i '33d' "$F"
run "$C" "$V/purba" tests

echo
echo "== 8. the tag line of a test defined twice: \"stands twice\" (raters 1, 2, 3)"
C="$(fresh tag)"
twice "$C/tests/test_internals.py"
grep -n 'purba: tag\|^def ' "$C/tests/test_internals.py"
run "$C" PURBA_WORDS=2 "$V/purba" tests

echo
echo "== 9. delete the test's own suppression, as wording 2 offers: the run passes (rater 1)"
C="$(fresh own)"
F="$C/tests/test_internals.py"
module="$(grep -m1 '^# purba: suppress\[' "$F" | sed 's/suppress\[/suppress-module[/')"
sed -i '/^# purba: suppress\[/d' "$F"
sed -i "1i\\
${module}" "$F"
head -6 "$F"
run "$C" "$V/purba" tests
