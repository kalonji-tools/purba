#!/usr/bin/env bash
# Build three blind rater folders: the original and three ports, the form with and without the check
# of a process that a case leaves alive, and oxitest. The two ports of the form hold the same files:
# the one with the check runs run.py and FORM.md of this branch, the other those of e3fdfd67.
# `shuf` draws which port each rater sees as K, M and Q, and KEY.txt keeps the draw. Rater n's copy
# of activesoup's server listens on port 6013n in place of 60123, so three raters can run at once.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -euo pipefail
E="$1"
B="${E}/blind"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1495/
F="$(cd "${H}/.." && pwd)"            # the form: FORM.md, run.py, cases.py
K="${H}/benchmark"
BEFORE=e3fdfd67 # the runner and the rules with no check of a process
[[ -x "${E}/.venv/bin/python" ]] || {
  echo "make ${E}/.venv first: ratings/mkvenv.sh ${E}/.venv <oxitest wheel>" >&2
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
  (cd "$1" && tar --exclude=__pycache__ --exclude=.oxitest_cache --exclude=OUTPUT.txt --exclude=CHECKERS.txt -cf - .) |
    (cd "$2" && tar -xf -)
}
port() { # $1 = the folder, $2 = the rater's port
  grep -rl --null 60123 "$1" | xargs -0 -r sed -i "s/60123/$2/g"
}
pyright_config() { printf '{\n  "venvPath": "%s",\n  "venv": ".venv",\n  "extraPaths": ["."],\n  "include": ["tests"]\n}\n' "${E}" >"$1/pyrightconfig.json"; }
checkers_line() { printf 'Type checkers, from this folder:\n\n    uvx pyright -p .\n    uvx ty check --python %s/.venv/bin/python tests\n' "${E}"; }
output() { # $1 = the folder, then the run command: run in a copy, so the rater gets a clean folder
  local d="$1" w
  shift
  w="$(mktemp -d)"
  (cd "${d}" && tar -cf - .) | (cd "${w}" && tar -xf -)
  (cd "${w}" && timeout 120 "$@" 2>&1 | sed "s#${w}#.#g" >"${d}/OUTPUT.txt" || true)
  rm -rf "${w}"
}
checkers() { # $1 = the folder
  {
    echo '$ uvx pyright -p .'
    (cd "$1" && uvx pyright -p . 2>&1 | sed "s#$1#.#g") || true
    echo
    echo "\$ uvx ty check --python ${E}/.venv/bin/python tests"
    (cd "$1" && uvx ty check --python "${E}/.venv/bin/python" tests 2>&1 | sed "s#$1#.#g") || true
  } >"$1/CHECKERS.txt"
}

original() { # $1 = the folder, $2 = the rater's port
  copy "${K}/pytest" "$1"
  port "$1" "$2"
  pyright_config "$1"
  {
    printf 'Run from this folder:\n\n    %s/.venv/bin/pytest -v -p no:cacheprovider\n\n' "${E}"
    checkers_line
  } >"$1/RUN.md"
  output "$1" "${E}/.venv/bin/pytest" -v -p no:cacheprovider
  checkers "$1"
  clean "$1"
}
oxitest_port() { # $1 = the folder, $2 = the rater's port
  copy "${K}/oxitest" "$1"
  port "$1" "$2"
  pyright_config "$1"
  # shellcheck disable=SC2016 # the backticks are Markdown
  {
    printf 'Run from this folder (strict = "abort" comes from `pyproject.toml`):\n\n'
    printf '    %s/.venv/bin/oxitest -vv --color=never\n\nAll options: `%s/.venv/bin/oxitest --help`.\n\n' "${E}" "${E}"
    checkers_line
  } >"$1/RUN.md"
  output "$1" "${E}/.venv/bin/oxitest" -vv --color=never
  checkers "$1"
  clean "$1"
}
form_port() { # $1 = the folder, $2 = alive or none, $3 = the rater's port
  copy "${K}/form" "$1"
  for f in $(find "$1/tests" -name '*.py') "$1"/NOTES.md; do scrub -i "${f}"; done
  if [[ $2 == alive ]]; then
    scrub "${F}/run.py" >"$1/run.py"
    cp "${F}/FORM.md" "$1/FORM.md"
  else
    git -C "${F}" show "${BEFORE}:prototypes/1015-form/run.py" | scrub >"$1/run.py"
    git -C "${F}" show "${BEFORE}:prototypes/1015-form/FORM.md" >"$1/FORM.md"
  fi
  scrub "${F}/cases.py" >"$1/cases.py"
  port "$1" "$3"
  pyright_config "$1"
  printf '[environment]\nextra-paths = ["."]\n' >"$1/ty.toml"
  {
    printf 'Run from this folder:\n\n    %s/.venv/bin/python run.py tests\n\nRules of the form: FORM.md\n\n' "${E}"
    checkers_line
  } >"$1/RUN.md"
  output "$1" "${E}/.venv/bin/python" run.py tests
  checkers "$1"
  clean "$1"
}

: >"${H}/ratings/KEY.txt"
for r in 1 2 3; do
  R="${B}/rater${r}"
  p="6013${r}"
  rm -rf "${R}"
  mkdir -p "${R}/_review"
  read -r alive none oxitest < <(printf 'K\nM\nQ\n' | shuf | paste -sd' ' || true)
  original "${R}/ORIGINAL_pytest" "${p}"
  form_port "${R}/PORT_${alive}" alive "${p}"
  form_port "${R}/PORT_${none}" none "${p}"
  oxitest_port "${R}/PORT_${oxitest}" "${p}"
  printf 'rater%s alive=%s none=%s oxitest=%s port=%s\n' "${r}" "${alive}" "${none}" "${oxitest}" "${p}" >>"${H}/ratings/KEY.txt"
done
