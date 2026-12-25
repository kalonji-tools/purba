#!/usr/bin/env bash
# What breaks when one zygote runs cases side by side: each probe runs on the
# release wheel of main c1792f58 and on the prototype wheel with 4 slots.
set -uo pipefail
root=/tmp/claude-p-1802
MAIN=$root/venv-main/bin/purba
PROTO=$root/venv-proto/bin/purba
out=$root/raw/breaks
work=$root/breaks
rm -rf "$work" && mkdir -p "$work" "$out"

run() { # name dir purba slots args...
  local name=$1 dir=$2 bin=$3 slots=$4; shift 4
  local s e
  s=$(date +%s%N)
  (cd "$dir" && PYTHONPATH=. PURBA_PROTO_CASES=$slots "$bin" "$@") > "$out/$name.out" 2> "$out/$name.err"
  local code=$?
  e=$(date +%s%N)
  printf 'exit %d, wall %d ms\n' "$code" $(((e - s) / 1000000)) > "$out/$name.meta"
}

# 1. Stocks: the module that leaves Leaky changed, from tests/stock on main.
git -C /home/snregales/Projects/kalonji-tools/purba archive origin/main tests/stock | tar -x -C "$work"
for v in main proto; do
  rm -rf "$work/stock-$v" && cp -R "$work/tests/stock" "$work/stock-$v"
done
run stock-main "$work/stock-main" "$MAIN" 1 'test_leak.py | test_through.py | test_twin.py'
run stock-proto4 "$work/stock-proto" "$PROTO" 4 'test_leak.py | test_through.py | test_twin.py'

# 2. Output: each test writes three lines, 20 ms apart.
mkdir -p "$work/output" && printf '[tool.purba]\n' > "$work/output/pyproject.toml"
{ printf 'import time\n\n\n'
  for i in 0 1 2 3; do
    printf 'def test_%d() -> None:\n    for line in range(3):\n        print(f"test_%d line {line}", flush=True)\n        time.sleep(0.02)\n    got = 1\n    assert got == 1\n\n\n' "$i" "$i"
  done; } > "$work/output/test_print.py"
run output-main "$work/output" "$MAIN" 1 test_print.py
run output-proto4 "$work/output" "$PROTO" 4 test_print.py

# 3. Order: the first test sleeps 1 s, the 39 after it 50 ms each.
mkdir -p "$work/order" && printf '[tool.purba]\n' > "$work/order/pyproject.toml"
{ printf 'import time\n\n\n'
  printf 'def test_00() -> None:\n    time.sleep(1)\n    got = 1\n    assert got == 1\n\n\n'
  for i in $(seq -w 1 39); do
    printf 'def test_%s() -> None:\n    time.sleep(0.05)\n    got = 1\n    assert got == 1\n\n\n' "$i"
  done; } > "$work/order/test_slow_first.py"
run order-main "$work/order" "$MAIN" 1 test_slow_first.py
run order-proto1 "$work/order" "$PROTO" 1 test_slow_first.py
run order-proto4 "$work/order" "$PROTO" 4 test_slow_first.py

# 4. Replay: a thread is alive at the first of three expectations.
mkdir -p "$work/replay" && printf '[tool.purba]\n' > "$work/replay/pyproject.toml"
printf 'import threading\n\n\ndef test_0() -> None:\n    threading.Thread(target=threading.Event().wait, daemon=True).start()\n    got = 1\n    assert got == 1\n    assert got == 1\n    assert got == 1\n' > "$work/replay/test_replay.py"
run replay-main "$work/replay" "$MAIN" 1 test_replay.py
run replay-proto4 "$work/replay" "$PROTO" 4 test_replay.py

# 5. Interrupt: 8 tests of 3 s; SIGINT after 1 s, to purba's process group as
#    a terminal sends it ("group"), or to purba's own pid alone ("pid").
#    Lists each process of the group left after purba ends, then kills them.
mkdir -p "$work/interrupt" && printf '[tool.purba]\n' > "$work/interrupt/pyproject.toml"
{ printf 'import time\n\n\n'
  for i in $(seq 0 7); do
    printf 'def test_%d() -> None:\n    time.sleep(3)\n    got = 1\n    assert got == 1\n\n\n' "$i"
  done; } > "$work/interrupt/test_slow.py"
#    "twice": two SIGINTs to purba's pid, 100 ms apart; the second exits at once.
for v in group-main:"$MAIN":1 group-proto4:"$PROTO":4 pid-main:"$MAIN":1 pid-proto4:"$PROTO":4 \
  twice-main:"$MAIN":1 twice-proto4:"$PROTO":4; do
  name=${v%%:*}; rest=${v#*:}; bin=${rest%:*}; slots=${rest##*:}
  target=${name%%-*}
  # A background job of a shell with no job control starts with SIGINT ignored.
  (cd "$work/interrupt" && exec setsid env --default-signal=INT PURBA_PROTO_CASES="$slots" "$bin" test_slow.py) > "$out/interrupt-$name.out" 2> "$out/interrupt-$name.err" &
  pid=$!
  sleep 1
  pgid=$(ps -o pgid= -p "$pid" | tr -d ' ')
  ps -o pid,ppid,stat,args -g "$pgid" > "$out/interrupt-$name.before"
  s=$(date +%s%N)
  case $target in
    group) kill -INT -- "-$pgid" ;;
    pid) kill -INT "$pid" ;;
    # main ends within 100 ms of the first, so its second finds no process.
    twice) kill -INT "$pid"; sleep 0.1; kill -INT "$pid" 2>/dev/null || true ;;
  esac
  wait "$pid"; code=$?
  e=$(date +%s%N)
  printf 'exit %d, %d ms from SIGINT to the end of purba\n' "$code" $(((e - s) / 1000000)) > "$out/interrupt-$name.meta"
  sleep 0.2
  ps -o pid,ppid,stat,args -g "$pgid" > "$out/interrupt-$name.after" || true
  pkill -KILL -g "$pgid" 2>/dev/null || true
done

# 6. Stocks again: 20 runs of each, and the count of each summary line, since
#    the outcome of a case beside the one that changes a stock depends on time.
for v in main:"$MAIN":1 proto4:"$PROTO":4; do
  name=${v%%:*}; rest=${v#*:}; bin=${rest%:*}; slots=${rest##*:}
  for i in $(seq 20); do
    rm -rf "$work/stock-repeat" && cp -R "$work/tests/stock" "$work/stock-repeat"
    (cd "$work/stock-repeat" && PYTHONPATH=. PURBA_PROTO_CASES=$slots "$bin" 'test_leak.py | test_through.py | test_twin.py' | grep ' cases: ')
  done | sort | uniq -c > "$out/stock-repeat-$name.txt"
done
