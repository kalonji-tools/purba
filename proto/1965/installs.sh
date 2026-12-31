#!/usr/bin/env bash
# installs.sh <wheel of purba>: one project whose code is on `pythonpath`, installed in six ways. A flat project also holds two conftest.py
set -uo pipefail
wheel=$(realpath "$1"); W=$(mktemp -d); trap 'rm -rf "${W}"' EXIT
one() { # name, backend, layout, pythonpath, editable flag
  local d=$W/$1 pkg; [ "$3" = src ] && pkg=src/shop || pkg=shop
  mkdir -p $d/$pkg $d/tests
  case $2 in
    hatchling) b='requires = ["hatchling"]
build-backend = "hatchling.build"';;
    setuptools) b='requires = ["setuptools"]
build-backend = "setuptools.build_meta"';;
  esac
  printf '[project]\nname = "shop"\nversion = "1"\n[build-system]\n%s\n[tool.setuptools]\n%s\n[tool.purba]\npythonpath = ["%s"]\n' "$b" "$([ "$3" = src ] && echo 'package-dir = {"" = "src"}
packages = ["shop"]' || echo 'packages = ["shop"]')" "$4" > $d/pyproject.toml
  [ "$3" = flat ] && touch $d/conftest.py $d/tests/conftest.py
  printf 'def value() -> int:\n    return 1\n' > $d/$pkg/__init__.py
  printf 'from shop import value\n\n\ndef test_one() -> None:\n    got = value()\n    assert got == 1\n' > $d/tests/test_a.py
  uv venv -q --python cpython-3.12.15-linux-x86_64-gnu $d/.venv
  uv pip install -q --no-index --python $d/.venv/bin/python "${wheel}"
  uv pip install -q --python $d/.venv/bin/python ${5:+$5} $d 2>&1 | tail -3
  { echo "== $1"; (cd $d && .venv/bin/purba 2>&1 | grep -v '^rerun'; command ls .venv/lib/python3.12/site-packages | grep -iE 'shop|editable' | tr '\n' ' '; echo); } > $W/$1.txt
}
one hatch-editable-src hatchling src src -e &
one setuptools-editable-src setuptools src src -e &
one setuptools-editable-flat setuptools flat . -e &
one hatch-copy-src hatchling src src "" &
one hatch-editable-flat hatchling flat . -e &
one hatch-copy-flat hatchling flat . "" &
wait; cat $W/*.txt
