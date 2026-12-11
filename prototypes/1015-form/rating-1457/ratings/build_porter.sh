#!/usr/bin/env bash
# Build one porter's folder per form, stay and none: the form's rules, its runner, its cases.py, its
# examples, the code under test in `app/`, and an empty `tests/`. Each also gets the originals.
# $1 = the eval folder; it holds the venv at $1/.venv. Run ../rules/derive.py first.
set -euo pipefail
E="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1457/
F="$(cd "${H}/.." && pwd)"            # the form: run.py, examples/
K="${H}/benchmark"
[[ -x "${E}/.venv/bin/python" ]] || {
  echo "make ${E}/.venv first" >&2
  exit 1
}
scrub() {
  sed -E -e 's/ ?A throwaway form for a blind( rating)?\.?//g' -e 's/^rating\. //' \
    -e 's/ ?Never merge\.//g' -e 's/purba-form/form/g' -e 's|1015-form|form|g' "$@"
}
tree() { # $1 = from, $2 = to
  mkdir -p "$2"
  (cd "$1" && tar --exclude=__pycache__ -cf - .) | (cd "$2" && tar -xf -)
}

for f in stay none; do
  P="${E}/porter-${f}"
  rm -rf "${P}"
  mkdir -p "${P}/form/tests"
  tree "${K}/pytest" "${P}/ORIGINAL_pytest"
  tree "${K}/pytest/app" "${P}/form/app"
  if [[ "${f}" == none ]]; then tree "${H}/rules/examples-none" "${P}/examples"; else tree "${F}/examples" "${P}/examples"; fi
  scrub "${F}/run.py" >"${P}/form/run.py"
  scrub "${H}/rules/cases_${f}.py" >"${P}/form/cases.py"
  cp "${H}/rules/FORM_${f}.md" "${P}/form/FORM.md"
  printf '{"venvPath": "%s", "venv": ".venv", "extraPaths": [".", "app"], "include": ["tests"]}\n' "${E}" \
    >"${P}/form/pyrightconfig.json"
  printf '[environment]\nextra-paths = [".", "app"]\n' >"${P}/form/ty.toml"
  printf '{"venvPath": "%s", "venv": ".venv", "extraPaths": ["app"], "include": ["tests"]}\n' "${E}" \
    >"${P}/ORIGINAL_pytest/pyrightconfig.json"
done
