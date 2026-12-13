#!/usr/bin/env bash
# Build three blind rater folders: the original, the port of the reset at the top in each of the
# four forms, and the port in oxitest. `shuf` draws which version each rater sees under each letter,
# and KEY.txt keeps the draw. Each rater gets a venv of their own at $1/venv-rater<n>.
# $1 = the eval folder, whose name holds no issue number; $2 = the oxitest wheel.
# Run ../rules/derive.py first.
set -euo pipefail
E="$1"
B="${E}/blind"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1517/
F="$(cd "${H}/.." && pwd)"            # the form: run.py
K="${F}/rating-1493/benchmark"
scrub() {
  sed -E -e 's/ ?A throwaway form for a blind( rating)?\.?//g' -e 's/^rating\. //' \
    -e 's/ ?Never merge\.//g' -e 's/purba-form/form/g' -e 's|1015-form|form|g' \
    -e "s#${E}/venv-[a-z0-9]+#<venv>#g" "$@"
}
clean() { find "$1" \( -name __pycache__ -o -name .pytest_cache -o -name .oxitest_cache \) -prune -exec rm -rf {} +; }
copy() { # $1 = the benchmark folder, $2 = the target
  mkdir -p "$2"
  (cd "$1" && tar --exclude=__pycache__ --exclude=.oxitest_cache --exclude=NOTES.md -cf - .) | (cd "$2" && tar -xf -)
}
output() { # $1 = the folder, $2 = the run command; run a copy, so the rater gets a clean folder
  local w
  w="$(mktemp -d)"
  (cd "$1" && tar -cf - .) | (cd "${w}" && tar -xf -)
  (cd "${w}" && eval "$2" 2>&1 | sed "s#${w}#.#g" >"$1/OUTPUT.txt" || true)
  rm -rf "${w}"
}
version() { # $1 = the folder, $2 = pytest, oxitest, none, innermost, module or both, $3 = the venv
  local cmd V="${E}/$3"
  case "$2" in
  pytest)
    copy "${K}/pytest" "$1"
    cmd="${V}/bin/pytest -v -p no:cacheprovider"
    ;;
  oxitest)
    copy "${K}/oxitest" "$1"
    cmd="${V}/bin/oxitest -vv --color=never"
    ;;
  *)
    copy "${K}/top" "$1"
    for f in $(find "$1/tests" -name '*.py'); do scrub -i "${f}"; done
    "${V}/bin/python" "${H}/rules/derive.py" run "$2" | scrub >"$1/run.py"
    scrub "${F}/rating-1457/rules/cases_none.py" >"$1/cases.py"
    cp "${H}/rules/FORM_$2.md" "$1/FORM.md"
    cmd="${V}/bin/python run.py tests"
    ;;
  esac
  printf 'Run from this folder:\n\n    %s\n' "${cmd}" >"$1/RUN.md"
  [[ -f "$1/FORM.md" ]] && printf '\nRules of the form: FORM.md\n' >>"$1/RUN.md"
  output "$1" "${cmd}"
  clean "$1"
}

: >"${H}/ratings/KEY.txt"
for r in 1 2 3; do
  R="${B}/rater${r}"
  rm -rf "${R}" "${E}/venv-rater${r}"
  bash "${F}/rating-1493/ratings/mkvenv.sh" "${E}/venv-rater${r}" "$2"
  mkdir -p "${R}/_review"
  read -r none innermost module both oxitest < <(printf 'K\nM\nQ\nT\nW\n' | shuf | paste -sd' ')
  version "${R}/ORIGINAL_pytest" pytest "venv-rater${r}"
  version "${R}/PORT_${none}" none "venv-rater${r}"
  version "${R}/PORT_${innermost}" innermost "venv-rater${r}"
  version "${R}/PORT_${module}" module "venv-rater${r}"
  version "${R}/PORT_${both}" both "venv-rater${r}"
  version "${R}/PORT_${oxitest}" oxitest "venv-rater${r}"
  printf 'rater%s none=%s innermost=%s module=%s both=%s oxitest=%s\n' \
    "${r}" "${none}" "${innermost}" "${module}" "${both}" "${oxitest}" >>"${H}/ratings/KEY.txt"
done
