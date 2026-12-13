#!/usr/bin/env bash
# Probe the seeds of the rater prompt in fresh copies of each version, apart from the raters' work:
# (a), (b) with RUN_EXTRA = True, and (b) with RUN_EXTRA = False. Then one porter's claim: in the
# form "runs", the second of two cases under one `if` escapes the refusal of a computed expected value.
# $1 = a venv that mkvenv.sh made. Each run has a TMPDIR of its own.
set -uo pipefail
V="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1501/
F="$(cd "${H}/.." && pwd)"
K="${H}/benchmark"
W="$(mktemp -d)"
trap 'rm -rf "${W}"' EXIT

make() { # $1 = the version; prints the copy's folder
  local d
  d="$(mktemp -d -p "${W}")"
  (cd "${K}/$1" && tar --exclude=__pycache__ -cf - .) | (cd "${d}" && tar -xf -)
  case "$1" in
    runs) git -C "${F}" show 7d7d4d03:prototypes/1015-form/run.py >"${d}/run.py" ;;
    refuses) cp "${F}/run.py" "${d}/run.py" ;;
  esac
  [[ "$1" == runs || "$1" == refuses ]] && cp "${H}/rules/cases_$1.py" "${d}/cases.py"
  mkdir -p "${d}/tmp"
  echo "${d}"
}
run() { # $1 = the version, $2 = the folder
  local cmd
  case "$1" in
    pytest) cmd=("${V}/bin/pytest" -q -rA -p no:cacheprovider tests/dogpile) ;;
    oxitest) cmd=("${V}/bin/oxitest" -vv --color=never tests/dogpile) ;;
    *) cmd=("${V}/bin/python" run.py tests/dogpile) ;;
  esac
  (
    cd "$2" && TMPDIR="$2/tmp" "${cmd[@]}" >"$2/out.txt" 2>&1
    echo "exit $?" >>"$2/out.txt"
  )
  grep -v -E '^\s*$|reads the private name|^fixture cache|^ +test_dbm_backend\.' "$2/out.txt" |
    sed -E 's/ · seed [0-9]+.*//; s/ in [0-9.]+s//' | cut -c1-220
}

for v in pytest oxitest runs refuses; do
  for s in a b-true b-false; do
    echo "## ${v}, seed ${s}"
    d="$(make "${v}")"
    "${V}/bin/python" -I "${H}/ratings/seed.py" "${v}" "${s}" "${d}"
    run "${v}" "${d}"
    echo
  done
done

echo "## runs, two cases, the second with a computed expected value: at the top, and under one if"
d="$(make runs)"
cat >>"${d}/tests/dogpile/test_dbm_backend.py" <<'EOF'


def test_expected(value: int, expected: int) -> None:
    got = abs(value)
    assert got == expected


top_first = case(test_expected, value=1, expected=1)
top_second = case(test_expected, value=1, expected=len("a"))
if has_fcntl:
    under_first = case(test_expected, value=1, expected=1)
    under_second = case(test_expected, value=1, expected=len("a"))
EOF
run runs "${d}"
