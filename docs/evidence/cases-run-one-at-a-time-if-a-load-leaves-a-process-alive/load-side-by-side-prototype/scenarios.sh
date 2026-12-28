#!/usr/bin/env bash
# Probe for purba #1843: the cases of a module whose load leaves a process alive,
# one at a time and side by side. Each run has a folder and a port of its own, so
# runs do not meet; only the cases of one run do.
#   one   = N=1 | alone = N=4, each test alone | side = N=4, side by side
set -u
R=/tmp/claude-1843-25340d
V=${V:-$R/venv-3.12.15}
REPS=${REPS:-6}
JOBS=${JOBS:-4}
OUT=$R/runs-${TAG:-all}-$(basename "$V")
rm -rf "$OUT" && mkdir -p "$OUT"

# A server that counts what it was asked; `/` adds one and gives the count.
cat >"$OUT/counter.py" <<'PY'
import http.server, sys
COUNT = 0
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        global COUNT
        if self.path == "/":
            COUNT += 1
        self.send_response(200); self.end_headers(); self.wfile.write(str(COUNT).encode())
    def log_message(self, *a): pass
s = http.server.HTTPServer(("127.0.0.1", int(sys.argv[1])), H)
s.serve_forever()
PY

tests() { # $1 = body of each of 8 tests
  for i in 1 2 3 4 5 6 7 8; do printf 'def test_%s():\n%s\n' "$i" "$1"; done
}

module() { # $1 = scenario, $2 = port
  case $1 in
    fixed-port | free-port | replay-port)
      local line="PORT = $2"
      [[ $1 = free-port ]] && line="FREE = socket.socket(); FREE.bind((\"127.0.0.1\", 0)); PORT = FREE.getsockname()[1]; FREE.close()"
      local text; text=$(<"$R/scripts/server-module.txt"); text=${text//@PORT@/$line}; text=${text//@OUT@/$OUT}
      # The load keeps a pipe to its server, so a second expectation gets a replay.
      [[ $1 = replay-port ]] && text=${text/stdout=subprocess.DEVNULL/stdout=subprocess.PIPE}
      printf "%s\n" "$text"
      tests "    time.sleep(0.05)
    got = hit()
    assert got == 1$([[ $1 = replay-port ]] && printf "\n    assert got < 2")" ;;
    fixed-file)
      cat <<'PY'
import subprocess, sys, time
from pathlib import Path
LOG = Path("worker.log"); LOG.unlink(missing_ok=True)
P = subprocess.Popen([sys.executable, "-c",
    "import sys,time\nopen('worker.log','w').write('up\\n')\nfor l in sys.stdin:\n  open('worker.log','a').write(l)\ntime.sleep(60)"],
    stdin=subprocess.PIPE, text=True)
for _ in range(200):
    if LOG.exists() and LOG.read_text(): break
    time.sleep(0.02)
def say(word):
    P.stdin.write(word + "\n"); P.stdin.flush()
    time.sleep(0.05)
    return LOG.read_text().split()
PY
      tests "    got = say('hello')
    assert got == ['up', 'hello']" ;;
    mp-lock)
      cat <<'PY'
import multiprocessing, time
LOCK = multiprocessing.Lock()
PY
      tests "    time.sleep(0.05)
    with LOCK:
        got = 1
    assert got == 1" ;;
  esac
}

one_run() { # scenario mode rep port
  local d=$OUT/$1/$2-$3
  mkdir -p "$d" && module "$1" "$4" >"$d/test_load.py" && printf '[tool.purba]\n' >"$d/pyproject.toml"
  local n=4 side=()
  [[ $2 = one ]] && n=1
  [[ $2 = side ]] && side=(PURBA_PROTO_LOAD_SIDE=1)
  (cd "$d" && env PURBA_PROTO_LOAD=each PURBA_PROTO_CASES=$n "${side[@]}" \
    unshare -rn bash -c 'ip link set lo up && exec "$@"' _ timeout -s INT -k 5 30 "$V/bin/purba" test_load.py >out.txt 2>&1; echo "exit $?" >>out.txt)
}
export -f one_run module tests
export OUT V R

port=$((${PORT0:-21000}))
for s in ${SCENARIOS:-fixed-port free-port replay-port fixed-file mp-lock}; do
  for m in one alone side; do
    for r in $(seq 1 "$REPS"); do
      port=$((port + 1)); echo "$s $m $r $port"
    done
  done
done | shuf --random-source=<(yes) | xargs -P "$JOBS" -L 1 bash -c 'one_run "$@"' _

"$V/bin/python" -VV
for s in ${SCENARIOS:-fixed-port free-port replay-port fixed-file mp-lock}; do
  for m in one alone side; do
    echo "== $s · $m"
    grep -h 'cases\?:' "$OUT/$s/$m"-*/out.txt | sort | uniq -c | sort -rn
    [[ $s = replay-port ]] && for f in "$OUT/$s/$m"-*/loads.txt; do wc -l <"$f"; done | sort | uniq -c | sed 's/$/ loads of the module in the run/'
  done
done
