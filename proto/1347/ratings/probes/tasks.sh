#!/usr/bin/env bash
# Print what each version says for criteria 10, 11 and 12 of the prompt, on the
# versions of benchmark/ and the wheel of this branch, before the raters ran:
# the word of the tag misspelled, the form of the tag misspelled, and the word
# written as a number. Each edit changes each tag line of tests/test_internals.py.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
K="$(cd "$(dirname "$0")/../../benchmark" && pwd)"
T=tests/test_internals.py
run() {
  echo "\$ $*"
  "$@" 2>&1 | grep -v -E '^(platform|rootdir|configfile|cachedir|plugins)' | tail -n 25
  echo "exit ${PIPESTATUS[0]}"
  echo
}
fresh() { # $1 = the version; prints the copy's folder, a git project for purba
  local C="$E/probe-tasks/$1"
  rm -rf "$C"
  mkdir -p "$C"
  (cd "$K/$1" && tar --exclude=__pycache__ --exclude=CHECKERS.txt.gz -cf - .) | (cd "$C" && tar -xf -)
  git -C "$C" init --quiet
  echo "$C"
}
# The version, its runner, its tag line as a sed pattern, and the three edits
# of that line: the word misspelled, the form misspelled, the word as a number.
probe() {
  local v="$1" tag="$2" word="$3" form="$4" number="$5"
  shift 5
  echo "######## $v"
  echo "== the word misspelled"
  C="$(fresh "$v")"
  sed -i "s/$tag/$word/" "$C/$T"
  grep -n -F "$(printf '%s' "$word" | sed 's/\\//g')" "$C/$T" | head -1
  (cd "$C" && run "$@")
  echo "== the form misspelled"
  C="$(fresh "$v")"
  sed -i "s/$tag/$form/" "$C/$T"
  (cd "$C" && run "$@")
  echo "== ty on the tag as written, then with the word as a number"
  C="$(fresh "$v")"
  (cd "$C" && run ty check --python "$E/.venv/bin/python" "$T")
  if [ -n "$number" ]; then
    sed -i "s/$tag/$number/" "$C/$T"
    (cd "$C" && run ty check --python "$E/.venv/bin/python" "$T")
    (cd "$C" && run "$@")
  else
    echo "(no place for a number in this form)"
    echo
  fi
}
probe pytest '^@pytest\.mark\.smoke$' '@pytest.mark.smkoe' '@pytest.mrak.smoke' '' \
  "$E/.venv/bin/pytest" -p no:cacheprovider -q
probe oxitest '^@oxi\.mark\.smoke$' '@oxi.mark.smkoe' '@oxi.mrak.smoke' '' \
  "$E/.venv/bin/oxitest" --color=never
probe purba-decorator '^@purba\.tag("smoke")$' '@purba.tag("smkoe")' '@purba.tga("smoke")' \
  '@purba.tag(1)' "$E/.venv/bin/purba" tests
probe purba-comment '^# purba: tag\[smoke\]$' '# purba: tag[smkoe]' '# purba: tga[smoke]' \
  '# purba: tag[1]' "$E/.venv/bin/purba" tests
