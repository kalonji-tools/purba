#!/usr/bin/env bash
# Build one porter's folder per form, runs and refuses. Each porter gets the form's rules, runner,
# cases.py and examples, the loguru port of the form "top" of the rating of a reset at the top of
# the module, and the originals, and ports dogpile.cache's file. Each porter has a venv of its own.
# The form "runs" gets the runner of 7d7d4d03, which holds no trace of the switch of "refuses".
# $1 = the eval folder; $2 = the oxitest wheel; $3 = the forms, "runs refuses" when left out.
# Run ../rules/derive.py first.
set -euo pipefail
E="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1501/
F="$(cd "${H}/.." && pwd)"            # the form: run.py
K="${H}/benchmark"
runner() { # $1 = the form
  if [[ "$1" == runs ]]; then git -C "${F}" show 7d7d4d03:prototypes/1015-form/run.py; else cat "${F}/run.py"; fi
}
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

for f in ${3:-runs refuses}; do
  P="${E}/porter-${f}"
  rm -rf "${P}"
  [[ -x "${E}/venv-${f}/bin/python" ]] || bash "${H}/ratings/mkvenv.sh" "${E}/venv-${f}" "$2"
  mkdir -p "${P}/form/tests/loguru" "${P}/form/tests/dogpile" "${P}/tmp"
  tree "${K}/pytest" "${P}/ORIGINAL_pytest"
  tree "${F}/rating-1493/rules/examples-top" "${P}/examples"
  cp "${F}/rating-1493/benchmark/top/tests/loguru/test_add_option_format.py" "${P}/form/tests/loguru/"
  runner "${f}" | scrub >"${P}/form/run.py"
  scrub "${H}/rules/cases_${f}.py" >"${P}/form/cases.py"
  cp "${H}/rules/FORM_${f}.md" "${P}/form/FORM.md"
  configs "${P}/form" "venv-${f}"
done
