#!/usr/bin/env bash
# Build three blind rater folders: the original and three ports, each rater with the letters K, M
# and Q that `shuf` drew (KEY.txt). The two ports of the form share a runner; their cases.py and
# FORM.md differ in how a case reaches a fixture that its test does not name.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -euo pipefail
E="$1"
B="${E}/blind"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1430/
F="$(cd "${H}/.." && pwd)"            # the form: FORM.md, run.py, cases.py
K="${H}/benchmark"
[[ -x "${E}/.venv/bin/python" ]] || {
  echo "make ${E}/.venv first" >&2
  exit 1
}
scrub() {
  sed -E -e 's/ ?A throwaway form for a blind( rating)?\.?//g' -e 's/^rating\. //' \
    -e 's/ ?Never merge\.//g' -e 's/purba-form/form/g' -e 's|1015-form|form|g' \
    -e 's#/[^ ]*/porter-[a-z]+/(nest|tune|port)#.#g' "$@"
}
clean() { find "$1" \( -name __pycache__ -o -name .pytest_cache -o -name .oxitest_cache \) -prune -exec rm -rf {} +; }
copy() { # $1 = the benchmark folder, $2 = the target
  mkdir -p "$2"
  (cd "$1" && tar --exclude=__pycache__ --exclude=.oxitest_cache --exclude=CHECKERS.txt.gz -cf - .) | (cd "$2" && tar -xf -)
  gzip -dc "$1/CHECKERS.txt.gz" | scrub >"$2/CHECKERS.txt"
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
  (cd "$1" && "${E}/.venv/bin/pytest" -v -p no:cacheprovider >OUTPUT.txt 2>&1 || true)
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
  (cd "$1" && "${E}/.venv/bin/oxitest" -vv --color=never >OUTPUT.txt 2>&1 || true)
  clean "$1"
}
form_port() { # $1 = the folder, $2 = the benchmark port, $3 = its cases.py, $4 = its FORM.md
  copy "$2" "$1"
  for f in "$1"/tests/*.py "$1"/NOTES.md "$1"/CHECKERS.txt; do scrub -i "${f}"; done
  scrub "${F}/run.py" >"$1/run.py"
  scrub "$3" >"$1/cases.py"
  cp "$4" "$1/FORM.md"
  pyright_config "$1"
  printf '[environment]\nextra-paths = ["."]\n' >"$1/ty.toml"
  {
    printf 'Run from this folder:\n\n    %s/.venv/bin/python run.py tests\n\nRules of the form: FORM.md\n\n' "${E}"
    checkers_line
  } >"$1/RUN.md"
  (cd "$1" && "${E}/.venv/bin/python" run.py tests >OUTPUT.txt 2>&1 || true)
  clean "$1"
}

tune="$(mktemp -d)"
"${E}/.venv/bin/python" -I "${H}/form_b.py" "${F}/cases.py" "${tune}/cases.py" "${F}/FORM.md" "${tune}/FORM.md"
build() { # $1 rater, $2 letter for nest, $3 for tune, $4 for oxitest
  local R="${B}/rater$1"
  rm -rf "${R}"
  mkdir -p "${R}/_review"
  original "${R}/ORIGINAL_pytest"
  form_port "${R}/PORT_$2" "${K}/form-nest" "${F}/cases.py" "${F}/FORM.md"
  form_port "${R}/PORT_$3" "${K}/form-tune" "${tune}/cases.py" "${tune}/FORM.md"
  oxitest_port "${R}/PORT_$4"
}
build 1 K Q M
build 2 K M Q
build 3 K M Q
rm -rf "${tune}"
