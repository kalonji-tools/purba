#!/usr/bin/env bash
# Build one porter's folder per form, before and top, and one for oxitest. Each form's porter gets
# the form's rules, runner, cases.py and examples, and the originals. The porter of before also
# gets the loguru port of the earlier rating and ports freezegun's file; the porter of top ports
# both files. The oxitest porter gets the earlier oxitest port of loguru, without flaskr, and adds
# freezegun's file. Each porter has a venv of its own.
# $1 = the eval folder; $2 = the oxitest wheel. Run ../rules/derive.py first.
set -euo pipefail
E="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1493/
F="$(cd "${H}/.." && pwd)"            # the form: run.py
K="${H}/benchmark"
L="${F}/rating-1457/benchmark" # the ports of loguru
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

for f in before top; do
  P="${E}/porter-${f}"
  rm -rf "${P}"
  [[ -x "${E}/venv-${f}/bin/python" ]] || bash "${H}/ratings/mkvenv.sh" "${E}/venv-${f}" "$2"
  mkdir -p "${P}/form/tests/loguru" "${P}/form/tests/freezegun"
  tree "${K}/pytest" "${P}/ORIGINAL_pytest"
  if [[ "${f}" == top ]]; then
    tree "${H}/rules/examples-top" "${P}/examples"
  else
    tree "${F}/rating-1457/rules/examples-none" "${P}/examples"
    cp "${L}/none/tests/loguru/test_add_option_format.py" "${P}/form/tests/loguru/"
  fi
  scrub "${F}/run.py" >"${P}/form/run.py"
  scrub "${F}/rating-1457/rules/cases_none.py" >"${P}/form/cases.py"
  cp "${H}/rules/FORM_${f}.md" "${P}/form/FORM.md"
  configs "${P}/form" "venv-${f}"
done

O="${E}/porter-oxitest"
rm -rf "${O}"
[[ -x "${E}/venv-oxitest/bin/python" ]] || bash "${H}/ratings/mkvenv.sh" "${E}/venv-oxitest" "$2"
mkdir -p "${O}/port/tests"
tree "${K}/pytest" "${O}/ORIGINAL_pytest"
tree "${L}/oxitest/tests/loguru" "${O}/port/tests/loguru"
cp "${L}/oxitest/pyproject.toml" "${L}/oxitest/LICENSE.loguru" "${O}/port/"
sed -n '/^## flaskr/q;p' "${L}/oxitest/NOTES.md" | sed -e "/^Each file had its own porter/d" -e "1s/.*/# Notes of the ports/" >"${O}/port/NOTES.md"
configs "${O}/port" venv-oxitest
