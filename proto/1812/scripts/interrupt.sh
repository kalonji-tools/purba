#!/usr/bin/env bash
# Interrupt probes: 8 tests of 3 s (4 sync, 4 async), 4 cases at once. One SIGTERM
# (a background job of a script ignores SIGINT, and purba keeps the ignore)

# the processes of the run left after purba ends, then kills them.
set -uo pipefail
root=/tmp/claude-1812
work=$root/work/interrupt
out=$root/raw/interrupt
mkdir -p "$work" "$out" && printf '[tool.purba]\n' > "$work/pyproject.toml"
{ printf 'import asyncio\nimport time\n\n\n'
  for i in 0 1 2 3; do
    printf 'def test_sync_%d() -> None:\n    time.sleep(3)\n    got = 1\n    assert got == 1\n\n\n' "$i"
    printf 'async def test_async_%d() -> None:\n    await asyncio.sleep(3)\n    got = 1\n    assert got == 1\n\n\n' "$i"
  done; } > "$work/test_wait.py"
probe() { # name bin signals
  local name=$1 bin=$2 signals=$3
  (cd "$work" && PURBA_PROTO_ASYNC=1 PURBA_PROTO_CASES=4 PURBA_PROTO_LIMIT_MS=10000 exec "$bin" test_wait.py) > "$out/$name.out" 2>&1 &
  local pid=$! s; s=$(date +%s%N)
  sleep 1
  kill -TERM "$pid"
  [[ $signals == 2 ]] && { sleep 0.3; kill -TERM "$pid"; }
  wait "$pid"; local code=$?
  sleep 0.5
  local left; left=$(pgrep -f "$bin test_wait.py" | wc -l); pgrep -af "$bin test_wait.py" > "$out/$name.left"
  printf 'exit %d, wall %d ms, processes left %d\n' "$code" $((($(date +%s%N) - s) / 1000000)) "$left" > "$out/$name.meta"
  pkill -9 -f "$bin test_wait.py" 2>/dev/null; true
}
probe proto1812-once "$root/venv/bin/purba" 1
probe proto1812-twice "$root/venv/bin/purba" 2
probe proto1802-once /tmp/claude-p-1802/venv-proto/bin/purba 1
probe proto1802-twice /tmp/claude-p-1802/venv-proto/bin/purba 2
for f in "$out"/*.meta; do echo "== $(basename "$f" .meta): $(cat "$f")"; grep -E 'interrupt|cases|unreached' "${f%.meta}.out" | head -12; done
