#!/usr/bin/env bash
# Check the claims of the raters that a score rests on, on the wheels of
# builds A and B. Usage: redteam.sh <venv-a> <venv-b> <empty dir>
set -u
VA=$1
VB=$2
D=$3
mkdir -p "$D"
run() { # $1 = label, then the command
  echo "### $1"
  shift
  "$@" >out.txt 2>err.txt
  code=$?
  sed 's/^/  stdout: /' out.txt | grep -vE '^  stdout: .* passed$'
  sed 's/^/  stderr: /' err.txt
  echo "  exit: $code"
  rm -f out.txt err.txt
}
project() { # $1 = folder; a project of one failing test, and a file of four tests that does not load
  mkdir -p "$1/tests/sysinfo"
  cd "$1" || exit 2
  printf '[project]\nname = "r"\nversion = "0"\n\n[tool.purba]\n' >pyproject.toml
  printf 'def test_fails():\n    assert 1 + 1 == 3\n' >tests/test_a.py
  printf 'import no_such_module\n\n\ndef test_1():\n    assert 1 == 1\n\n\ndef test_2():\n    assert 1 == 1\n\n\ndef test_3():\n    assert 1 == 1\n\n\ndef test_4():\n    assert 1 == 1\n' >tests/test_b.py
  printf 'def test_linux():\n    assert 1 == 1\n' >tests/sysinfo/test_linux.py
  printf 'def test_total():\n    assert "macos" == "linux"\n' >tests/sysinfo/test_osx.py
}

echo "## C1: B counts blocked cases in its rerun line (rater 1)"
project "$D/c1"
run "build B: purba" "$VB/bin/purba"

echo "## C2: a path(...) that matches no file leaves nothing out, so the macOS test runs (rater 2)"
project "$D/c2"
printf '\n[tool.purba.platform]\nlinux = "!path(tests/sysinfo/test_osz.py)"\n' >>pyproject.toml
run "build A: purba tests/sysinfo" "$VA/bin/purba" tests/sysinfo

echo "## C3: a broken macos key passes on Linux (raters 1 and 2)"
project "$D/c3"
printf '\n[tool.purba.platform]\nlinux = "!tests/sysinfo/test_osx.py"\nmacos = "!path(tests/sysinfo/test_linux.py"\n' >>pyproject.toml
run "build A: purba tests/sysinfo" "$VA/bin/purba" tests/sysinfo

echo "## C4: a platform path to a file that does not exist refuses the run (rater 2)"
project "$D/c4"
rm tests/sysinfo/test_osx.py
printf '\n[tool.purba.platform]\nlinux = "!tests/sysinfo/test_osx.py"\n' >>pyproject.toml
run "build A: purba tests/sysinfo" "$VA/bin/purba" tests/sysinfo

echo "## C8: a misspelled key of a system passes without a word, and the macOS test runs (rater 3)"
project "$D/c8"
printf '\n[tool.purba.platform]\nlinx = "!tests/sysinfo/test_osx.py"\n' >>pyproject.toml
run "build A: purba tests/sysinfo" "$VA/bin/purba" tests/sysinfo

echo "## C5: of two failures, pytest --lf drops the fixed case whose id holds the expected value (rater 1)"
mkdir -p "$D/c5/tests"
cd "$D/c5" || exit 2
printf '[project]\nname = "r"\nversion = "0"\n' >pyproject.toml
printf 'import pytest\n\n\n@pytest.mark.parametrize("value, expected", [(1, 2), (2, 9), (3, 8)])\ndef test_double(value, expected):\n    assert value * 2 == expected\n' >tests/test_p.py
run "pytest -q" "$VA/bin/pytest" -q
sed -i 's/(2, 9)/(2, 4)/' tests/test_p.py
run "pytest -v --lf, after the fix of [2-9]" "$VA/bin/pytest" -v --lf

echo "## C6: oxitest --help does not list --lf; oxitest run --help does (raters 1 and 2)"
run "oxitest --help | grep -c -- --lf" sh -c "\"$VA/bin/oxitest\" --help | grep -c -- '--lf'"
run "oxitest run --help | grep -c -- --lf" sh -c "\"$VA/bin/oxitest\" run --help | grep -c -- '--lf'"

echo "## C7: oxitest -vv prints a skip as s, with no name and no reason (raters 1 and 2)"
mkdir -p "$D/c7/tests"
cd "$D/c7" || exit 2
printf '[project]\nname = "r"\nversion = "0"\n' >pyproject.toml
printf 'import oxitest as oxi\n\n\ndef test_skipped() -> None:\n    oxi.skip("MACOS only")\n' >tests/test_s.py
run "oxitest -vv --color=never" "$VA/bin/oxitest" -vv --color=never
