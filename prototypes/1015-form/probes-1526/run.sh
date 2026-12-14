#!/usr/bin/env bash
# Run both probes under each form's runner, in a copy, and print what each run printed and its exit
# code. Under the form of the second name, the suppressions name its check. $1 = a python with loguru.
set -uo pipefail
PY="$1"
H="$(cd "$(dirname "$0")" && pwd)"
F="${H}/../rating-1526/forms"
for form in sketch second-name keyed-case-line; do
  for probe in test_seeds.py test_suppressed.py; do
    w="$(mktemp -d)"
    if [[ ${form} == second-name ]]; then
      sed 's/parameter-by-position/value-by-position/g' "${H}/${probe}" >"${w}/${probe}"
    else
      cp "${H}/${probe}" "${w}/${probe}"
    fi
    echo "\$ (forms/${form}) python run.py ${probe}"
    (cd "${w}" && PYTHONPATH="${F}/${form}" "${PY}" "${F}/${form}/run.py" "${probe}" 2>&1) |
      sed -E 's/seed [0-9]+/seed N/; s/ [0-9.]+ s$/ T s/'
    echo "(exit ${PIPESTATUS[0]})"
    echo
    rm -rf "${w}"
  done
done
