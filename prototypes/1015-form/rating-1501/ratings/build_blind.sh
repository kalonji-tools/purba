#!/usr/bin/env bash
# Build three blind rater folders: the original and three ports, one in each form and one in
# oxitest. `shuf` draws which port each rater sees as K, M and Q, and KEY.txt keeps the draw. Each
# rater gets a venv of their own at $1/venv-rater<n>, and a TMPDIR under its own _review/.
# $1 = the eval folder; $2 = the oxitest wheel. Run ../rules/derive.py first.
set -euo pipefail
E="$1"
B="${E}/blind"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1501/
F="$(cd "${H}/.." && pwd)"            # the form: run.py
K="${H}/benchmark"
runner() { # $1 = the form: "runs" gets the runner of 7d7d4d03, which holds no trace of the switch
  if [[ "$1" == runs ]]; then git -C "${F}" show 7d7d4d03:prototypes/1015-form/run.py; else cat "${F}/run.py"; fi
}
scrub() {
  sed -E -e 's/ ?A throwaway form for a blind( rating)?\.?//g' -e 's/^rating\. //' \
    -e 's/ ?Never merge\.//g' -e 's/purba-form/form/g' -e 's|1015-form|form|g' \
    -e "s#${E}/porter-[a-z]+/(form|port)#.#g" -e "s#${E}/porter-[a-z]+/tmp#<tmp>#g" \
    -e "s#${E}/venv-[a-z]+#<venv>#g" -e 's/porter-(runs|refuses)/porter/g' "$@"
}
clean() { find "$1" \( -name __pycache__ -o -name .pytest_cache -o -name .oxitest_cache \) -prune -exec rm -rf {} +; }
copy() { # $1 = the benchmark folder, $2 = the target
  mkdir -p "$2"
  (cd "$1" && tar --exclude=__pycache__ --exclude=.oxitest_cache -cf - .) | (cd "$2" && tar -xf -)
}
configs() { # $1 = the folder, $2 = the venv's name under $E
  printf '{"venvPath": "%s", "venv": "%s", "extraPaths": ["."], "include": ["tests"]}\n' "${E}" "$2" \
    >"$1/pyrightconfig.json"
  printf '[environment]\nextra-paths = ["."]\n' >"$1/ty.toml"
}
run_md() { # $1 = the folder, $2 = the run command, $3 = the venv
  # shellcheck disable=SC2016 # the backticks are Markdown
  printf 'Run from this folder:\n\n    %s\n\nType checkers, from this folder:\n\n    uvx pyright -p .\n    uvx ty check --python %s/bin/python tests\n' "$2" "$3" >"$1/RUN.md"
}
output() { # $1 = the folder, $2 = the run command; run a copy, so the rater gets a clean folder
  local w
  w="$(mktemp -d)"
  (cd "$1" && tar -cf - .) | (cd "${w}" && tar -xf -)
  (cd "${w}" && eval "$2" 2>&1 | sed "s#${w}#.#g" >"$1/OUTPUT.txt" || true)
  rm -rf "${w}"
}
checkers() { # $1 = the folder, $2 = the venv
  {
    echo '$ uvx pyright -p .'
    (cd "$1" && uvx pyright -p . 2>&1 | sed "s#$1#.#g") || true
    echo
    echo "\$ uvx ty check --python $2/bin/python tests"
    (cd "$1" && uvx ty check --python "$2/bin/python" tests 2>&1 | sed "s#$1#.#g") || true
  } >"$1/CHECKERS.txt"
}
version() { # $1 = the folder, $2 = which: pytest, oxitest, runs or refuses, $3 = the venv's name, $4 = TMPDIR
  local cmd V="${E}/$3"
  case "$2" in
    pytest)
      copy "${K}/pytest" "$1"
      cmd="TMPDIR=$4 ${V}/bin/pytest -v -p no:cacheprovider"
      ;;
    oxitest)
      copy "${K}/oxitest" "$1"
      scrub -i "$1/NOTES.md"
      cmd="TMPDIR=$4 ${V}/bin/oxitest -vv --color=never"
      ;;
    runs | refuses)
      copy "${K}/$2" "$1"
      for f in $(find "$1/tests" -name '*.py') "$1"/NOTES.md; do scrub -i "${f}"; done
      runner "$2" | scrub >"$1/run.py"
      scrub "${H}/rules/cases_$2.py" >"$1/cases.py"
      cp "${H}/rules/FORM_$2.md" "$1/FORM.md"
      cmd="TMPDIR=$4 ${V}/bin/python run.py tests"
      ;;
  esac
  rm -f "$1/OUTPUT.txt" "$1/CHECKERS.txt"
  configs "$1" "$3"
  run_md "$1" "${cmd}" "${V}"
  [[ "$2" == runs || "$2" == refuses ]] && printf '\nRules of the form: FORM.md\n' >>"$1/RUN.md"
  output "$1" "${cmd}"
  checkers "$1" "${V}"
  clean "$1"
}

: >"${H}/ratings/KEY.txt"
for r in 1 2 3; do
  R="${B}/rater${r}"
  rm -rf "${R}" "${E}/venv-rater${r}"
  bash "${H}/ratings/mkvenv.sh" "${E}/venv-rater${r}" "$2"
  mkdir -p "${R}/_review/tmp"
  read -r runs refuses oxitest < <(printf 'K\nM\nQ\n' | shuf | paste -sd' ')
  version "${R}/ORIGINAL_pytest" pytest "venv-rater${r}" "${R}/_review/tmp"
  version "${R}/PORT_${runs}" runs "venv-rater${r}" "${R}/_review/tmp"
  version "${R}/PORT_${refuses}" refuses "venv-rater${r}" "${R}/_review/tmp"
  version "${R}/PORT_${oxitest}" oxitest "venv-rater${r}" "${R}/_review/tmp"
  printf 'rater%s runs=%s refuses=%s oxitest=%s\n' "${r}" "${runs}" "${refuses}" "${oxitest}" >>"${H}/ratings/KEY.txt"
done
