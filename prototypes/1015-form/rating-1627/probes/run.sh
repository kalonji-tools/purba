#!/usr/bin/env bash
# Run the probe file under the runner of each version. $1 is the python of the rating's venv.
# Prints what each run printed and its exit code.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
py=$1
for version in main containers; do
  work=$(mktemp -d)
  mkdir "$work/tests"
  cp "$here/test_inside.py" "$work/tests/"
  cp "$here/../forms/$version/run.py" "$here/../forms/$version/cases.py" "$work/"
  echo "== $version"
  (cd "$work" && env -i PATH=/usr/bin:/bin TMPDIR="$work" PYTHONPATH="$here/app" "$py" run.py tests 2>&1; echo "exit $?") | sed "s#$work/##g; s#$here/##g"
  rm -rf "$work"
done
