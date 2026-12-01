#!/usr/bin/env bash
# Probe criteria 8 and 9 on a copy of each version under benchmark/, before the
# raters run: a test defined twice, and a file-wide form of what one test
# already carries. Each run shows its last lines and its exit code.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
V="$E/.venv/bin"
K="$(cd "$(dirname "$0")/../../benchmark" && pwd)"
D="$E/probe-tasks"
rm -rf "$D"
mkdir -p "$D"

fresh() { # $1 = the version, $2 = the task; prints the copy's folder
  local C="$D/$1-$2"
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
  printf '%s\n' "$out" | awk -v n="$(printf '%s\n' "$out" | wc -l)" '/error|Error|suppress|warn|Warning/ || NR > n - 2'
  printf '[exit %s]\n' "$code"
}

twice() { # $1 = the file; appends a copy of its one test, from the first line above its def
  local F="$1"
  {
    printf '\n\n'
    awk '/^(@|# purba:)/ { on = 1 } on' "$F"
  } >>"$F.copy"
  cat "$F.copy" >>"$F"
  rm "$F.copy"
  grep -n '^def \|^@\|^# purba:' "$F"
}

above_imports() { # $1 = the file, $2 = the line; puts the line after the last import
  local F="$1" L="$2" at
  at="$(grep -n '^\(import\|from\) ' "$F" | tail -1 | cut -d: -f1)"
  sed -i "${at}a\\
${L}" "$F"
}

echo "== 8. a test defined twice"
C="$(fresh pytest 8)"
twice "$C/tests/test_internals.py"
run "$C" "$V/pytest" -p no:cacheprovider
C="$(fresh oxitest 8)"
twice "$C/tests/test_internals.py"
run "$C" "$V/oxitest" --color=never
C="$(fresh purba 8)"
twice "$C/tests/test_internals.py"
for words in 1 2; do
  run "$C" PURBA_WORDS="$words" "$V/purba" tests
done

echo
echo "== 9. a file-wide form of what one test already carries"
C="$(fresh pytest 9)"
above_imports "$C/tests/test_internals.py" 'pytestmark = pytest.mark.smoke'
run "$C" "$V/pytest" -p no:cacheprovider
C="$(fresh oxitest 9)"
above_imports "$C/tests/test_internals.py" 'pytestmark = oxi.mark.smoke'
run "$C" "$V/oxitest" --color=never
C="$(fresh purba 9)"
# The first suppression above the test, as the file's suppression of the same check.
module="$(grep -m1 '^# purba: suppress\[' "$C/tests/test_internals.py" | sed 's/suppress\[/suppress-module[/')"
sed -i "1i\\
${module}" "$C/tests/test_internals.py"
head -3 "$C/tests/test_internals.py"
for words in 1 2; do
  run "$C" PURBA_WORDS="$words" "$V/purba" tests
done
