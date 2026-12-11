#!/usr/bin/env bash
# Run from prototypes/1015-form: bash probes-1467/check.sh > runs/probes-1467.txt 2>&1
# CPython 3.13 through uv.
set -u
py() { uv run --offline --no-project --python 3.13 python "$@"; }
for lines in nested flat; do
  echo "\$ FORM_DEFAULTS=none FORM_LINES=${lines} python run.py --seed 1 probes-1467/test_lines.py"
  FORM_DEFAULTS=none FORM_LINES="${lines}" py -I run.py --seed 1 probes-1467/test_lines.py
  echo "exit $?"
  echo
done
