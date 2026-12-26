#!/usr/bin/env bash
# Probe 2 for purba #1784: what a load's server carries across tests and runs, on main.
set -u
V=/tmp/claude-1784-68dc11/venv
PURBA=$V/bin/purba
ROOT=/tmp/claude-1784-68dc11/probe/runs2
rm -rf "$ROOT" && mkdir -p "$ROOT"

# A server that answers GET / with BODY, and GET /hit with the number of hits so far.
cat >"$ROOT/srv.py" <<'EOF'
import http.server, sys
PORT, BODY = int(sys.argv[1]), sys.argv[2]
HITS = 0
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        global HITS
        if self.path == "/hit":
            HITS += 1
            out = str(HITS)
        else:
            out = BODY
        self.send_response(200); self.end_headers(); self.wfile.write(out.encode())
    def log_message(self, *a): pass
http.server.HTTPServer(("127.0.0.1", PORT), H).serve_forever()
EOF

head() { # $1 = port, $2 = body
cat <<EOF
import os, signal, socket, subprocess, sys, time, urllib.request
from pathlib import Path
PORT, BODY = $1, "$2"
with Path("body.log").open("a") as log:
    log.write("body\n")
def up():
    for _ in range(100):
        try:
            socket.create_connection(("127.0.0.1", PORT), 0.1).close(); return True
        except OSError:
            time.sleep(0.05)
    return False
def get(path="/"):
    return urllib.request.urlopen(f"http://127.0.0.1:{PORT}{path}", timeout=2).read().decode()
P = subprocess.Popen([sys.executable, "$ROOT/srv.py", str(PORT), BODY])
with Path("pids.txt").open("a") as f:
    f.write(f"server {P.pid}\n")
assert up()
EOF
}

run() { # $1 = folder, rest = purba arguments
  local d="$ROOT/$1"; shift
  ( cd "$d" && timeout -s INT -k 10 25 "$PURBA" "$@" 2>err.txt; echo "exit $?" )
  sed -n '1,6p' "$d/err.txt"
}

alive() { # $1 = folder
  [[ -f "$ROOT/$1/pids.txt" ]] && while read -r tag pid; do
    if kill -0 "$pid" 2>/dev/null; then echo "   $tag $pid ALIVE"; else echo "   $tag $pid gone"; fi
  done <"$ROOT/$1/pids.txt"
}

reap() { # kills each process that the folder started
  [[ -f "$ROOT/$1/pids.txt" ]] && while read -r _ pid; do kill -9 "$pid" 2>/dev/null; done <"$ROOT/$1/pids.txt"
  return 0
}

setup() { mkdir -p "$ROOT/$1" && printf '[tool.purba]\n' >"$ROOT/$1/pyproject.toml"; }

echo "=================== J: a test's hit reaches the next test"
setup hits
{ head 18201 one; cat <<'EOF'
def test_one_is_the_first_hit():
    assert get("/hit") == "1"
def test_two_is_the_first_hit():
    assert get("/hit") == "1"
EOF
} >"$ROOT/hits/test_hits.py"
run hits test_hits.py; alive hits; reap hits
echo "-- test_two alone:"
run hits test_hits.py::test_two_is_the_first_hit; alive hits; reap hits

echo "=================== K: a run reads the server of the run before it"
setup stale
{ head 18202 one; echo 'def test_body():'; echo '    assert get() == BODY'; } >"$ROOT/stale/test_stale.py"
echo "-- run 1, BODY=one:"; run stale test_stale.py
sed -i 's/PORT, BODY = 18202, "one"/PORT, BODY = 18202, "two"/' "$ROOT/stale/test_stale.py"
grep -n 'PORT, BODY' "$ROOT/stale/test_stale.py"
echo "-- run 2, BODY=two:"; run stale test_stale.py; alive stale; reap stale

echo "=================== G2: a test that ends the load's server with os.kill"
setup kill
{ head 18203 one; cat <<'EOF'
def test_a_kills_it():
    os.kill(P.pid, signal.SIGTERM)
    time.sleep(0.2)
    assert not up() or True
def test_b_gets():
    assert get() == BODY
EOF
} >"$ROOT/kill/test_kill.py"
run kill test_kill.py; alive kill; reap kill

echo "=================== I: what the load's Popen says in a test"
setup poll
{ head 18204 one; cat <<'EOF'
def test_poll_says_alive():
    assert P.poll() is None, f"poll gave {P.poll()!r} and the server answers {get()!r}"
def test_terminate_ends_it():
    P.terminate()
    time.sleep(0.2)
    assert not up(), "the server still answers after P.terminate()"
EOF
} >"$ROOT/poll/test_poll.py"
run poll test_poll.py; alive poll; reap poll

echo "=================== M: a later module binds the port of a load's server"
setup later
{ head 18205 one; echo 'def test_first_module():'; echo '    assert get() == BODY'; } >"$ROOT/later/test_a_first.py"
cat >"$ROOT/later/test_b_later.py" <<'EOF'
import socket
def test_binds_its_port():
    s = socket.socket(); s.bind(("127.0.0.1", 18205)); s.close()
EOF
run later test_a_first.py test_b_later.py; alive later; reap later
