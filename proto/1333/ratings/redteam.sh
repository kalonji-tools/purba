#!/usr/bin/env bash
# Fresh probes of the raters' load-bearing claims, on copies of benchmark/.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
K="$(cd "$(dirname "$0")/../benchmark" && pwd)"
W="$(mktemp -d)"
run() {
  echo "\$ $*"
  "$@" 2>&1 | grep -v '^tests/.* passed$' | grep -v '^    ⚠' | tail -n 8
  echo "exit ${PIPESTATUS[0]}"
  echo
}
fresh() { # $1 = the version; leaves a copy with slow registered on test_progressive_format
  rm -rf "$W/$1"
  cp -r "$K/$1" "$W/$1"
  cd "$W/$1" || exit 1
}
P=tests/test_add_option_format.py

echo "## 1. purba: a misspelled tag, run by the registered one (raters 3)"
fresh purba
printf 'slow = "takes over a second"\n' >>pyproject.toml
sed -i 's/^def test_progressive_format/@purba.tag("slwo")\ndef test_progressive_format/' "$P"
grep -q '^import purba' "$P" || sed -i '1i import purba' "$P"
run "$E/.venv/bin/purba" 'tag(slow)'
run "$E/.venv/bin/purba" tests

echo "## 2. purba: a tag with no import purba, run by the tag (raters 1, 2)"
fresh purba
printf 'slow = "takes over a second"\n' >>pyproject.toml
sed -i 's/^def test_progressive_format/@purba.tag("slow")\ndef test_progressive_format/' "$P"
grep -n '^import purba' "$P"
run "$E/.venv/bin/purba" 'tag(slow)'
run "$E/.venv/bin/purba" tests

echo "## 3. purba: a raised case's exit code (rater 1)"
fresh purba
printf 'def test_raises():\n    raise ValueError("x")\n    assert 1 == 1\n' >tests/test_raise.py
run "$E/.venv/bin/purba" tests/test_raise.py

echo "## 4. purba: a meaning of spaces (raters 1, 2, 3)"
fresh purba
printf 'slow = "   "\n' >>pyproject.toml
run "$E/.venv/bin/purba" tests

echo "## 5. oxitest: a misspelled mark, run by the registered one (raters 1, 3)"
fresh oxitest
sed -i 's/markers = \["smoke: a quick check of an internal"\]/markers = ["smoke: a quick check of an internal", "slow: takes over a second"]/' pyproject.toml
sed -i 's/^def test_progressive_format/@oxi.mark.slwo\ndef test_progressive_format/' "$P"
run "$E/.venv/bin/oxitest" --color=never -E 'mark(slow)'

echo "## 6. oxitest: a meaning of spaces after the colon (raters 1, 2, 3)"
fresh oxitest
sed -i 's/markers = \["smoke: a quick check of an internal"\]/markers = ["smoke: a quick check of an internal", "slow:   "]/' pyproject.toml
run "$E/.venv/bin/oxitest" --color=never
cd / && rm -rf "$W"
