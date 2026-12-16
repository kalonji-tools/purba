#!/usr/bin/env bash
# Build three blind rater folders: the original, the port in each of the five versions, and the
# oxitest port. The ports are those of ../../rating-1457/benchmark, with flaskr's test_factory.py
# of ../../rating-1566/benchmark added; the versions hold the same files, and each gets its own run.py, cases.py
# and FORM.md from ../forms/<version>/. `shuf` draws which version each rater sees as K, M, Q, R, T
# or W, and KEY.txt keeps the draw.
# $1 = the eval folder; it holds the venv at $1/.venv. Run ../rules/derive.py first.
set -euo pipefail
E="$1"
B="${E}/blind"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1569/
K="$(cd "${H}/../rating-1457/benchmark" && pwd)"
X="$(cd "${H}/../rating-1566/benchmark" && pwd)"
V="${E}/.venv"
[[ -x "${V}/bin/python" ]] || {
  echo "make ${V} first" >&2
  exit 1
}
scrub() {
  sed -E -e 's/ ?A throwaway form for a blind( rating)?\.?//g' -e 's/^rating\. //' \
    -e 's/ ?Never merge\.//g' -e 's/purba-form/form/g' -e 's|1015-form|form|g' "$@"
}
clean() { find "$1" \( -name __pycache__ -o -name .pytest_cache -o -name .oxitest_cache \) -prune -exec rm -rf {} +; }
copy() { # $1 = the benchmark folder, $2 = the target
  mkdir -p "$2"
  (cd "$1" && tar --exclude=__pycache__ --exclude=.oxitest_cache -cf - .) | (cd "$2" && tar -xf -)
}
configs() { # $1 = the folder, $2 = the extra paths as a JSON list
  printf '{"venvPath": "%s", "venv": ".venv", "extraPaths": %s, "include": ["tests"]}\n' "${E}" "$2" >"$1/pyrightconfig.json"
  printf '[environment]\nextra-paths = %s\n' "$2" >"$1/ty.toml"
}
run_md() { # $1 = the folder, $2 = the run command
  printf 'Run from this folder:\n\n    PYTHONPATH=app %s\n\nType checkers, from this folder:\n\n    uvx pyright -p .\n    uvx ty check --python %s/bin/python tests\n' "$2" "${V}" >"$1/RUN.md"
}
output() { # $1 = the folder, $2 = the run command; run a copy, so the rater gets a clean folder
  local w
  w="$(mktemp -d)"
  (cd "$1" && tar -cf - .) | (cd "${w}" && tar -xf -)
  (cd "${w}" && eval "PYTHONPATH=app $2" 2>&1 | sed "s#${w}#.#g" >"$1/OUTPUT.txt" || true)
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
version() { # $1 = the folder, $2 = which: pytest, oxitest, bare, says-none, says-add, add-or-drop or drop-note
  local cmd
  case "$2" in
  pytest)
    copy "${K}/pytest" "$1"
    copy "${X}/pytest" "$1"
    configs "$1" '["app"]'
    cmd="${V}/bin/pytest -v -p no:cacheprovider"
    ;;
  oxitest)
    copy "${K}/oxitest" "$1"
    copy "${X}/oxitest" "$1"
    configs "$1" '[".", "app"]'
    cmd="${V}/bin/oxitest -vv --color=never"
    ;;
  bare | says-none | says-add | add-or-drop | drop-note)
    copy "${K}/none" "$1"
    copy "${X}/none" "$1"
    rm -f "$1/OUTPUT.txt" "$1/CHECKERS.txt"
    for f in "$1"/tests/*/*.py "$1"/NOTES.md; do scrub -i "${f}"; done
    scrub "${H}/forms/$2/run.py" >"$1/run.py"
    scrub "${H}/forms/$2/cases.py" >"$1/cases.py"
    cp "${H}/forms/$2/FORM.md" "$1/FORM.md"
    copy "${K}/pytest/app" "$1/app"
    configs "$1" '[".", "app"]'
    cmd="${V}/bin/python run.py tests"
    ;;
  esac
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
  read -r bare says_none says_add add_or_drop drop_note oxitest < <(printf 'K\nM\nQ\nR\nT\nW\n' | shuf | paste -sd' ')
  version "${R}/ORIGINAL_pytest" pytest
  version "${R}/PORT_${bare}" bare
  version "${R}/PORT_${says_none}" says-none
  version "${R}/PORT_${says_add}" says-add
  version "${R}/PORT_${add_or_drop}" add-or-drop
  version "${R}/PORT_${drop_note}" drop-note
  version "${R}/PORT_${oxitest}" oxitest
  printf 'rater%s bare=%s says-none=%s says-add=%s add-or-drop=%s drop-note=%s oxitest=%s\n' \
    "${r}" "${bare}" "${says_none}" "${says_add}" "${add_or_drop}" "${drop_note}" "${oxitest}" >>"${H}/ratings/KEY.txt"
done
