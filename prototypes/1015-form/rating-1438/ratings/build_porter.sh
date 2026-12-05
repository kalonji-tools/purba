#!/usr/bin/env bash
# Build the two porters' folders. The form's porter gets the form, its rules, its runner and an
# empty `tests/`; the oxitest porter gets the oxitest port of loguru's file, to which it adds
# dogpile.cache's test. Both get the originals.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -euo pipefail
E="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1438/
F="$(cd "${H}/.." && pwd)"            # the form: FORM.md, run.py, cases.py
K="${H}/benchmark"
[[ -x "${E}/.venv/bin/python" ]] || {
  echo "make ${E}/.venv first" >&2
  exit 1
}
scrub() {
  sed -E -e 's/ ?A throwaway form for a blind( rating)?\.?//g' -e 's/^rating\. //' \
    -e 's/ ?Never merge\.//g' -e 's/purba-form/form/g' -e 's|1015-form|form|g' "$@"
}
originals() { # $1 = the folder
  mkdir -p "$1"
  (cd "${K}/pytest" && tar --exclude=__pycache__ -cf - .) | (cd "$1" && tar -xf -)
}

P="${E}/porter-form"
rm -rf "${P}"
mkdir -p "${P}/form/tests"
originals "${P}/ORIGINAL_pytest"
(cd "${F}" && tar --exclude=__pycache__ -cf - examples) | (cd "${P}" && tar -xf -)
scrub "${F}/run.py" >"${P}/form/run.py"
scrub "${F}/cases.py" >"${P}/form/cases.py"
cp "${F}/FORM.md" "${P}/form/FORM.md"
printf '{"venvPath": "%s", "venv": ".venv", "extraPaths": ["."], "include": ["tests"]}\n' "${E}" \
  >"${P}/form/pyrightconfig.json"
printf '[environment]\nextra-paths = ["."]\n' >"${P}/form/ty.toml"

O="${E}/porter-oxitest"
rm -rf "${O}"
mkdir -p "${O}/port"
originals "${O}/ORIGINAL_pytest"
(cd "${K}/oxitest" && tar --exclude=__pycache__ --exclude=.oxitest_cache -cf - .) | (cd "${O}/port" && tar -xf -)
printf '{\n  "venvPath": "%s",\n  "venv": ".venv",\n  "include": ["tests"]\n}\n' "${E}" \
  >"${O}/port/pyrightconfig.json"
