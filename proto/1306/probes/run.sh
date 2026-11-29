#!/usr/bin/env bash
# Probe builds A, B and C, pytest and oxitest on one small project: a test
# file whose name holds a space fails one test, another file fails one; run,
# rerun from the line, rename the file out of the refusal, run, rerun.
# $1 = the eval folder, which holds venv-a, venv-b and venv-c.
set -uo pipefail
E="$1"
project() { # $1 = the folder, $2 = the runner's table
  rm -rf "$1"
  mkdir -p "$1/tests"
  printf '[project]\nname = "p"\nversion = "0"\n\n[%s]\n' "$2" >"$1/pyproject.toml"
  printf 'def test_add():\n    assert 1 + 1 == 2\n\n\ndef test_sub():\n    assert 2 - 1 == 2\n' >"$1/tests/test_ok.py"
  printf 'def test_mul():\n    assert 2 * 2 == 5\n' >"$1/tests/test_a b.py"
}
say() {
  echo "--- $*"
}
for v in a b c; do
  P="$E/probe/$v"
  project "$P" tool.purba
  echo "===== build $v"
  say purba
  (
    cd "$P" && "$E/venv-$v/bin/purba" 2>&1
    echo "exit $?"
  )
  say cat .purba/failed.q
  cat "$P/.purba/failed.q"
  echo
  say purba @.purba/failed.q
  (
    cd "$P" && "$E/venv-$v/bin/purba" @.purba/failed.q 2>&1
    echo "exit $?"
  )
  say "purba 'name(add)'"
  (
    cd "$P" && "$E/venv-$v/bin/purba" 'name(add)' 2>&1
    echo "exit $?"
  )
  say "mv 'tests/test_a b.py' 'tests/test_a(1),+@.py'; purba"
  mv "$P/tests/test_a b.py" "$P/tests/test_a(1),+@.py"
  (
    cd "$P" && "$E/venv-$v/bin/purba" 2>&1
    echo "exit $?"
  )
  say "mv 'tests/test_a(1),+@.py' tests/test_a_b.py; purba"
  mv "$P/tests/test_a(1),+@.py" "$P/tests/test_a_b.py"
  (
    cd "$P" && "$E/venv-$v/bin/purba" 2>&1
    echo "exit $?"
  )
  say purba @.purba/failed.q
  (
    cd "$P" && "$E/venv-$v/bin/purba" @.purba/failed.q 2>&1
    echo "exit $?"
  )
done
P="$E/probe/pytest"
project "$P" tool.pytest.ini_options
echo "===== pytest"
say pytest -q
(
  cd "$P" && "$E/venv-a/bin/pytest" -q 2>&1
  echo "exit $?"
)
say pytest -q --lf
(
  cd "$P" && "$E/venv-a/bin/pytest" -q --lf 2>&1
  echo "exit $?"
)
P="$E/probe/oxitest"
project "$P" tool.oxitest
echo "===== oxitest"
say oxitest --color=never
(
  cd "$P" && "$E/venv-a/bin/oxitest" --color=never 2>&1
  echo "exit $?"
)
say oxitest --color=never --lf
(
  cd "$P" && "$E/venv-a/bin/oxitest" --color=never --lf 2>&1
  echo "exit $?"
)
