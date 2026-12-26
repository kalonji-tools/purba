#!/usr/bin/env bash
# multiprocessing at load under CPython 3.14's default start method, forkserver:
# D (a process, not a daemon), E (a daemon), N (a Lock), under each candidate.
set -u
V=${V:-/tmp/claude-1784-68dc11/venv-proto-314}; PURBA=$V/bin/purba
PY_EXE=$(readlink -f "$V/bin/python")
ROOT=/tmp/claude-1784-68dc11/probe/py314; rm -rf "$ROOT"; mkdir -p "$ROOT"
header() { cat <<PY
import multiprocessing, os, time
from pathlib import Path
def note(tag, pid):
    with Path("pids.txt").open("a") as f:
        f.write(f"{tag} {pid}\n")
def sleeper():
    time.sleep(300)
PY
}
tests() { printf 'def test_one():\n    assert 1 == 1\ndef test_two():\n    assert 1 == 1\n'; }
mk() { mkdir -p "$ROOT/$1" && printf '[tool.purba]\n' >"$ROOT/$1/pyproject.toml" && cat >"$ROOT/$1/test_$1.py"; }
{ header; echo 'M = multiprocessing.Process(target=sleeper); M.start(); note("mp", M.pid)'; tests; } | mk mp_nondaemon
{ header; echo 'M = multiprocessing.Process(target=sleeper, daemon=True); M.start(); note("mp", M.pid)'; tests; } | mk mp_daemon
{ header; echo 'L = multiprocessing.Lock()'; tests; } | mk mp_lock
for mode in main share each refuse; do
  echo "######## $mode"
  for s in mp_nondaemon mp_daemon mp_lock; do
    echo "== $s"
    ( cd "$ROOT/$s" && rm -f pids.txt && PURBA_PROTO_LOAD=$mode timeout -s INT -k 5 15 "$PURBA" "test_$s.py" 2>&1 | sed 's#/home/snregales/.local/share/uv/python/cpython-3.14.4-linux-x86_64-gnu/bin/python3.14#PY#g; s#/tmp/claude-1784-68dc11/venv-proto-314/bin/python3.14#PY#g' | grep -v '^\s*$' | head -8; echo "exit ${PIPESTATUS[0]}" )
    sleep 0.3
    # what is alive and was started by this module: its noted pids, and helpers of multiprocessing
    [[ -f "$ROOT/$s/pids.txt" ]] && while read -r t p; do kill -0 "$p" 2>/dev/null && echo "   $t $p ALIVE" && kill -9 "$p"; done <"$ROOT/$s/pids.txt"
    # helpers of multiprocessing: a process whose executable is the 3.14 Python, and whose arguments name forkserver or resource_tracker
    for d in /proc/[0-9]*; do
      [[ "$(readlink -f "$d/exe" 2>/dev/null)" == "$PY_EXE" ]] || continue
      a=$(tr '\0' ' ' <"$d/cmdline" 2>/dev/null)
      case $a in *forkserver*|*resource_tracker*) echo "   helper ALIVE: ${a:0:110}"; kill -9 "${d#/proc/}" ;; esac
    done
  done
done
