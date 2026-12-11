#!/usr/bin/env bash
# Run from prototypes/1015-form: bash probes-1470/check.sh > runs/probes-1470.txt 2>&1
# CPython 3.12.15 through uv. "one" keeps each pipeline in one module; "any" is the 1015 runner.
set -u
here="$(pwd)"
py() { uv run --offline --no-project --python 3.12.15 python "$@"; }
go() { # go <defaults> <pipeline> <folder> <PYTHONPATH> <file>
  echo "\$ FORM_DEFAULTS=$1 FORM_PIPELINE=$2 python run.py --seed 1 $5   (in $3)"
  (cd "$3" && FORM_DEFAULTS="$1" FORM_PIPELINE="$2" PYTHONPATH="${here}/$4" \
    PYTHONDONTWRITEBYTECODE=1 py "${here}/run.py" --seed 1 "$5")
  echo "exit $?"
  echo
}
go none one probes-1470 probes-1470 test_away.py
go none any probes-1470 probes-1470 test_away.py
go none one probes-1470 probes-1470 test_home.py
go stay one examples/tests examples/src .
