#!/usr/bin/env bash
# Probe the raters' load-bearing claims on fresh copies of benchmark/: each
# purba build, then pytest and oxitest. Each claim is tagged C1..C11 in its
# header. $1 = the eval folder, which holds venv-a, venv-b and venv-c.
set -uo pipefail
E="$1"
K="$(cd "$(dirname "$0")/../benchmark" && pwd)"
T="$E/redteam"
COPY='tests/test_add_option_format copy.py'
MAIN='tests/test_add_option_format.py'
seed() { # $1 = a file: the expected value of the first case of test_format fails
  sed -i 's#"Message: a\\n"#"Message: X\\n"#' "$1"
}
unseed() {
  sed -i 's#"Message: X\\n"#"Message: a\\n"#' "$1"
}
run() { # $1 = the header; the rest = the command, run in the current folder
  echo "--- $1"
  shift
  "$@" 2>&1 | grep -vE '::.* passed$'
  echo "exit ${PIPESTATUS[0]}"
}
for v in a b c; do
  P="$T/$v"
  rm -rf "$P"
  mkdir -p "$P"
  (cd "$K/purba" && tar --exclude=CHECKERS.txt.gz -cf - .) | (cd "$P" && tar -xf -)
  B="$E/venv-$v/bin/purba"
  echo "===== build $v"
  cd "$P" || exit 1
  run "C1 the line, the copy does not run, all pass: purba" "$B"
  seed "$MAIN"
  seed "$COPY"
  run "C2 a seed in each file; only the main file's runs: purba" "$B"
  run "C3 the rerun says nothing of the copy: purba @.purba/failed.q" "$B" @.purba/failed.q
  run "C11 an id that names a test, under & !tests" "$B" '@.purba/failed.q & !tests'
  unseed "$MAIN"
  run "C4 main fixed, the copy still fails: purba @.purba/failed.q" "$B" @.purba/failed.q
  run "C5 a query that does not reach the copy: purba 'name(message_field)'" "$B" 'name(message_field)'
  run "C6 the copy named in a query" "$B" "$COPY::test_format_message_field"
  mv "$COPY" tests/test_add_option_format_copy.py
  run "C7 renamed: purba" "$B"
  run "C7 renamed: purba @.purba/failed.q" "$B" @.purba/failed.q
  mv tests/test_add_option_format_copy.py "$COPY"
  run "C8 renamed back, the file is stale: purba @.purba/failed.q" "$B" @.purba/failed.q
  echo "--- C9 purba | head -1"
  "$B" | head -1
  echo "exit ${PIPESTATUS[0]}"
done
P="$T/pytest"
rm -rf "$P"
mkdir -p "$P"
(cd "$K/pytest" && tar --exclude=CHECKERS.txt.gz -cf - .) | (cd "$P" && tar -xf -)
cd "$P" || exit 1
seed "$MAIN"
seed "$COPY"
echo "===== pytest"
run "C10 pytest -q" "$E/venv-a/bin/pytest" -q
run "C10 pytest -q --lf" "$E/venv-a/bin/pytest" -q --lf
run "C10 the id unquoted" "$E/venv-a/bin/pytest" -q tests/test_add_option_format copy.py::test_format
P="$T/oxitest"
rm -rf "$P"
mkdir -p "$P"
(cd "$K/oxitest" && tar --exclude=CHECKERS.txt.gz -cf - .) | (cd "$P" && tar -xf -)
cd "$P" || exit 1
seed "$MAIN"
seed "$COPY"
echo "===== oxitest"
run "C10 oxitest --color=never" "$E/venv-a/bin/oxitest" --color=never
run "C10 oxitest --color=never --lf" "$E/venv-a/bin/oxitest" --color=never --lf
echo "--- C10 --lf in oxitest --help, then in oxitest run --help"
"$E/venv-a/bin/oxitest" --help | grep -c -- '--lf'
"$E/venv-a/bin/oxitest" run --help | grep -c -- '--lf'
