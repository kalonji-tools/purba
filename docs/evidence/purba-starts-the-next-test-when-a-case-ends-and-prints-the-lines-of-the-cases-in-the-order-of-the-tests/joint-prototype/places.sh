#!/usr/bin/env bash
# Places and replays: the first test sleeps 1 s and the 39 after it 50 ms
# (from the side-by-side prototype); a test whose thread is alive at the first
# of three expectations, which purba replays. Timebox-1 wheel (fixed places
# k mod N) against the current one (first free place, a pipe of places).
set -uo pipefail
root=/tmp/claude-1812
T1=$root/venv-t1/bin/purba
B=$root/venv/bin/purba
W=$root/work/places
mkdir -p "$W/order" "$W/replay"
printf '[tool.purba]\n' > "$W/order/pyproject.toml"; printf '[tool.purba]\n' > "$W/replay/pyproject.toml"
{ printf 'import time\n\n\n'
  printf 'def test_00() -> None:\n    time.sleep(1)\n    got = 1\n    assert got == 1\n\n\n'
  for i in $(seq -w 1 39); do printf 'def test_%s() -> None:\n    time.sleep(0.05)\n    got = 1\n    assert got == 1\n\n\n' "$i"; done; } > "$W/order/test_slow_first.py"
{ printf 'import threading\nimport time\n\n\n'
  printf 'def test_replayed() -> None:\n    threading.Thread(target=threading.Event().wait, daemon=True).start()\n    got = 1\n    assert got == 1\n    assert got == 1\n    assert got == 1\n\n\n'
  for i in 1 2 3 4 5 6; do printf 'def test_%d() -> None:\n    time.sleep(0.1)\n    got = 1\n    assert got == 1\n\n\n' "$i"; done; } > "$W/replay/test_replay.py"
med() { sort -n | sed -n 3p; }
t() { local label=$1 dir=$2; shift 2; printf '%-40s %6s ms\n' "$label" "$(for i in 1 2 3 4 5; do s=$(date +%s%N); (cd "$dir" && env "$@" > /dev/null 2>&1); echo $((($(date +%s%N) - s) / 1000000)); done | med)"; }
echo "## slow first test, median of 5"
t "fixed places, N=1" "$W/order" PURBA_PROTO_CASES=1 "$T1" test_slow_first.py
t "fixed places k mod N, N=4" "$W/order" PURBA_PROTO_CASES=4 "$T1" test_slow_first.py
t "first free place, N=4" "$W/order" PURBA_PROTO_CASES=4 "$B" test_slow_first.py
t "first free place, N=16" "$W/order" PURBA_PROTO_CASES=16 "$B" test_slow_first.py
echo "## replay at N=4"
for v in t1:"$T1" now:"$B"; do
  echo "-- ${v%%:*}"; (cd "$W/replay" && PURBA_PROTO_CASES=4 timeout 30 ${v#*:} test_replay.py 2>&1 | tail -4); echo "exit ${PIPESTATUS[0]}"
done
echo "-- now, N=1"; (cd "$W/replay" && PURBA_PROTO_CASES=1 "$B" test_replay.py 2>&1 | tail -3)
cmp -s <(cd "$W/replay" && PURBA_PROTO_CASES=1 "$B" test_replay.py 2>&1) <(cd "$W/replay" && PURBA_PROTO_CASES=4 "$B" test_replay.py 2>&1) && echo "replay folder: N=4 output = N=1" || echo "replay folder: N=4 output DIFFERS from N=1"
