#!/usr/bin/env bash
# Re-run the raters' load-bearing claims in fresh copies of rater 3's work (K = oxitest, M = the form,
# O = pytest), each with a TMPDIR of its own: during the rating, the form's port kept its dbm file
# in the shared system temporary directory, so three raters' runs could reach one file.
# $1 = the eval folder.
set -uo pipefail
E="$1"
R="${E}/blind/rater3/_review"
W="$(mktemp -d)"
run() { # $1 = folder, $2 = what the claim says
  local d="${W}/$1" out
  mkdir -p "${d}/tmp"
  (cd "${R}/$1" && tar --exclude=__pycache__ --exclude=.oxitest_cache --exclude=.pytest_cache -cf - .) | (cd "${d}" && tar -xf -)
  find "${d}" -maxdepth 1 -name 'test_*.db*' -delete
  case "$1" in
    *_K | *_K_*) out="$(cd "${d}" && TMPDIR="${d}/tmp" "${E}/.venv/bin/oxitest" -vv --color=never 2>&1)" ;;
    *_M | *_M_*) out="$(cd "${d}" && TMPDIR="${d}/tmp" "${E}/.venv/bin/python" run.py tests 2>&1)" ;;
    *) out="$(cd "${d}" && TMPDIR="${d}/tmp" "${E}/.venv/bin/pytest" -p no:cacheprovider 2>&1)" ;;
  esac
  local code=$?
  printf '\n## %s — %s\nexit %s\n' "$1" "$2" "${code}"
  printf '%s\n' "${out}" | grep -E "$3" | sed -E "s#${W}#\$W#g" | head -6
}
run l9a_M "leak (a): the case that overwrote seed fails, names restore's line; later cases blocked" 'left the stock|blocked|══'
run l9a_M "leak (a): the line does not say which key changed" 'seed'
run l9b_M "leak (b): the case fails and names leftover.txt, not the fixture" 'leftover|scratch|══'
run c8_M_nocheck "no Fingerprints: every case refused before the run" 'no Fingerprints|══'
run l9a_K "leak (a): exit 1 comes from the victim; the culprit only in a teardown notice" 'FAIL|teardown|warning|passed|failed'
run l9b_K "leak (b): silent, exit 0" 'leftover|passed|failed'
run c8_K_broken "a broken undo with its check: a warning, exit 0" 'teardown|warning|passed|failed'
run l9a_O "leak (a): ERROR at teardown names the test" 'ERROR|FAILED|passed|failed'
run l9b_O "leak (b): silent, exit 0" 'leftover|passed|failed'
rm -rf "${W}"
