#!/usr/bin/env bash
# Probe builds A, B and C on one small project: the run, the rerun from
# tests/, and the rerun from the root once the import that blocks is gone.
# $1 = the eval folder, which holds venv-a, venv-b and venv-c.
set -uo pipefail
E="$1"
for v in a b c; do
  P="$E/probe/$v"
  rm -rf "$P"
  mkdir -p "$P/tests"
  printf '[project]\nname = "p"\nversion = "0"\n\n[tool.purba]\n' >"$P/pyproject.toml"
  printf 'def test_add():\n    assert 1 + 1 == 2\n\n\ndef test_sub():\n    assert 2 - 1 == 2\n\n\ndef test_key():\n    assert {}["k"] == 1\n' >"$P/tests/test_a.py"
  printf 'import no_such_module\n\n\ndef test_one():\n    assert 1 == 1\n\n\ndef test_two():\n    assert 2 == 2\n' >"$P/tests/test_b.py"
  echo "===== build $v: purba"
  (
    cd "$P" && "$E/venv-$v/bin/purba" 2>&1
    echo "exit $?"
  )
  echo "--- cat .purba/failed.q"
  cat "$P/.purba/failed.q"
  echo "--- from tests/: purba @.purba/failed.q"
  (
    cd "$P/tests" && "$E/venv-$v/bin/purba" @.purba/failed.q 2>&1
    echo "exit $?"
  )
  sed -i '1d' "$P/tests/test_b.py"
  echo "--- import removed; from the root: purba @.purba/failed.q"
  (
    cd "$P" && "$E/venv-$v/bin/purba" @.purba/failed.q 2>&1
    echo "exit $?"
  )
done
