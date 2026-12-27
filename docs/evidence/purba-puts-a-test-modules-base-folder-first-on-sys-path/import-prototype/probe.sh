#!/usr/bin/env bash
# Probe for "How does a test module import a module beside it, or the package it belongs to?"
# Builds each layout in its own folder, runs pytest, python -m pytest and purba from the
# project root, and prints the last lines of each.
set -u
V=/tmp/claude-637/venv312/bin
W=/tmp/claude-637/probe/work
rm -rf "$W" && mkdir -p "$W"

mk() { mkdir -p "$(dirname "$W/$1")" && cat >"$W/$1"; }

project() { mkdir -p "$W/$1" && printf '[tool.purba]\n' >"$W/$1/pyproject.toml"; }

# L1 a helper beside the test
project L1
mk L1/tests/helper.py <<<'VALUE = 1'
mk L1/tests/test_beside.py <<'EOF'
import helper


def test_reads_helper():
    assert helper.VALUE == 1
EOF

# L2 the code under test at the project root, not installed
project L2
mk L2/mylib.py <<<'VALUE = 2'
mk L2/tests/test_root.py <<'EOF'
import mylib


def test_reads_mylib():
    assert mylib.VALUE == 2
EOF

# L3 tests/ is a package, relative import
project L3
mk L3/tests/__init__.py </dev/null
mk L3/tests/helper.py <<<'VALUE = 3'
mk L3/tests/test_relative.py <<'EOF'
from . import helper


def test_reads_helper():
    assert helper.VALUE == 3
EOF

# L4 a src layout, not installed
project L4
mk L4/src/mylib/__init__.py <<<'VALUE = 4'
mk L4/tests/test_src.py <<'EOF'
import mylib


def test_reads_mylib():
    assert mylib.VALUE == 4
EOF

# L5 two folders that each hold helper.py; each test module puts its own folder first
project L5
mk L5/tests/a/helper.py <<<'VALUE = "a"'
mk L5/tests/b/helper.py <<<'VALUE = "b"'
for d in a b; do
  mk "L5/tests/$d/test_same_$d.py" <<EOF
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import helper


def test_reads_own_helper():
    assert helper.VALUE == "$d"
EOF
done

# L6 two test modules of one file name in two folders
project L6
for d in a b; do
  mk "L6/tests/$d/test_twin.py" <<EOF
def test_twin_$d():
    assert "$d" == "$d"
EOF
done

# L7 a multiprocessing target in the test module, under spawn and forkserver
project L7
mk L7/tests/test_mp.py <<'EOF'
import multiprocessing


def work(queue):
    queue.put(7)


def run_in(method):
    context = multiprocessing.get_context(method)
    queue = context.Queue()
    process = context.Process(target=work, args=(queue,))
    process.start()
    process.join(20)
    return process.exitcode, (queue.get(timeout=1) if process.exitcode == 0 else None)


def test_spawn():
    assert run_in("spawn") == (0, 7)


def test_forkserver():
    assert run_in("forkserver") == (0, 7)
EOF

# L8 a test patches a name in its own module by its dotted path, inside a package
project L8
mk L8/tests/__init__.py </dev/null
mk L8/tests/test_patch.py <<'EOF'
from unittest import mock

VALUE = 1


def read():
    return VALUE


def test_patch_by_dotted_name():
    with mock.patch("tests.test_patch.VALUE", 8):
        seen = read()
    assert seen == 8
EOF

run() {
  local label=$1
  shift
  echo "---- $label: $*"
  local out="$W/$L.$(echo "$label" | tr ' ' '_').out"
  (cd "$W/$L" && timeout 60 "$@" >"$out" 2>&1; echo "     exit=$?" >>"$out")
  tail -n "${TAILN:-6}" "$out"
}

for L in L1 L2 L3 L4 L5 L6 L7 L8; do
  echo "======== $L"
  TAILN=4 run pytest "$V/pytest" -q -p no:cacheprovider tests
  TAILN=4 run "python -m pytest" "$V/python" -m pytest -q -p no:cacheprovider tests
  TAILN=12 run purba "$V/purba"
done
