#!/usr/bin/env bash
# support.sh <purba>: what a test that imports Python's own `test.support` gets beside a `test.py`.
set -euo pipefail
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
mkdir "${work}/tests"
cd "${work}"
echo '[tool.purba]' >pyproject.toml
echo 'x = 1' >tests/test.py
printf '%s\n' 'import test.support' '' '' 'def test_one() -> None:' '    got = 1' '    assert got == 1' >tests/test_a.py
"$1" || true
