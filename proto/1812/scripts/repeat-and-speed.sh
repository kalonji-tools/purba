#!/usr/bin/env bash
# K1: the mixed folder (sync, async, 5 hangs at a 1 s limit) 10 times at N = 1,
# 4, 16; counts the distinct outputs. Stock: main's tests/stock 20 times at
# N = 4. Speed: 960 trivial tests in 4 modules, and 240 trivial async tests,
# 5 runs each, median wall time.
set -uo pipefail
root=/tmp/claude-1812
B=$root/venv/bin/purba
out=$root/raw/repeat
mkdir -p "$out"
cd "$root/work/joint"
for n in 1 4 16; do
  for i in $(seq 1 10); do
    PURBA_PROTO_ASYNC=1 PURBA_PROTO_LIMIT_MS=1000 PURBA_PROTO_GRACE_MS=500 PURBA_PROTO_CASES=$n "$B" test_mixed.py > "$out/mixed-n$n-$i.out" 2>&1
  done
  echo "mixed N=$n: $(cat "$out"/mixed-n$n-*.out | sha1sum | cut -c1-8) · distinct outputs: $(for f in "$out"/mixed-n$n-*.out; do sha1sum < "$f"; done | sort -u | wc -l)"
done
echo "mixed N=1 vs 4 vs 16 same output: $(for n in 1 4 16; do sha1sum < "$out/mixed-n$n-1.out"; done | sort -u | wc -l) distinct"
work=$root/work/stock
rm -rf "$work" && mkdir -p "$work"
git -C /home/snregales/Projects/kalonji-tools/purba archive origin/main tests/stock | tar -x -C "$work"
cd "$work/tests/stock"
for i in $(seq 1 20); do
  PURBA_PROTO_CASES=4 "$B" 'test_leak.py | test_through.py | test_twin.py' 2>&1 | tail -2 | head -1
done | sort | uniq -c > "$out/stock-n4.txt"
for i in $(seq 1 5); do PURBA_PROTO_CASES=1 "$B" 'test_leak.py | test_through.py | test_twin.py' 2>&1 | tail -2 | head -1; done | sort | uniq -c > "$out/stock-n1.txt"
echo "stock N=4, 20 runs:"; cat "$out/stock-n4.txt"; echo "stock N=1, 5 runs:"; cat "$out/stock-n1.txt"
work=$root/work/speed
mkdir -p "$work/trivial" "$work/async"
printf '[tool.purba]\n' > "$work/trivial/pyproject.toml"; printf '[tool.purba]\n' > "$work/async/pyproject.toml"
for m in 0 1 2 3; do
  for t in $(seq -w 0 239); do printf 'def test_%s() -> None:\n    got = 1\n    assert got == 1\n\n\n' "$t"; done > "$work/trivial/test_m$m.py"
done
{ printf 'import asyncio\n\n\n'; for t in $(seq -w 0 239); do printf 'async def test_%s() -> None:\n    await asyncio.sleep(0)\n    got = 1\n    assert got == 1\n\n\n' "$t"; done; } > "$work/async/test_a.py"
for t in $(seq -w 0 239); do printf 'def test_%s() -> None:\n    got = 1\n    assert got == 1\n\n\n' "$t"; done > "$work/async/test_s.py"
med() { sort -n | sed -n 3p; }
timeit() { # label dir bin env... -- args
  local label=$1 dir=$2 bin=$3; shift 3
  local envs=(); while [[ $1 != -- ]]; do envs+=("$1"); shift; done; shift
  local ms; ms=$(for i in 1 2 3 4 5; do s=$(date +%s%N); (cd "$dir" && env "${envs[@]}" "$bin" "$@" > /dev/null 2>&1); echo $((($(date +%s%N) - s) / 1000000)); done | med)
  printf '%-44s %6d ms\n' "$label" "$ms"
}
P02=/tmp/claude-p-1802/venv-proto/bin/purba
MAIN=/tmp/claude-p-1802/venv-main/bin/purba
echo "speed, median of 5:"
timeit "960 trivial · main" "$work/trivial" "$MAIN" X=1 -- .
timeit "960 trivial · 1802 commit N=4" "$work/trivial" "$P02" PURBA_PROTO_CASES=4 -- .
timeit "960 trivial · joint N=4, no limit" "$work/trivial" "$B" PURBA_PROTO_CASES=4 -- .
timeit "960 trivial · joint N=4, limit 10 s" "$work/trivial" "$B" PURBA_PROTO_CASES=4 PURBA_PROTO_LIMIT_MS=10000 -- .
timeit "960 trivial · joint N=16, limit 10 s" "$work/trivial" "$B" PURBA_PROTO_CASES=16 PURBA_PROTO_LIMIT_MS=10000 -- .
timeit "240 sync · joint N=1" "$work/async" "$B" PURBA_PROTO_ASYNC=1 -- test_s.py
timeit "240 async · joint N=1" "$work/async" "$B" PURBA_PROTO_ASYNC=1 -- test_a.py
timeit "240 async · joint N=1, asyncio held" "$work/async" "$B" PURBA_PROTO_ASYNC=1 PURBA_PROTO_HOLD_ASYNCIO=1 -- test_a.py
timeit "240 async · joint N=4, asyncio held" "$work/async" "$B" PURBA_PROTO_ASYNC=1 PURBA_PROTO_HOLD_ASYNCIO=1 PURBA_PROTO_CASES=4 -- test_a.py
