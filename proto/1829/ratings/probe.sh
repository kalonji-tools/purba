#!/usr/bin/env bash
# Run the cashews port of each version with no seed, then with each seed
# alone, in a copy of its folder; print what the runner printed and its exit
# code. $1 = the venv of pytest and oxitest; $2 = the venv of candidate.
set -uo pipefail
H="$(cd "$(dirname "$0")/.." && pwd)" # proto/1829
declare -A cmd=(
  [pytest]="$1/bin/pytest -q -p no:cacheprovider tests/cashews/test_add_prefix.py"
  [oxitest]="$1/bin/oxitest -vv --color=never tests/cashews/test_add_prefix.py"
  [candidate]="$2/bin/purba tests/cashews/test_add_prefix.py"
)
for seed in 0 1 2 3 4 5 6; do
  for v in pytest oxitest candidate; do
    w="$(mktemp -d)"
    (cd "${H}/ports/${v}" && tar --exclude=__pycache__ --exclude=.purba -cf - .) | (cd "${w}" && tar -xf -)
    [[ ${seed} == 0 ]] || "$1/bin/python" -I "${H}/ratings/seed.py" "${w}" "${seed}" "${v}"
    echo "## seed ${seed}, ${v}"
    (cd "${w}" && eval "${cmd[${v}]}" 2>&1) | sed "s#${w}#.#g"
    echo "exit ${PIPESTATUS[0]}"
    echo
    rm -rf "${w}"
  done
done
