#!/usr/bin/env bash
# Build one porter's folder for the form and one for oxitest. The form's porter gets the rules,
# runner and cases.py of the form of the sketch (a port that passes is the same in each form), the
# examples of the form that keeps no default, the originals, and the loguru format port of the
# earlier rating; it ports test_activation.py. The oxitest porter gets the earlier oxitest port of
# loguru's format file, without flaskr, and adds test_activation.py. Each porter has a venv of its own.
# $1 = the eval folder; $2 = the oxitest wheel. Run ../rules/derive.py first.
set -euo pipefail
E="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1526/
F="$(cd "${H}/.." && pwd)"            # the form
K="${H}/benchmark"
L="${F}/rating-1457/benchmark" # the ports of loguru's format file
scrub() {
  sed -E -e 's/ ?A throwaway form for a blind( rating)?\.?//g' -e 's/^rating\. //' \
    -e 's/ ?Never merge\.//g' -e 's/purba-form/form/g' -e 's|1015-form|form|g' "$@"
}
tree() { # $1 = from, $2 = to
  mkdir -p "$2"
  (cd "$1" && tar --exclude=__pycache__ --exclude=.oxitest_cache -cf - .) | (cd "$2" && tar -xf -)
}
configs() { # $1 = the folder, $2 = the venv's name under $E
  printf '{"venvPath": "%s", "venv": "%s", "extraPaths": ["."], "include": ["tests"]}\n' "${E}" "$2" \
    >"$1/pyrightconfig.json"
  printf '[environment]\nextra-paths = ["."]\n' >"$1/ty.toml"
}

P="${E}/porter-form"
rm -rf "${P}"
[[ -x "${E}/venv-form/bin/python" ]] || bash "${H}/ratings/mkvenv.sh" "${E}/venv-form" "$2"
mkdir -p "${P}/form/tests"
tree "${K}/pytest" "${P}/ORIGINAL_pytest"
tree "${F}/rating-1457/rules/examples-none" "${P}/examples"
cp "${L}/none/tests/loguru/test_add_option_format.py" "${P}/form/tests/"
scrub "${H}/forms/sketch/run.py" >"${P}/form/run.py"
scrub "${H}/forms/sketch/cases.py" >"${P}/form/cases.py"
cp "${H}/forms/sketch/FORM.md" "${P}/form/FORM.md"
configs "${P}/form" venv-form

O="${E}/porter-oxitest"
rm -rf "${O}"
[[ -x "${E}/venv-oxitest/bin/python" ]] || bash "${H}/ratings/mkvenv.sh" "${E}/venv-oxitest" "$2"
mkdir -p "${O}/port/tests"
tree "${K}/pytest" "${O}/ORIGINAL_pytest"
tree "${L}/oxitest/tests/loguru" "${O}/port/tests/loguru"
cp "${L}/oxitest/pyproject.toml" "${L}/oxitest/LICENSE.loguru" "${O}/port/"
sed -n '/^## flaskr/q;p' "${L}/oxitest/NOTES.md" | sed -e "/^Each file had its own porter/d" -e "1s/.*/# Notes of the ports/" >"${O}/port/NOTES.md"
configs "${O}/port" venv-oxitest
