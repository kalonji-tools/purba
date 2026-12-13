#!/usr/bin/env bash
# Build the porters' folders: one for the form, one for oxitest. Each gets the original and the
# loguru port of the 1438 rating, which it keeps as it is, and ports activesoup's file. The form's
# porter gets the runner and the rules of this branch. Each porter has a venv of its own.
# $1 = the eval folder; $2 = the oxitest wheel.
set -euo pipefail
E="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1495/
F="$(cd "${H}/.." && pwd)"            # the form: FORM.md, run.py, cases.py
K="${H}/benchmark"
L="${F}/rating-1438/benchmark" # the ports of loguru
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
tree "${F}/examples" "${P}/examples"
cp "${L}/form/tests/test_add_option_format.py" "${L}/form/LICENSE.loguru" "${P}/form/tests/"
mv "${P}/form/tests/LICENSE.loguru" "${P}/form/"
cp "${H}/rules/NOTES_loguru_form.md" "${P}/form/NOTES.md"
scrub "${F}/run.py" >"${P}/form/run.py"
scrub "${F}/cases.py" >"${P}/form/cases.py"
cp "${F}/FORM.md" "${P}/form/FORM.md"
configs "${P}/form" venv-form

O="${E}/porter-oxitest"
rm -rf "${O}"
[[ -x "${E}/venv-oxitest/bin/python" ]] || bash "${H}/ratings/mkvenv.sh" "${E}/venv-oxitest" "$2"
mkdir -p "${O}/port/tests"
tree "${K}/pytest" "${O}/ORIGINAL_pytest"
cp "${L}/oxitest/tests/__fixtures__.py" "${L}/oxitest/tests/test_add_option_format.py" "${O}/port/tests/"
cp "${L}/oxitest/pyproject.toml" "${L}/oxitest/LICENSE.loguru" "${O}/port/"
# shellcheck disable=SC2016 # the backticks are Markdown
sed -n '/^## dogpile.cache/q;p' "${L}/oxitest/NOTES.md" |
  sed -e '1s/.*/# Notes of the ports\n\n## loguru, `tests\/test_add_option_format.py`/' >"${O}/port/NOTES.md"
configs "${O}/port" venv-oxitest
