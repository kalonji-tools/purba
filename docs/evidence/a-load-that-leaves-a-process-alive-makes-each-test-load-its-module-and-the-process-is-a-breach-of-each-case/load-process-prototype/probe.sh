#!/usr/bin/env bash
# Probe for purba #1784: what main does with a process that a module's load leaves alive.
# Each scenario runs in its own folder. A started process appends "<tag> <pid>" to pids.txt;
# the load appends "body" to body.log, so the number of loads shows.
set -u
V=${V:-/tmp/claude-1784-68dc11/venv}
PY=$V/bin/python
PURBA=$V/bin/purba
ROOT=/tmp/claude-1784-68dc11/probe/runs
rm -rf "$ROOT" && mkdir -p "$ROOT"

# The common head of each module: a server on PORT, and a wait until it answers.
head() { # $1 = port
cat <<EOF
import atexit, os, socket, subprocess, sys, threading, time, urllib.request
from pathlib import Path
PORT = $1
with Path("body.log").open("a") as log:
    log.write(f"body {os.getpid()}\n")
def note(tag, pid):
    with Path("pids.txt").open("a") as f:
        f.write(f"{tag} {pid}\n")
def up():
    for _ in range(100):
        try:
            socket.create_connection(("127.0.0.1", PORT), 0.1).close()
            return True
        except OSError:
            time.sleep(0.05)
    return False
def get():
    return urllib.request.urlopen(f"http://127.0.0.1:{PORT}/", timeout=2).status
def server(**kw):
    p = subprocess.Popen([sys.executable, "-m", "http.server", str(PORT), "--bind", "127.0.0.1"],
                         stdout=kw.pop("stdout", subprocess.DEVNULL), stderr=subprocess.DEVNULL, **kw)
    note("server", p.pid)
    return p
EOF
}

tests_get() {
cat <<'EOF'
def test_one_gets():
    assert get() == 200
def test_two_gets():
    assert get() == 200
EOF
}

scenario() { # $1 = name; module on stdin
  local d="$ROOT/$1"
  mkdir -p "$d" && cat >"$d/test_$1.py"
  printf '[tool.purba]\n' >"$d/pyproject.toml"
  echo "=================== $1"
  ( cd "$d" && s=${EPOCHREALTIME/,/.}; timeout -s INT -k 10 25 "$PURBA" "test_$1.py" >out.txt 2>err.txt; e=$?
    echo "exit $e, wall $(awk -v a="$s" -v b="${EPOCHREALTIME/,/.}" 'BEGIN{printf "%.2f", b-a}') s" >>out.txt )
  sleep 0.5
  cat "$d/out.txt"; sed -n '1,12p' "$d/err.txt"
  echo "-- loads: $(grep -c body "$d/body.log" 2>/dev/null)"
  echo "-- started processes, after the run:"
  [[ -f "$d/pids.txt" ]] && while read -r tag pid; do
    if kill -0 "$pid" 2>/dev/null; then
      echo "   $tag $pid ALIVE ppid=$(ps -o ppid= -p "$pid" | tr -d ' ') ($(ps -o comm= -p "$(ps -o ppid= -p "$pid" | tr -d ' ')"))"
      kill -9 "$pid" 2>/dev/null
    else
      echo "   $tag $pid gone"
    fi
  done <"$d/pids.txt"
}

# A: the load starts a server, and keeps nothing else.
{ head 18101; echo 'P = server(); assert up()'; tests_get; } | scenario popen

# B: as A, and the load registers the server's end in atexit.
{ head 18102; echo 'P = server(); assert up(); atexit.register(P.terminate)'; tests_get; } | scenario popen_atexit

# C: the load reads the server's output on a pipe, so a descriptor stays.
{ head 18103; echo 'P = server(stdout=subprocess.PIPE); assert up()'; tests_get; } | scenario popen_pipe

# D: the load starts a multiprocessing.Process that is not a daemon.
{ head 18104; cat <<'EOF'
import multiprocessing
def serve():
    import http.server
    http.server.HTTPServer(("127.0.0.1", PORT), http.server.SimpleHTTPRequestHandler).serve_forever()
if __name__ != "__main__":
    M = multiprocessing.Process(target=serve); M.start(); note("mp", M.pid); assert up()
EOF
tests_get; } | scenario mp_nondaemon

# E: as D, a daemon.
{ head 18105; cat <<'EOF'
import multiprocessing
def serve():
    import http.server
    http.server.HTTPServer(("127.0.0.1", PORT), http.server.SimpleHTTPRequestHandler).serve_forever()
M = multiprocessing.Process(target=serve, daemon=True); M.start(); note("mp", M.pid); assert up()
EOF
tests_get; } | scenario mp_daemon

# F: the load double forks a server that keeps every inherited descriptor.
{ head 18106; cat <<'EOF'
import http.server
r, w = os.pipe()
pid = os.fork()
if pid == 0:
    os.setsid()
    if os.fork() == 0:
        note("grandchild", os.getpid())
        http.server.HTTPServer(("127.0.0.1", PORT), http.server.SimpleHTTPRequestHandler).serve_forever()
    os._exit(0)
os.close(r); os.close(w)
os.waitpid(pid, 0)
assert up()
EOF
tests_get; } | scenario double_fork

# G: the first test ends the server that the load started; the second needs it.
{ head 18107; cat <<'EOF'
P = server(); assert up()
def test_a_stops_it():
    P.terminate(); P.wait()
    assert P.returncode is not None
def test_b_gets():
    assert get() == 200
EOF
} | scenario test_kills

# H: the load also leaves a daemon thread alive, so each test loads the module.
{ head 18108; cat <<'EOF'
threading.Thread(target=time.sleep, args=(300,), daemon=True).start()
P = server(); assert up()
EOF
tests_get; } | scenario thread_and_popen
