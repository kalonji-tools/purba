#!/usr/bin/env bash
# Probe each claim of the raters about purba that decides a score, on fresh
# copies of the two ports and the wheel of this branch, after the raters ran.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
K="$(cd "$(dirname "$0")/../benchmark" && pwd)"
P="$E/.venv/bin/purba"
A=tests/test_add_option_format.py
T=tests/test_parser.py
run() {
  echo "\$ purba $*"
  "$P" "$@" 2>&1 | grep -v -E ' passed$|^ +⚠|^ +reason:'
  echo "exit ${PIPESTATUS[0]}"
  echo
}
fresh() { # $1 = the version; enters a copy of it
  local C="$E/redteam/$1"
  rm -rf "$C"
  mkdir -p "$C"
  (cd "$K/$1" && tar --exclude=__pycache__ --exclude=CHECKERS.txt.gz -cf - .) | (cd "$C" && tar -xf -)
  cd "$C" || exit 1
}
mark() { # $1 = the line to put above `def test_progressive_format`
  sed -i "s|^def test_progressive_format|$1\ndef test_progressive_format|" "$A"
}

echo "== the decorator, with no import purba: each test of the file is blocked"
fresh purba-decorator
mark '@purba.known_failure("progressive format drops a character")'
run tests

echo "== the decorator, with import purba"
fresh purba-decorator
sed -i '0,/^from loguru import logger$/s//import purba\nfrom loguru import logger/' "$A"
mark '@purba.known_failure("progressive format drops a character")'
grep -n '^import purba\|known_failure' "$A"
run tests

echo "== the comment: one line, no import"
fresh purba-comment
mark '# purba: known_failure[progressive format drops a character]'
run tests

echo "== the comment, with a blank line before the def: each test of the file is blocked"
fresh purba-comment
sed -i 's|^def test_extraneous_numerical_content|\ndef test_extraneous_numerical_content|' "$T"
run tests

echo "== the comment, its prefix misspelled"
fresh purba-comment
sed -i 's|^# purba: known_failure|# pubra: known_failure|' "$T"
run tests
