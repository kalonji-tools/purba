#!/usr/bin/env bash
# Probe criteria 8 and 9 on a copy of each version under benchmark/, before the
# raters run: a misspelled prefix of the tag, and a registered tag that no test
# carries. Each run shows its last lines and its exit code.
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
  # Each line that names an error, then the last two lines.
  printf '%s\n' "$out" | awk -v n="$(printf '%s\n' "$out" | wc -l)" '/[Ee]rror/ || NR > n - 2'
  printf '[exit %s]\n' "$code"
}

echo "== 8. a misspelled prefix of the tag"
C="$(fresh pytest 8)"
sed -i 's/@pytest\.mark\.smoke/@pytset.mark.smoke/' "$C/tests/test_internals.py"
run "$C" "$V/pytest" -p no:cacheprovider
run "$C" "$V/pytest" -p no:cacheprovider -m smoke
C="$(fresh oxitest 8)"
sed -i 's/@oxi\.mark\.smoke/@oix.mark.smoke/' "$C/tests/test_internals.py"
run "$C" "$V/oxitest" --color=never
run "$C" "$V/oxitest" --color=never -E 'mark(smoke)'
C="$(fresh purba 8)"
# The port splits the test in four; the task misspells the first, above test_YMD_could_be_day.
sed -i '0,/# purba: tag\[smoke\]/s//# pruba: tag[smoke]/' "$C/tests/test_internals.py"
for words in 1 2; do
  run "$C" PURBA_WORDS="$words" "$V/purba" tests
  run "$C" PURBA_WORDS="$words" "$V/purba" 'tag(smoke)'
done

echo
echo "== 9. a registered tag that no test carries"
C="$(fresh pytest 9)"
sed -i '/@pytest\.mark\.smoke/d' "$C/tests/test_internals.py"
run "$C" "$V/pytest" -p no:cacheprovider
run "$C" "$V/pytest" -p no:cacheprovider tests/test_add_option_format.py
C="$(fresh oxitest 9)"
sed -i '/@oxi\.mark\.smoke/d' "$C/tests/test_internals.py"
run "$C" "$V/oxitest" --color=never
run "$C" "$V/oxitest" --color=never tests/test_add_option_format.py
C="$(fresh purba 9)"
sed -i '/# purba: tag\[smoke\]/d' "$C/tests/test_internals.py"
for words in 1 2; do
  run "$C" PURBA_WORDS="$words" "$V/purba" tests
  run "$C" PURBA_WORDS="$words" "$V/purba" tests/test_add_option_format.py
done
