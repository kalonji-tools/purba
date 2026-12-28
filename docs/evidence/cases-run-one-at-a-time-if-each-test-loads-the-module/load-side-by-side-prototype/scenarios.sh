#!/usr/bin/env bash
# Probe for purba #1857: the cases of a module whose load leaves a thread, a file
# or a shared mapping, one at a time and side by side. 8 tests a run.
#   one = N=1 | alone = N=4, each test alone | side = N=4, side by side
# Each run has a folder and a network namespace of its own, so only the cases of
# one run can meet. Usage: V=<venv> scenarios.sh
set -u
R=/tmp/claude-1857-25340d
V=${V:-$R/venv-3.12.15}
REPS=${REPS:-6}
JOBS=${JOBS:-6}
OUT=$R/runs-${TAG:-}$(basename "$V")
ALL="thread-memory thread-server thread-file file-read file-log file-sqlite file-flock file-temp file-loop file-port map-anon map-file map-lock loop-and-rewrite port-replay"
SCENARIOS=${SCENARIOS:-$ALL}
rm -rf "$OUT" && mkdir -p "$OUT"

tests() { # $1 = body of each of 8 tests; @N@ = its number
  for i in 1 2 3 4 5 6 7 8; do printf 'def test_%s():\n%s\n' "$i" "${1//@N@/$i}"; done
}

module() { # $1 = scenario
  printf 'import time\nfrom pathlib import Path\nwith open("loads.txt", "a") as _f:\n    _f.write("load\\n")\n'
  case $1 in
    thread-memory)
      cat <<'PY'
import queue, threading
ASK, GOT = queue.Queue(), []
def work():
    while True:
        GOT.append(ASK.get()); ASK.task_done()
threading.Thread(target=work, daemon=True).start()
PY
      tests '    ASK.put(1); ASK.join(); time.sleep(0.05)
    assert GOT == [1]' ;;
    thread-server)
      cat <<'PY'
import http.server, threading, urllib.request
HITS = []
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        HITS.append(1); self.send_response(200); self.end_headers(); self.wfile.write(str(len(HITS)).encode())
    def log_message(self, *a): pass
S = http.server.ThreadingHTTPServer(("127.0.0.1", 18080), H)
threading.Thread(target=S.serve_forever, daemon=True).start()
PY
      tests '    got = urllib.request.urlopen("http://127.0.0.1:18080/").read(); time.sleep(0.05)
    assert got == b"1"' ;;
    thread-file)
      cat <<'PY'
import queue, threading
from pathlib import Path
ASK, LOG = queue.Queue(), Path("app.log"); LOG.write_text("")
def work():
    while True:
        line = ASK.get()
        with LOG.open("a") as out: out.write(line + "\n")
        ASK.task_done()
threading.Thread(target=work, daemon=True).start()
PY
      tests '    ASK.put("mine"); ASK.join(); time.sleep(0.05)
    got = LOG.read_text()
    assert got == "mine\n"' ;;
    file-read)
      printf 'DATA = open("data.txt")\n'
      tests '    got = DATA.readline(); time.sleep(0.05)
    assert got == "a\n"' ;;
    file-log)
      printf 'LOG = open("app.log", "w")\n'
      tests '    LOG.write("mine @N@\n"); LOG.flush(); time.sleep(0.05)
    got = Path("app.log").read_text()
    assert got == "mine @N@\n"' ;;
    file-sqlite)
      cat <<'PY'
import sqlite3
DB = sqlite3.connect("test.db")
DB.executescript("DROP TABLE IF EXISTS row; CREATE TABLE row (name TEXT);")
PY
      tests '    DB.execute("INSERT INTO row VALUES (1)"); DB.commit(); time.sleep(0.05)
    got = DB.execute("SELECT count(*) FROM row").fetchone()[0]
    assert got == 1' ;;
    file-flock)
      printf 'import fcntl\nLOCK = open("app.lock", "w")\nfcntl.flock(LOCK, fcntl.LOCK_EX | fcntl.LOCK_NB)\n'
      tests '    time.sleep(0.05)
    got = LOCK.closed
    assert got == False' ;;
    file-temp)
      printf 'import tempfile\nTMP = tempfile.TemporaryFile("w+")\n'
      tests '    TMP.write("mine"); TMP.seek(0); time.sleep(0.05)
    got = TMP.read()
    assert got == "mine"' ;;
    file-loop)
      printf 'import asyncio\nLOOP = asyncio.new_event_loop()\n'
      tests '    got = LOOP.run_until_complete(asyncio.sleep(0.05, 1))
    assert got == 1' ;;
    file-port)
      printf 'import socket\nS = socket.socket(); S.bind(("127.0.0.1", 18080)); S.listen()\n'
      tests '    time.sleep(0.05)
    got = S.getsockname()[1]
    assert got == 18080' ;;
    port-replay)
      printf 'import socket\nS = socket.socket(); S.bind(("127.0.0.1", 18080)); S.listen()\n'
      tests '    time.sleep(0.05)
    got = S.getsockname()[1]
    assert got == 18080
    assert got < 20000' ;;
    map-anon)
      printf 'import mmap\nM = mmap.mmap(-1, 4096)\n'
      tests '    M[0] += 1; time.sleep(0.05)
    got = M[0]
    assert got == 1' ;;
    map-file)
      cat <<'PY'
import mmap
with open("map.bin", "wb") as _f:
    _f.write(bytes(4096))
with open("map.bin", "r+b") as _f:
    M = mmap.mmap(_f.fileno(), 4096)
PY
      tests '    M[0] += 1; time.sleep(0.05)
    got = M[0]
    assert got == 1' ;;
    map-lock)
      printf 'import multiprocessing\nLOCK = multiprocessing.Lock()\n'
      tests '    with LOCK:
        time.sleep(0.05); got = 1
    assert got == 1' ;;
    loop-and-rewrite)
      # What it leaves is its own; what its top level writes again is not.
      cat <<'PY'
import asyncio
with open("rows.csv", "w") as _f:
    for _i in range(20000):
        _f.write(f"{_i},{_i * 2}\n")
LOOP = asyncio.new_event_loop()
PY
      tests '    LOOP.run_until_complete(asyncio.sleep(0.05))
    got = len(Path("rows.csv").read_text().splitlines())
    assert got == 20000' ;;
  esac
}

one_run() { # scenario mode rep
  local d=$OUT/$1/$2-$3 n=4 side=()
  mkdir -p "$d" && module "$1" >"$d/test_load.py" && printf '[tool.purba]\n' >"$d/pyproject.toml"
  printf 'a\nb\n' >"$d/data.txt"
  [[ $2 = one ]] && n=1
  [[ $2 = side ]] && side=(PURBA_PROTO_LOAD_SIDE=1)
  (cd "$d" && env PURBA_PROTO_LOAD=each PURBA_PROTO_CASES=$n "${side[@]}" \
    unshare -rn bash -c 'ip link set lo up && exec "$@"' _ timeout -s INT -k 5 30 "$V/bin/purba" test_load.py >out.txt 2>&1; echo "exit $?" >>out.txt)
}
export -f one_run module tests
export OUT V R

for s in $SCENARIOS; do for m in one alone side; do for r in $(seq "$REPS"); do echo "$s $m $r"; done; done; done |
  shuf --random-source=<(yes) | xargs -P "$JOBS" -L 1 bash -c 'one_run "$@"' _

"$V/bin/python" -VV
for s in $SCENARIOS; do
  for m in one alone side; do
    echo "== $s · $m · loads $(for d in "$OUT/$s/$m"-*; do wc -l <"$d/loads.txt"; done | sort -n | uniq -c | awk '{printf "%s×%s ", $1, $2}')"
    grep -h 'cases\?:\|^exit 1[2-9]' "$OUT/$s/$m"-*/out.txt | sort | uniq -c | sort -rn
  done
done
