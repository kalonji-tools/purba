#!/usr/bin/env bash
# Before any rater runs: seed each breach into a fresh copy of each version of rater 1, run it, and
# print the lines that name it, the count line and the exit code. Rater 1's key is in KEY.txt.
# $1 = the eval folder. Output: redteam.txt.
set -uo pipefail
E="$1"
H="$(cd "$(dirname "$0")" && pwd)"
R="${E}/blind/rater1"
read -r _ nested flat oxitest < <(head -1 "${H}/KEY.txt" | tr '=' ' ' | awk '{print $1, $3, $5, $7}')
for v in "ORIGINAL_pytest pytest" "PORT_${nested} form" "PORT_${flat} form" "PORT_${oxitest} oxitest"; do
  read -r dir which <<<"${v}"
  for seed in 1 2 3; do
    [[ ${which} != form && ${seed} == 1 ]] && continue
    w="$(mktemp -d)"
    (cd "${R}/${dir}" && tar -cf - .) | (cd "${w}" && tar -xf -)
    "${E}/.venv/bin/python" "${H}/seed.py" "${w}" "${which}" "${seed}" || exit 1
    cmd="$(sed -n 3p "${w}/RUN.md")"
    out="$(cd "${w}" && eval "${cmd}" 2>&1)"
    code=$?
    printf '== %s (%s) seed %s  exit %s\n' "${dir}" "${which}" "${seed}" "${code}"
    grep -E 'default|inputs of|create|login_required|passed|══|rror' <<<"${out}" | grep -v -E '✓|PASSED' |
      sed -E "s#${w}#.#g" | cut -c1-220 | head -8
    rm -rf "${w}"
  done
done
