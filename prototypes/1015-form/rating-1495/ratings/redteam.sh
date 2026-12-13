#!/usr/bin/env bash
# Re-run rater 1's seeded copies, each in a fresh copy with a TMPDIR of its own, under `timeout 30`.
# Print the exit code, each line about a process, the count line, and each process the run left:
# a listener on 60131 or 60231, or the daemon of seed 3 (its argument `r1seed3`). Then end each one
# by its pid. Rater 1's key: alive=K none=Q oxitest=M; the original is O.
# $1 = the eval folder.
set -uo pipefail
E="$1"
R="${E}/blind/rater1/_review"
left() { # each process the run left: its pid, then what it is
  for port in 60131 60231; do
    ss -ltnpH "sport = :${port}" | grep -o 'pid=[0-9]*' | cut -d= -f2 | sed "s/\$/ server-on-${port}/"
  done
  pgrep -f 'r1seed[3]' | sed 's/$/ daemon-of-seed-3/'
}
for d in "${R}"/[OKMQ]_s[123]; do
  name="${d##*/}"
  w="$(mktemp -d -p "${E}" redteam.XXXX)"
  (cd "${d}" && tar --exclude=__pycache__ --exclude=.pytest_cache --exclude=.oxitest_cache -cf - .) | (cd "${w}" && tar -xf -)
  mkdir -p "${w}/tmp"
  case "${name}" in
    M_*) cmd=("${E}/.venv/bin/oxitest" -vv --color=never) ;;
    [KQ]_*) cmd=("${E}/.venv/bin/python" run.py tests) ;;
    *) cmd=("${E}/.venv/bin/pytest" -p no:cacheprovider) ;;
  esac
  # to a file: a leaked process that holds a pipe would keep a `$(…)` waiting
  (cd "${w}" && TMPDIR="${w}/tmp" timeout 30 "${cmd[@]}" >"${w}/out.txt" 2>&1)
  code=$?
  out="$(cat "${w}/out.txt")"
  ended=""
  [[ ${code} == 124 ]] && ended=", did not end in 30 s"
  printf '== %s  exit %s%s\n' "${name}" "${code}" "${ended}"
  grep -E 'process-left-alive|passed|══' <<<"${out}" | grep -v '✓' |
    sed -E "s#${w}#\$W#g; s/pid [0-9]+/pid N/" | sort -u | cut -c1-160 | head -4
  found="$(left | sort -u)"
  labels="$(cut -d' ' -f2 <<<"${found}" | paste -sd' ' || true)"
  [[ -n "${found}" ]] && printf '   left alive: %s\n' "${labels}"
  while read -r p _; do
    [[ -n "${p}" ]] && kill "${p}" 2>/dev/null
  done <<<"${found}"
  sleep 0.3
  rm -rf "${w}"
done
