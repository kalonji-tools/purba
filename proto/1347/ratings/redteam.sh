#!/usr/bin/env bash
# Probe each claim of the raters that decides a score, on fresh copies of the two
# ports of purba and the wheel of this branch, after the raters ran.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
K="$(cd "$(dirname "$0")/../benchmark" && pwd)"
P="$E/.venv/bin/purba"
T=tests/test_internals.py
A=tests/test_add_option_format.py
run() {
  echo "\$ purba $*"
  "$P" "$@" 2>&1 | grep -v -E '^ +⚠|^ +reason:' | tail -n 8
  echo "exit ${PIPESTATUS[0]}"
  echo
}
fresh() { # $1 = the version; enters a git copy of it
  local C="$E/redteam/$1"
  rm -rf "$C"
  mkdir -p "$C"
  (cd "$K/$1" && tar --exclude=__pycache__ --exclude=CHECKERS.txt.gz -cf - .) | (cd "$C" && tar -xf -)
  git -C "$C" init --quiet
  cd "$C" || exit 1
}

echo "== the comment: a misspelled prefix drops the tag in silence"
fresh purba-comment
sed -i '0,/^# purba: tag\[smoke\]$/s//# pruba: tag[smoke]/' "$T"
run tests
run 'tag(smoke)'

echo "== the comment: a blank line between the tag and the def"
fresh purba-comment
sed -i '0,/^# purba: tag\[smoke\]$/s//# purba: tag[smoke]\n/' "$T"
run tests

echo "== the comment: a malformed purba comment, under a run by the tag"
fresh purba-comment
sed -i '0,/^# purba: tag\[smoke\]$/s//# purba: tga[smoke]/' "$T"
run 'tag(smoke)'

echo "== the decorator: a tag in a file of 20 tests whose import is gone"
fresh purba-decorator
sed -i '0,/^def test_progressive_format/s//@purba.tag("smoke")\ndef test_progressive_format/' "$A"
grep -n '^import purba$' "$A" || echo "($A does not import purba)"
run tests
run 'tag(smoke)'

echo "== the wheel reads both forms: a comment in the port of the decorator"
fresh purba-decorator
sed -i '0,/^def test_progressive_format/s//# purba: tag[smoke]\ndef test_progressive_format/' "$A"
run 'tag(smoke)'

echo "== a new tag before the table holds it, in each form"
fresh purba-comment
sed -i '0,/^# purba: tag\[smoke\]$/s//# purba: tag[slow]/' "$T"
run tests
run 'tag(slow)'
