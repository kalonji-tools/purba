#!/usr/bin/env bash
# cost.sh <perf> <cpu> <name> <purba> [<name> <purba> ...]: the user instructions of three runs of each module, in
# millions, on one core, with each process of the run. A busy machine hardly changes them.
set -euo pipefail
perf=$1 cpu=$2
shift 2
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
export PYTHONDONTWRITEBYTECODE=1
cd "${work}"
echo '[tool.purba]' >pyproject.toml
tests() { # <module> <async, or nothing> <act> <expectations> [<import>]
  printf '%s\n' "${5-import asyncio}" >"$1.py"
  for ((i = 0; i < 100; i++)); do
    printf '\n\n%sdef test_%d() -> None:\n    got = %s\n%s' "$2" "${i}" "$3" "$4" >>"$1.py"
  done
}
one=$'    assert got == 1\n'
three=${one}$'    assert got < 2\n    assert got > 0\n'
tests test_sync '' 'int(asyncio.iscoroutine(1)) + 1' "${one}"
tests test_async 'async ' 'await asyncio.sleep(0, 1)' "${one}"
tests test_sync_three '' 'int(asyncio.iscoroutine(1)) + 1' "${three}"
tests test_async_three 'async ' 'await asyncio.sleep(0, 1)' "${three}"
tests test_sync_three_no_import '' 'int(callable(1)) + 1' "${three}" ''
cat >test_calls.py <<'PY'
def add(a: int, b: int) -> int:
    return a + b


def test_calls() -> None:
    total = 0
    for n in range(300_000):
        total = add(total, n)
    assert total == 44999850000
PY
while (($#)); do
  for module in test_sync test_async test_sync_three test_async_three test_sync_three_no_import \
    test_calls; do
    printf '%s %s' "$1" "${module}"
    for _ in 1 2 3; do
      taskset -c "${cpu}" "${perf}" stat -x, -e cpu_core/instructions/u -o count.txt "$2" "${module}.py" --random-seed 1 >out.txt || true
      awk -F, '/instructions/ { printf " %d", $1 / 1e6 }' count.txt
    done
    printf ' (%s)\n' "$(grep -E '^[0-9]+ cases?' out.txt)"
  done
  shift 2
done
