#!/usr/bin/env bash
# cost.sh <bin folder of main> <bin folder of the trial>: the time of one run, each purba in turn; the median of each.
# The test passes beside 0, 100 and 1000 other files, and then its import fails in a tree of 2000 folders.
set -euo pipefail
work=$(mktemp -d); trap 'rm -rf "${work}"' EXIT; export PYTHONHASHSEED=1 PURBA_RANDOM_SEED=1; unset PYTHONPATH
timed() { # <label> <runs> <bins>: the median of the runs of each purba, in the folder of the project
  local label=$1 runs=$2 i bin s e; shift 2
  for ((i = 0; i < runs; i++)); do for bin in "$@"; do
    s=${EPOCHREALTIME/[.,]/}; "${bin}/purba" >/dev/null || true; e=${EPOCHREALTIME/[.,]/}; printf '%s %s\n' "$((e - s))" "${bin}"
  done; done > "${work}/times"
  for bin in "$@"; do
    printf '%-28s %-22s %6s us\n' "${label}" "$(basename "$(dirname "${bin}")")" "$(grep -F " ${bin}" "${work}/times" | cut -d' ' -f1 | sort -n | sed -n "$((runs / 2))p")"
  done
}
for files in 0 100 1000; do
  mkdir -p "${work}/p${files}/tests"; cd "${work}/p${files}"; printf '[tool.purba]\n' > pyproject.toml
  printf 'def test_one() -> None:\n    got = 1\n    assert got == 1\n' > tests/test_a.py
  for ((i = 0; i < files; i++)); do : > "tests/helper_${i}.py"; done
  timed "beside ${files} files" 60 "$@"
done
mkdir -p "${work}/big/tests"; cd "${work}/big"; printf '[tool.purba]\n' > pyproject.toml; printf 'import absent\n\n\ndef test_one() -> None:\n    got = 1\n    assert got == 1\n' > tests/test_a.py
for ((i = 0; i < 2000; i++)); do mkdir -p "data/$((i % 40))/${i}"; for f in a b c d e; do : > "data/$((i % 40))/${i}/${f}.json"; done; done
timed "a missing module, 2000 folders" 40 "$@"
