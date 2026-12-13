#!/usr/bin/env bash
# Run the seed of the spec in each version: (a) loguru's reset raises, (b) freezegun's reset
# raises. Each seed runs on a copy of the version, once for the whole version and once for the
# seeded file alone, and redteam.txt keeps the tail of what the runner printed and its exit code.
# $1 = a venv with pytest, oxitest, loguru and freezegun.
set -euo pipefail
V="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1493/
F="$(cd "${H}/.." && pwd)"            # the form: run.py
K="${H}/benchmark"
PY=/home/snregales/.local/share/uv/python/cpython-3.12-linux-x86_64-gnu/bin/python3.12
cmd() { # $1 = the version, $2 = the path to run
  case "$1" in
  pytest) echo "${V}/bin/pytest -q -p no:cacheprovider $2" ;;
  oxitest) echo "${V}/bin/oxitest --color=never $2" ;;
  *) echo "${V}/bin/python run.py $2" ;;
  esac
}
{
  for seed in a b; do
    file=tests/loguru
    [[ "${seed}" == b ]] && file=tests/freezegun
    for v in pytest before top oxitest; do
      w="$(mktemp -d)"
      (cd "${K}/${v}" && tar --exclude=__pycache__ -cf - .) | (cd "${w}" && tar -xf -)
      if [[ "${v}" == before || "${v}" == top ]]; then
        cp "${F}/run.py" "${w}/run.py"
        cp "${F}/rating-1457/rules/cases_none.py" "${w}/cases.py"
      fi
      "${PY}" -I "${H}/ratings/seed.py" "${v}" "${seed}" "${w}"
      for path in tests "${file}"; do
        echo "=== seed ${seed}, ${v}, run ${path}"
        set +e
        out="$(cd "${w}" && $(cmd "${v}" "${path}") 2>&1)"
        code=$?
        set -e
        printf '%s\n' "${out}" | sed "s#${w}#.#g" | grep -v '^\s*$' | tail -n 14
        echo "exit ${code}"
      done
      rm -rf "${w}"
    done
  done
} >"${H}/ratings/redteam.txt"
