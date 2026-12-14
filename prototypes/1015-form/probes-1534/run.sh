#!/usr/bin/env bash
# Run the probe under each form's runner, in a copy, and print what each run printed and its exit
# code. $1 = a python.
set -uo pipefail
PY="$1"
H="$(cd "$(dirname "$0")" && pwd)"
F="${H}/../rating-1534/forms"
for form in sketch where bases; do
  w="$(mktemp -d)"
  mkdir "${w}/tree" "${w}/shared"
  cp "${H}/test_seeds.py" "${w}/tree/"
  echo "\$ (forms/${form}) python run.py test_seeds.py"
  (cd "${w}/tree" && PROBE_1534_DIR="${w}/shared" PYTHONPATH="${F}/${form}" "${PY}" "${F}/${form}/run.py" test_seeds.py 2>&1) |
    sed -E "s/seed [0-9]+/seed N/; s/ [0-9.]+ s$/ T s/; s#${w}#<tmp>#g"
  echo "(exit ${PIPESTATUS[0]})"
  echo
  rm -rf "${w}"
done
