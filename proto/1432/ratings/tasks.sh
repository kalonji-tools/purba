#!/usr/bin/env bash
# Probe criterion 8 on a copy of each version under benchmark/, before the
# raters run: two new tests whose expected value is a name, one bound by the
# module to a literal, one bound by the test to what it computes.
# Each run shows its last lines and its exit code.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
V="$E/.venv/bin"
K="$(cd "$(dirname "$0")/../benchmark" && pwd)"
D="$E/probe-tasks"
rm -rf "$D"
mkdir -p "$D"

fresh() { # $1 = the version; prints the copy's folder
  local C="$D/$1"
  mkdir -p "$C"
  (cd "$K/$1" && tar --exclude=__pycache__ --exclude=CHECKERS.txt.gz -cf - .) | (cd "$C" && tar -xf -)
  echo "$C"
}

run() { # $1 = the folder, then the command
  local C="$1"
  shift
  local out code
  printf '\n$ %s\n' "${*//$E/<eval>}"
  out="$(cd "$C" && env "$@" 2>&1)"
  code=$?
  # Each line that names an error, a fault or a new test, then the last two lines.
  printf '%s\n' "$out" | awk -v n="$(printf '%s\n' "$out" | wc -l)" '/error|Error|_name|EXPECTED|expected/ || NR > n - 2'
  printf '[exit %s]\n' "$code"
}

named() { # $1 = the folder, $2 = the two tests; binds EXPECTED above them, after a `from __future__` line
  local T
  T="$(printf 'EXPECTED = "a\\n"\n\n\n%s' "$2")"
  printf '\n\n%s\n' "$T" >>"$1/tests/test_add_option_format.py"
  printf '%s\n' "$T"
}

echo "== 8. an expected value that is a name"
C="$(fresh pytest)"
named "$C" "$(
  cat <<'PY'
def test_module_name(writer):
    logger.add(writer, format="{message}")
    logger.debug("a")
    assert writer.read() == EXPECTED


def test_local_name(writer):
    expected = "".join(["a", "\n"])
    logger.add(writer, format="{message}")
    logger.debug("a")
    assert writer.read() == expected
PY
)"
run "$C" "$V/pytest" -p no:cacheprovider
C="$(fresh oxitest)"
named "$C" "$(
  cat <<'PY'
def test_module_name() -> None:
    writer = Writer()
    logger.add(writer, format="{message}")
    logger.debug("a")
    assert writer.read() == EXPECTED


def test_local_name() -> None:
    expected = "".join(["a", "\n"])
    writer = Writer()
    logger.add(writer, format="{message}")
    logger.debug("a")
    assert writer.read() == expected
PY
)"
run "$C" "$V/oxitest" --color=never
C="$(fresh purba)"
named "$C" "$(
  cat <<'PY'
def test_module_name():
    assert format_output("a", "{message}") == EXPECTED


def test_local_name():
    expected = "".join(["a", "\n"])
    assert format_output("a", "{message}") == expected
PY
)"
for words in 1 2; do
  run "$C" PURBA_WORDS="$words" "$V/purba" tests
done
