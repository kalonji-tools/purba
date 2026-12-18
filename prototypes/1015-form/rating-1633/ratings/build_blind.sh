#!/usr/bin/env bash
# Build three blind rater folders: the original, the port in each of the two versions, and the
# oxitest port. loguru's test_add_option_format.py is that of ../../rating-1457/benchmark; the two
# other files are in ../ports.
# Each version gets loguru and click under app/, copied from the venv, so a seed edits the code
# under test. Each form gets its own run.py, cases.py and FORM.md from ../forms/<version>/. `shuf`
# draws which version each rater sees as K, M and T, and KEY.txt keeps the draw.
# $1 = the eval folder; it holds the venv at $1/.venv. Run ../rules/derive.py first.
set -euo pipefail
E="$1"
B="${E}/blind"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1633/
K="$(cd "${H}/../rating-1457/benchmark" && pwd)"
P="${H}/ports"
V="${E}/.venv"
[[ -x "${V}/bin/python" ]] || {
  echo "make ${V} first" >&2
  exit 1
}
SITE="$("${V}/bin/python" -c 'import loguru, os; print(os.path.dirname(os.path.dirname(loguru.__file__)))')"
scrub() {
  sed -E -e 's/ ?A throwaway form for a blind( rating)?\.?//g' -e 's/^rating\. //' \
    -e 's/ ?Never merge\.//g' -e 's/purba-form/form/g' -e 's|1015-form|form|g' "$@"
}
clean() { find "$1" \( -name __pycache__ -o -name .pytest_cache -o -name .oxitest_cache \) -prune -exec rm -rf {} +; }
copy() { # $1 = a folder, $2 = the target
  mkdir -p "$2"
  (cd "$1" && tar --exclude=__pycache__ --exclude=.oxitest_cache -cf - .) | (cd "$2" && tar -xf -)
}
configs() { # $1 = the folder, $2 = the extra paths as a JSON list
  printf '{"venvPath": "%s", "venv": ".venv", "extraPaths": %s, "include": ["tests"]}\n' "${E}" "$2" >"$1/pyrightconfig.json"
  printf '[environment]\nextra-paths = %s\n' "$2" >"$1/ty.toml"
}
run_md() { # $1 = the folder, $2 = the run command
  printf 'Run from this folder:\n\n    PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=app %s\n\nThe code under test, loguru 0.8.0 and click 8.5.1, is under app/.\n\nType checkers, from this folder:\n\n    uvx pyright -p .\n    uvx ty check --python %s/bin/python tests\n' "$2" "${V}" >"$1/RUN.md"
}
output() { # $1 = the folder, $2 = the run command; run a copy, so the rater gets a clean folder
  local w
  w="$(mktemp -d)"
  (cd "$1" && tar -cf - .) | (cd "${w}" && tar -xf -)
  (cd "${w}" && eval "TMPDIR=${w} PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=app $2" 2>&1 | sed "s#${w}#.#g" >"$1/OUTPUT.txt" || true)
  rm -rf "${w}"
}
checkers() { # $1 = the folder: the checkers' output, with each command
  {
    echo '$ uvx pyright -p .'
    (cd "$1" && uvx pyright -p . 2>&1 | sed "s#$1#.#g") || true
    echo
    echo "\$ uvx ty check --python ${V}/bin/python tests"
    (cd "$1" && uvx ty check --python "${V}/bin/python" tests 2>&1 | sed "s#$1#.#g") || true
  } >"$1/CHECKERS.txt"
}
version() { # $1 = the folder, $2 = which: pytest, oxitest, main or named-expected
  local cmd
  mkdir -p "$1/tests"
  case "$2" in
  pytest)
    copy "${K}/pytest/tests/loguru" "$1/tests/loguru"
    cp "${K}/pytest/LICENSE.loguru" "$1/"
    copy "${P}/pytest" "$1"
    configs "$1" '["app"]'
    cmd="${V}/bin/pytest -v -p no:cacheprovider"
    ;;
  oxitest)
    copy "${K}/oxitest/tests/loguru" "$1/tests/loguru"
    cp "${K}/oxitest/LICENSE.loguru" "${K}/oxitest/pyproject.toml" "${P}/pytest/LICENSE.click" "$1/"
    copy "${P}/oxitest" "$1"
    configs "$1" '[".", "app"]'
    cmd="${V}/bin/oxitest -vv --color=never"
    ;;
  main | named-expected)
    copy "${K}/none/tests/loguru" "$1/tests/loguru"
    copy "${P}/$2" "$1"
    cp "${K}/pytest/LICENSE.loguru" "${P}/pytest/LICENSE.click" "$1/"
    for f in "$1"/tests/*/*.py "$1"/NOTES.md; do scrub -i "${f}"; done
    scrub "${H}/forms/$2/run.py" >"$1/run.py"
    scrub "${H}/forms/$2/cases.py" >"$1/cases.py"
    cp "${H}/forms/$2/FORM.md" "$1/FORM.md"
    configs "$1" '[".", "app"]'
    cmd="${V}/bin/python run.py tests"
    ;;
  esac
  mkdir -p "$1/app"
  cp -r "${SITE}/loguru" "${SITE}/click" "$1/app/"
  run_md "$1" "${cmd}"
  [[ "$2" != pytest && "$2" != oxitest ]] && printf '\nRules of the form: FORM.md\n' >>"$1/RUN.md"
  output "$1" "${cmd}"
  checkers "$1"
  clean "$1"
}

: >"${H}/ratings/KEY.txt"
for r in 1 2 3; do
  R="${B}/rater${r}"
  rm -rf "${R}"
  mkdir -p "${R}/_review"
  read -r main named oxitest < <(printf 'K\nM\nT\n' | shuf | paste -sd' ')
  version "${R}/ORIGINAL_pytest" pytest
  version "${R}/PORT_${main}" main
  version "${R}/PORT_${named}" named-expected
  version "${R}/PORT_${oxitest}" oxitest
  printf 'rater%s main=%s named-expected=%s oxitest=%s\n' "${r}" "${main}" "${named}" "${oxitest}" >>"${H}/ratings/KEY.txt"
done
