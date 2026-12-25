#!/usr/bin/env bash
# Second interrupt: 4 tests block SIGINT and SIGTERM, then sleep 5 s, at 4
# cases at once. Two SIGTERMs to purba's pid, at 1 s and 1.5 s. Counts what is
# left of the run, then kills it.
set -uo pipefail
root=/tmp/claude-1812
work=$root/work/second
out=$root/raw/second
mkdir -p "$work" "$out" && printf '[tool.purba]\n' > "$work/pyproject.toml"
{ printf 'import signal\nimport time\n\n\n'
  for i in 0 1 2 3; do
    printf 'def test_deaf_%d() -> None:\n    signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGINT, signal.SIGTERM})\n    time.sleep(5)\n    got = 1\n    assert got == 1\n\n\n' "$i"
  done; } > "$work/test_deaf.py"
probe() { # name bin
  local name=$1 bin=$2
  (cd "$work" && PURBA_PROTO_CASES=4 exec "$bin" test_deaf.py) > "$out/$name.out" 2>&1 &
  local pid=$!
  sleep 1; kill -TERM "$pid"; sleep 0.5; kill -TERM "$pid"
  wait "$pid"; local code=$?
  sleep 0.3
  printf 'exit %d, left %d\n' "$code" "$(pgrep -f "$bin test_deaf.py" | wc -l)" > "$out/$name.meta"
  pkill -9 -f "$bin test_deaf.py" 2>/dev/null; true
}
probe proto1812 "$root/venv/bin/purba"
probe proto1802 /tmp/claude-p-1802/venv-proto/bin/purba
for f in "$out"/*.meta; do echo "== $(basename "$f" .meta): $(cat "$f")"; done
