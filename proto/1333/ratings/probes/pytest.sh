#!/usr/bin/env bash
# What pytest 9.2.0 and oxitest 4.0.0 print for the three tasks of criteria 8-10.
# $1 = the eval folder, $2 = proto/1333/benchmark
set -uo pipefail
E="$1"
K="$2"
W="$(mktemp -d)"
cp -r "$K/pytest" "$W/pytest"
cp -r "$K/oxitest" "$W/oxitest"
run() {
  echo "\$ $*"
  "$@" 2>&1 | tail -n "${TAIL:-6}"
  echo "exit ${PIPESTATUS[0]}"
  echo
}
cd "$W/pytest" || exit 1
sed -i 's/markers = \["smoke"\]/markers = ["smoke", "slow: takes over a second"]/' pyproject.toml
sed -i 's/^def test_progressive_format/@pytest.mark.slow\ndef test_progressive_format/' tests/test_add_option_format.py
echo "## pytest: registered"
run "$E/.venv/bin/pytest" -p no:cacheprovider -q -m slow
sed -i 's/mark.slow$/mark.slwo/' tests/test_add_option_format.py
echo "## pytest: misspelled on the test"
TAIL=12 run "$E/.venv/bin/pytest" -p no:cacheprovider -q
sed -i 's/mark.slwo$/mark.slow/' tests/test_add_option_format.py
sed -i 's/"slow: takes over a second"/"slow"/' pyproject.toml
echo "## pytest: no meaning"
run "$E/.venv/bin/pytest" -p no:cacheprovider -q
cd "$W/oxitest" || exit 1
grep -n 'markers' pyproject.toml
sed -i 's/markers = \["smoke: a quick check of an internal"\]/markers = ["smoke: a quick check of an internal", "slow: takes over a second"]/' pyproject.toml
grep -n '^def test_progressive_format\|^import\|^from' tests/test_add_option_format.py | head
