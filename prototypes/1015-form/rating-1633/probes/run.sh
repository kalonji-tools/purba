#!/usr/bin/env bash
# Run each probe file under the runner of each version. $1 is a python of 3.12 or later. Prints
# what each run printed and its exit code.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
py=$1
for version in main named-expected; do
  for file in "$here"/test_*.py; do
    work=$(mktemp -d)
    mkdir "$work/tests"
    cp "$file" "$work/tests/"
    cp "$here/../forms/$version/run.py" "$here/../forms/$version/cases.py" "$work/"
    echo "== $version: $(basename "$file")"
    (cd "$work" && env -i PATH=/usr/bin:/bin TMPDIR="$work" PYTHONPATH="$here/app" "$py" run.py tests 2>&1; echo "exit $?") | sed "s#$work/##g; s#$here/##g; s#0x[0-9a-f]*#0x…#g"
    rm -rf "$work"
  done
done
