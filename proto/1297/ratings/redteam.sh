#!/usr/bin/env bash
# Check the raters' load-bearing claims on criterion 8 with fresh probes.
# $1 = the eval folder, which holds venv-a, venv-b and venv-c.
set -uo pipefail
E="$1"
K="$(cd "$(dirname "$0")/../../1293/benchmark" && pwd)"
R="$E/redteam"
rm -rf "$R"
mkdir -p "$R"
seed() { # $1 = a copy of the purba port: two failures and an import that fails
  sed -i -e '50s/Message: a/Message: X/' -e '57s/Nope/Nopf/' "$1/tests/test_add_option_format.py"
  sed -i '1i import no_such_module' "$1/tests/sysinfo/test_linux.py"
}
heal() { # $1 = the copy: fix the first failure, and remove the import
  sed -i '50s/Message: X/Message: a/' "$1/tests/test_add_option_format.py"
  sed -i '1d' "$1/tests/sysinfo/test_linux.py"
}
tail2() { tail -n 2; }
for v in a b c; do
  for from in . tests; do
    P="$R/purba-$v-$from"
    cp -r "$K/purba" "$P"
    seed "$P"
    echo "===== build $v, from $from: purba, then purba @.purba/failed.q, then heal and again"
    (
      cd "$P/$from" && "$E/venv-$v/bin/purba" 2>&1 | tail2
      echo "exit ${PIPESTATUS[0]}"
    )
    (
      cd "$P/$from" && "$E/venv-$v/bin/purba" @.purba/failed.q 2>&1 | tail2
      echo "exit ${PIPESTATUS[0]}"
    )
    heal "$P"
    (
      cd "$P/$from" && "$E/venv-$v/bin/purba" @.purba/failed.q 2>&1 | tail2
      echo "exit ${PIPESTATUS[0]}"
    )
  done
done
echo "===== build a: a clean run, then purba @.purba/failed.q"
P="$R/purba-a-clean"
cp -r "$K/purba" "$P"
(
  cd "$P" && "$E/venv-a/bin/purba" >/dev/null 2>&1
  "$E/venv-a/bin/purba" @.purba/failed.q 2>&1
  echo "exit $?"
)
echo "===== build a: purba --help"
(
  cd "$P" && "$E/venv-a/bin/purba" --help 2>&1
  echo "exit $?"
)
for runner in pytest oxitest; do
  P="$R/$runner"
  cp -r "$K/$runner" "$P"
  sed -i '1i import no_such_module' "$P/tests/sysinfo/test_linux.py"
  echo "===== $runner: an import that fails, then --lf; does the output name --lf?"
  (
    cd "$P" && "$E/venv-a/bin/$runner" >out1.txt 2>&1
    echo "exit $?"
    grep -E 'Interrupted|collected|error' out1.txt | head -n 3
    grep -c -- '--lf' out1.txt
  )
  (
    cd "$P" && "$E/venv-a/bin/$runner" --lf >out2.txt 2>&1
    echo "exit $?"
    grep -E 'Interrupted|collected|error' out2.txt | head -n 3
  )
done
echo "===== oxitest: --lf in --help, and in run --help"
"$E/venv-a/bin/oxitest" --help 2>&1 | grep -c -- '--lf'
"$E/venv-a/bin/oxitest" run --help 2>&1 | grep -c -- '--lf'
