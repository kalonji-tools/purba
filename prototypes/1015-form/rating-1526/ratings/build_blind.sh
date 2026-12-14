#!/usr/bin/env bash
# Build three blind rater folders: the originals, the ports in each of the three forms, and the
# oxitest port. The forms hold the same files; each gets its own run.py and FORM.md from
# ../forms/<form>/, and the notes of the form of the second name take its name. `shuf` draws which
# version each rater sees as K, M, Q and T, and KEY.txt keeps the draw.
# $1 = the eval folder; it holds the venv at $1/.venv. Run ../rules/derive.py first.
set -euo pipefail
E="$1"
B="${E}/blind"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1526/
K="${H}/benchmark"
[[ -x "${E}/.venv/bin/python" ]] || {
  echo "make ${E}/.venv first" >&2
  exit 1
}
scrub() {
  sed -E -e 's/ ?A throwaway form for a blind( rating)?\.?//g' -e 's/^rating\. //' \
    -e 's/ ?Never merge\.//g' -e 's/purba-form/form/g' -e 's|1015-form|form|g' \
    -e 's#/[^ ]*/porter-[a-z]+/(form|port)#.#g' "$@"
}
clean() { find "$1" \( -name __pycache__ -o -name .pytest_cache -o -name .oxitest_cache \) -prune -exec rm -rf {} +; }
copy() { # $1 = the benchmark folder, $2 = the target
  mkdir -p "$2"
  (cd "$1" && tar --exclude=__pycache__ --exclude=.oxitest_cache -cf - .) | (cd "$2" && tar -xf -)
}
configs() { # $1 = the folder
  printf '{\n  "venvPath": "%s",\n  "venv": ".venv",\n  "extraPaths": ["."],\n  "include": ["tests"]\n}\n' "${E}" >"$1/pyrightconfig.json"
  printf '[environment]\nextra-paths = ["."]\n' >"$1/ty.toml"
}
checkers_line() { printf 'Type checkers, from this folder:\n\n    uvx pyright -p .\n    uvx ty check --python %s/.venv/bin/python tests\n' "${E}"; }
checkers() { # $1 = the folder: each checker's output, under its command
  {
    echo '$ uvx pyright -p .'
    (cd "$1" && uvx pyright -p . 2>&1 | sed "s#$1#.#g") || true
    echo
    echo "\$ uvx ty check --python ${E}/.venv/bin/python tests"
    (cd "$1" && uvx ty check --python "${E}/.venv/bin/python" tests 2>&1 | sed "s#$1#.#g") || true
  } >"$1/CHECKERS.txt"
  clean "$1"
}
output() { # $1 = the folder, then the run command: run in a copy, so the rater gets a clean folder
  local d="$1" w
  shift
  w="$(mktemp -d)"
  (cd "${d}" && tar -cf - .) | (cd "${w}" && tar -xf -)
  (cd "${w}" && "$@" >"${d}/OUTPUT.txt" 2>&1 || true)
  rm -rf "${w}"
  clean "${d}"
}

original() { # $1 = the folder
  copy "${K}/pytest" "$1"
  configs "$1"
  {
    printf 'Run from this folder:\n\n    %s/.venv/bin/pytest -v -p no:cacheprovider\n\n' "${E}"
    checkers_line
  } >"$1/RUN.md"
  output "$1" "${E}/.venv/bin/pytest" -v -p no:cacheprovider
  checkers "$1"
}
oxitest_port() { # $1 = the folder
  copy "${K}/oxitest" "$1"
  configs "$1"
  # shellcheck disable=SC2016 # the backticks are Markdown
  {
    printf 'Run from this folder (strict = "abort" comes from `pyproject.toml`):\n\n'
    printf '    %s/.venv/bin/oxitest -vv --color=never\n\nAll options: `%s/.venv/bin/oxitest --help`.\n\n' "${E}" "${E}"
    checkers_line
  } >"$1/RUN.md"
  output "$1" "${E}/.venv/bin/oxitest" -vv --color=never
  checkers "$1"
}
form_port() { # $1 = the folder, $2 = the form: sketch, second-name or keyed-case-line
  local name=(cat)
  [[ $2 == second-name ]] && name=(sed 's/parameter-by-position/value-by-position/g')
  copy "${K}/form" "$1"
  for f in "$1"/tests/*.py "$1"/NOTES.md; do
    scrub "${f}" | "${name[@]}" >"${f}.new"
    mv "${f}.new" "${f}"
  done
  scrub "${H}/forms/$2/run.py" >"$1/run.py"
  scrub "${H}/forms/$2/cases.py" >"$1/cases.py"
  cp "${H}/forms/$2/FORM.md" "$1/FORM.md"
  configs "$1"
  {
    printf 'Run from this folder:\n\n    %s/.venv/bin/python run.py tests\n\nRules of the form: FORM.md\n\n' "${E}"
    checkers_line
  } >"$1/RUN.md"
  output "$1" "${E}/.venv/bin/python" run.py tests
  checkers "$1"
}

: >"${H}/ratings/KEY.txt"
for r in 1 2 3; do
  R="${B}/rater${r}"
  rm -rf "${R}"
  mkdir -p "${R}/_review"
  draw="$(printf 'K\nM\nQ\nT\n' | shuf | paste -sd' ')"
  read -r sketch second keyed oxitest <<<"${draw}"
  original "${R}/ORIGINAL_pytest"
  form_port "${R}/PORT_${sketch}" sketch
  form_port "${R}/PORT_${second}" second-name
  form_port "${R}/PORT_${keyed}" keyed-case-line
  oxitest_port "${R}/PORT_${oxitest}"
  printf 'rater%s sketch=%s second-name=%s keyed-case-line=%s oxitest=%s\n' \
    "${r}" "${sketch}" "${second}" "${keyed}" "${oxitest}" >>"${H}/ratings/KEY.txt"
done
