#!/usr/bin/env bash
# Build three blind rater folders: the original and two ports, the form's and oxitest's. `shuf`
# draws which port each rater sees as K and which as M, and KEY.txt keeps the draw.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -euo pipefail
E="$1"
B="${E}/blind"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1438/
F="$(cd "${H}/.." && pwd)"            # the form: FORM.md, run.py, cases.py
K="${H}/benchmark"
[[ -x "${E}/.venv/bin/python" ]] || {
  echo "make ${E}/.venv first" >&2
  exit 1
}
scrub() {
  sed -E -e 's/ ?A throwaway form for a blind( rating)?\.?//g' -e 's/^rating\. //' \
    -e 's/ ?Never merge\.//g' -e 's/purba-form/form/g' -e 's|1015-form|form|g' \
    -e 's#/[^ ]*/porter-[a-z]+/(form|port)#.#g' -e "s#/tmp/purba-[0-9]+-eval\.[A-Za-z0-9]+#${E}#g" "$@"
}
clean() { find "$1" \( -name __pycache__ -o -name .pytest_cache -o -name .oxitest_cache \) -prune -exec rm -rf {} +; }
copy() { # $1 = the benchmark folder, $2 = the target
  mkdir -p "$2"
  (cd "$1" && tar --exclude=__pycache__ --exclude=.oxitest_cache --exclude=CHECKERS.txt.gz -cf - .) | (cd "$2" && tar -xf -)
  if [[ -f "$1/CHECKERS.txt.gz" ]]; then gzip -dc "$1/CHECKERS.txt.gz" | scrub >"$2/CHECKERS.txt"; fi
}
pyright_config() { printf '{\n  "venvPath": "%s",\n  "venv": ".venv",\n  "extraPaths": ["."],\n  "include": ["tests"]\n}\n' "${E}" >"$1/pyrightconfig.json"; }
checkers_line() { printf 'Type checkers, from this folder:\n\n    uvx pyright -p .\n    uvx ty check --python %s/.venv/bin/python tests\n' "${E}"; }

original() { # $1 = the folder
  copy "${K}/pytest" "$1"
  pyright_config "$1"
  {
    printf 'Run from this folder:\n\n    %s/.venv/bin/pytest -v -p no:cacheprovider\n\n' "${E}"
    checkers_line
  } >"$1/RUN.md"
  # The original leaves its dbm file in the folder it runs in; run a copy, so the rater gets a clean one.
  local w
  w="$(mktemp -d)"
  (cd "$1" && tar -cf - .) | (cd "${w}" && tar -xf -)
  (cd "${w}" && "${E}/.venv/bin/pytest" -v -p no:cacheprovider >"$1/OUTPUT.txt" 2>&1 || true)
  rm -rf "${w}"
  clean "$1"
}
oxitest_port() { # $1 = the folder
  copy "${K}/oxitest" "$1"
  pyright_config "$1"
  # shellcheck disable=SC2016 # the backticks are Markdown
  {
    printf 'Run from this folder (strict = "abort" comes from `pyproject.toml`):\n\n'
    printf '    %s/.venv/bin/oxitest -vv --color=never\n\nAll options: `%s/.venv/bin/oxitest --help`.\n\n' "${E}" "${E}"
    checkers_line
  } >"$1/RUN.md"
  local w
  w="$(mktemp -d)"
  (cd "$1" && tar -cf - .) | (cd "${w}" && tar -xf -)
  (cd "${w}" && "${E}/.venv/bin/oxitest" -vv --color=never >"$1/OUTPUT.txt" 2>&1 || true)
  rm -rf "${w}"
  clean "$1"
}
form_port() { # $1 = the folder
  copy "${K}/form" "$1"
  for f in "$1"/tests/*.py "$1"/NOTES.md "$1"/CHECKERS.txt; do scrub -i "${f}"; done
  scrub "${F}/run.py" >"$1/run.py"
  scrub "${F}/cases.py" >"$1/cases.py"
  cp "${F}/FORM.md" "$1/FORM.md"
  pyright_config "$1"
  printf '[environment]\nextra-paths = ["."]\n' >"$1/ty.toml"
  {
    printf 'Run from this folder:\n\n    %s/.venv/bin/python run.py tests\n\nRules of the form: FORM.md\n\n' "${E}"
    checkers_line
  } >"$1/RUN.md"
  local w
  w="$(mktemp -d)"
  (cd "$1" && tar -cf - .) | (cd "${w}" && tar -xf -)
  (cd "${w}" && "${E}/.venv/bin/python" run.py tests >"$1/OUTPUT.txt" 2>&1 || true)
  rm -rf "${w}"
  clean "$1"
}

: >"${H}/ratings/KEY.txt"
for r in 1 2 3; do
  R="${B}/rater${r}"
  rm -rf "${R}"
  mkdir -p "${R}/_review"
  read -r form oxitest < <(printf 'K\nM\n' | shuf | paste -sd' ')
  original "${R}/ORIGINAL_pytest"
  form_port "${R}/PORT_${form}"
  oxitest_port "${R}/PORT_${oxitest}"
  printf 'rater%s form=%s oxitest=%s\n' "${r}" "${form}" "${oxitest}" >>"${H}/ratings/KEY.txt"
done
