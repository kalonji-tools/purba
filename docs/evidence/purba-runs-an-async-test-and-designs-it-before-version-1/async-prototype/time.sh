#!/usr/bin/env bash
# 100 tests a module; hyperfine 1 warmup + 5 runs. Machine: Ultra 9 185H, on mains.
set -euo pipefail
root=/tmp/claude-p-1781
MAIN=/tmp/claude-p-1802/venv-main/bin/purba
PROTO=$root/venv-proto/bin/purba
out=$root/raw/time
rm -rf "$out" && mkdir -p "$out"
cd "$root/suites/time"
export PYTHONPATH=.
hyperfine -N --warmup 1 --runs 5 --export-json "$out/time.json" --export-markdown "$out/time.md" \
  -n main-sync1 "$MAIN test_sync1.py" \
  -n main-sync3 "$MAIN test_sync3.py" \
  -n proto-sync1 "$PROTO test_sync1.py" \
  -n proto-sync3 "$PROTO test_sync3.py" \
  -n proto-async1 "$PROTO test_async1.py" \
  -n proto-bare1 "$PROTO test_bare1.py" \
  -n proto-async3-late "$PROTO test_async3.py" \
  -n proto-async3-early "env PURBA_PROTO_LOOP=early $PROTO test_async3.py" \
  > "$out/hyperfine.log" 2>&1
for q in test_sync1.py test_sync3.py test_async1.py test_bare1.py test_async3.py; do
  "$PROTO" "$q" | tail -n 1 > "$out/summary-$q.txt" || true
done
PURBA_PROTO_LOOP=early "$PROTO" test_async3.py | tail -n 1 > "$out/summary-test_async3.py-early.txt" || true
"$MAIN" test_sync3.py | tail -n 1 > "$out/summary-main-test_sync3.py.txt" || true
