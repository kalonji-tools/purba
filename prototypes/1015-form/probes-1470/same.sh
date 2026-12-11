#!/usr/bin/env bash
# Run from prototypes/1015-form: bash probes-1470/same.sh > runs/probes-1470_same.txt 2>&1
# Under "any", run each folder with run.py at 7d7d4d03 and with this run.py, and print SAME or
# the diff. The slowest case and each time are dropped.
set -u
here="$(pwd)"
old="$(mktemp -d)"
git show 7d7d4d03:prototypes/1015-form/run.py >"${old}/run.py"
git show 7d7d4d03:prototypes/1015-form/cases.py >"${old}/cases.py"
py() { uv run --offline --no-project --python 3.12.15 python "$@"; }
norm() { sed -E 's/ · slowest .*//; s/[0-9]+\.[0-9]+ s\b/T s/g'; }
one() { # one <folder> <PYTHONPATH> <FORM_DEFAULTS>
  for runner in "${old}/run.py" "${here}/run.py"; do
    (cd "$1" && FORM_DEFAULTS="$3" PYTHONPATH="${here}/$2" PYTHONDONTWRITEBYTECODE=1 \
      py "${runner}" --seed 1 .) 2>&1 | norm >"${old}/$(basename "$(dirname "${runner}")").txt"
  done
  if diff -q "${old}/$(basename "${old}").txt" "${old}/1015-form.txt" >/dev/null; then
    echo "SAME  $1  $(tail -n 1 "${old}/1015-form.txt")"
  else
    echo "DIFF  $1"
    diff "${old}/$(basename "${old}").txt" "${old}/1015-form.txt"
  fi
}
one examples/tests examples/src stay
one examples/blocked examples/src stay
one probes undertest stay
one probes-1429 probes-1429 stay
one probes-1437 probes-1437 stay
rm -f probes-1437/leftover.txt probes-1437/touched.txt # the leftovers that probe makes on purpose
one probes-1456 probes-1456 none
one probes-1458 probes-1458 none
one probes-1470 probes-1470 none
rm -rf "${old}"
