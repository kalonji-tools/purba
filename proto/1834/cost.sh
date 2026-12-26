#!/usr/bin/env bash
# Cost of each candidate: a module of 200 trivial tests, and a module of 20 tests
# whose load starts a server. Prints the median wall time of REPS runs.
set -u
V=${V:-/tmp/claude-1784-68dc11/venv-proto}; PURBA=$V/bin/purba; REPS=${REPS:-5}
ROOT=/tmp/claude-1784-68dc11/probe/cost; rm -rf "$ROOT"; mkdir -p "$ROOT/trivial" "$ROOT/server"
printf '[tool.purba]\n' | tee "$ROOT/trivial/pyproject.toml" >"$ROOT/server/pyproject.toml"
for i in $(seq 1 200); do printf 'def test_%03d():\n    assert 1 == 1\n' "$i"; done >"$ROOT/trivial/test_trivial.py"
{ cat <<'PY'
import socket, subprocess, sys, time, urllib.request
P = subprocess.Popen([sys.executable, "-m", "http.server", "18301", "--bind", "127.0.0.1"],
                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
with open("pids.txt", "a") as f:
    f.write(f"{P.pid}\n")
for _ in range(200):
    try:
        socket.create_connection(("127.0.0.1", 18301), 0.1).close(); break
    except OSError:
        time.sleep(0.02)
def status():
    return urllib.request.urlopen("http://127.0.0.1:18301/", timeout=2).status
PY
for i in $(seq 1 20); do printf 'def test_%02d():\n    assert status() == 200\n' "$i"; done; } >"$ROOT/server/test_server.py"
now() { local t=$EPOCHREALTIME; echo "${t/,/.}"; }
median() { sort -n | awk '{a[NR]=$1} END{print a[int((NR+1)/2)]}'; }
measure() { # $1 = folder, $2 = mode
  for _ in $(seq 1 "$REPS"); do
    local s; s=$(now)
    ( cd "$ROOT/$1" && PURBA_PROTO_LOAD=$2 timeout -s INT 60 "$PURBA" >last.out 2>&1 )
    awk -v a="$s" -v b="$(now)" 'BEGIN{printf "%.3f\n", b-a}'
    [[ -f "$ROOT/$1/pids.txt" ]] && xargs -r kill -9 <"$ROOT/$1/pids.txt" 2>/dev/null; rm -f "$ROOT/$1/pids.txt"; sleep 1.2
  done | median
}
echo "module            mode     median_s  summary"
for mode in main nothing each; do
  printf 'trivial x200      %-8s %s  %s\n' "$mode" "$(measure trivial "$mode")" "$(tail -1 "$ROOT/trivial/last.out")"
done
for mode in main share each refuse; do
  printf 'server-load x20   %-8s %s  %s\n' "$mode" "$(measure server "$mode")" "$(grep cases: "$ROOT/server/last.out")"
done
