#!/usr/bin/env bash
# What oxitest 4.0.0 prints for the three tasks of criteria 8-10.
# $1 = the eval folder, $2 = proto/1333/benchmark
set -uo pipefail
E="$1"
W="$(mktemp -d)"
cp -r "$2/oxitest" "$W/oxitest"
cd "$W/oxitest" || exit 1
run() {
  echo "\$ $*"
  "$@" 2>&1 | tail -n 8
  echo "exit ${PIPESTATUS[0]}"
  echo
}
sed -i 's/markers = \["smoke: a quick check of an internal"\]/markers = ["smoke: a quick check of an internal", "slow: takes over a second"]/' pyproject.toml
sed -i 's/^def test_progressive_format/@oxi.mark.slow\ndef test_progressive_format/' tests/test_add_option_format.py
echo "## oxitest: registered"
run "$E/.venv/bin/oxitest" --color=never -E 'mark(slow)'
sed -i 's/mark.slow$/mark.slwo/' tests/test_add_option_format.py
echo "## oxitest: misspelled on the test"
run "$E/.venv/bin/oxitest" --color=never
sed -i 's/mark.slwo$/mark.slow/' tests/test_add_option_format.py
sed -i 's/"slow: takes over a second"/"slow"/' pyproject.toml
echo "## oxitest: no meaning, as a bare name"
run "$E/.venv/bin/oxitest" --color=never
sed -i 's/"slow"\]/"slow:"]/' pyproject.toml
echo "## oxitest: no meaning, as an empty one"
run "$E/.venv/bin/oxitest" --color=never
cd / && rm -rf "$W"
