#!/usr/bin/env bash
# Run each version with no seed and with each seed, and keep what it printed and its exit code.
# $1 = a venv made by ../../rating-1493/ratings/mkvenv.sh. Run ../rules/derive.py first.
set -uo pipefail
V="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1517/
F="$(cd "${H}/.." && pwd)"            # the form: run.py
K="${F}/rating-1493/benchmark"
W="$(mktemp -d)"
build() { # $1 = the version, $2 = the target
  local from="$1"
  case "$1" in none | innermost | module | both) from=top ;; esac
  mkdir -p "$2"
  (cd "${K}/${from}" && tar --exclude=__pycache__ -cf - .) | (cd "$2" && tar -xf -)
  if [[ "${from}" == top ]]; then
    "${V}/bin/python" "${H}/rules/derive.py" run "$1" >"$2/run.py"
    cp "${F}/rating-1457/rules/cases_none.py" "$2/cases.py"
  fi
}
command() { # $1 = the version
  case "$1" in
  pytest) echo "${V}/bin/pytest -p no:cacheprovider" ;;
  oxitest) echo "${V}/bin/oxitest --color=never" ;;
  *) echo "${V}/bin/python run.py --seed 1 tests" ;;
  esac
}
for version in pytest oxitest none innermost module both; do
  for seed in 0 1 2 3; do
    d="${W}/${version}-${seed}"
    build "${version}" "${d}"
    kind="${version}"
    case "${version}" in none | innermost | module | both) kind=form ;; esac
    [[ "${seed}" != 0 ]] && "${V}/bin/python" "${H}/ratings/seed.py" "${kind}" "${seed}" "${d}"
    echo "═════ ${version} · seed ${seed}"
    (cd "${d}" && eval "$(command "${version}")" >"${W}/out" 2>&1)
    code=$?
    sed -e "s#${d}#.#g" -e "s#${V}#<venv>#g" "${W}/out" | grep -v -E '^\s*$' |
      grep -E -A3 -i 'error|refused|raised|blocked|seeded|cases:|passed|failed|^E ' | head -40
    echo "exit=${code}"
  done
done
rm -rf "${W}"
