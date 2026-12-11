#!/usr/bin/env bash
# Run from prototypes/1015-form: bash probes-1458/check.sh > runs/probes-1458.txt 2>&1
# CPython 3.13 and numpy 2.5.5 through uv.
set -u
py() { uv run --offline --no-project --python 3.13 --with numpy==2.5.5 python "$@"; }
for args in "1 test_same.py" "2 test_same.py" "1 test_trap.py"; do
  read -r seed file <<<"${args}"
  echo "\$ FORM_DEFAULTS=none python run.py --seed ${seed} probes-1458/${file}"
  FORM_DEFAULTS=none py -I run.py --seed "${seed}" "probes-1458/${file}"
  echo "exit $?"
  echo
done
echo "\$ python probes-1458/compare.py probes-1458/test_same.py probes-1458/test_trap.py"
PYTHONPATH=. py probes-1458/compare.py probes-1458/test_same.py probes-1458/test_trap.py
echo "exit $?"
