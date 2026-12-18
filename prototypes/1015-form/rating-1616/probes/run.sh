#!/usr/bin/env bash
# Run each probe file under the runner of its version, and the tests of R3 by hand. $1 is a python
# with click (the rating's venv). Prints what each run printed and its exit code.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
py=$1
for version in pieces main; do
  for file in "$here/$version"/test_*.py; do
    work=$(mktemp -d)
    mkdir "$work/tests"
    cp "$file" "$work/tests/"
    cp "$here/../forms/$version/run.py" "$here/../forms/$version/cases.py" "$work/"
    echo "== $version: $(basename "$file")"
    (cd "$work" && env -i PATH=/usr/bin:/bin TMPDIR="$work" PYTHONPATH="$here/app" "$py" run.py tests 2>&1; echo "exit $?") | sed "s#$work/##g; s#$here/##g"
    rm -rf "$work"
  done
done
work=$(mktemp -d)
cp "$here/pieces/test_r3_lines.py" "$here/outside.py" "$here/../forms/pieces/cases.py" "$work/"
echo "== pieces: R6, by hand"
(cd "$work" && env -i PATH=/usr/bin:/bin PYTHONPATH="$here/app" "$py" outside.py 2>&1; echo "exit $?")
rm -rf "$work"
