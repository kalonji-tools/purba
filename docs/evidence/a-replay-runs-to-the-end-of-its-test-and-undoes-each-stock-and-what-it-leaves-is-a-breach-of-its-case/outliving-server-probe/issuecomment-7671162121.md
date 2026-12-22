## Probe: a server that a case starts outlives the run

The question: after `purba` ends, does a server that a case started with `subprocess.Popen` still run, and does it hold its port against a later case?

**Head:** a wheel built with `mise run build` from a clean clone at `3088186f`. Between `3088186f` and the base of this pull request, `f2d35b47`, only `CONTEXT.md` changes:

```
$ git diff --stat 3088186f f2d35b47
 CONTEXT.md | 2 +-
 1 file changed, 1 insertion(+), 1 deletion(-)
```

CPython 3.13.13 (GIL build), Linux 7.3.6. The folder holds `pyproject.toml` with `[tool.purba]`, and `test_server.py`:

```python
import os
import socket
import subprocess
import sys
import time

PORT = 18777


def test_get() -> None:
    proc = subprocess.Popen([sys.executable, "-m", "http.server", str(PORT), "--bind", "127.0.0.1"])
    with open(os.environ["PROBE_PID_FILE"], "w") as f:
        f.write(str(proc.pid))
    time.sleep(0.5)  # the server binds; nothing stops it after the case
    assert proc.poll() is None, "the server runs"


def test_head() -> None:
    s = socket.socket()
    s.bind(("127.0.0.1", PORT))  # a later case that needs the port
    port = s.getsockname()[1]
    s.close()
    assert port == 18777, "the port was free"
```

`probe.sh <venv> <folder>` runs `purba test_server.py`, waits one second after the run ends, and asks the kernel whether the server lives:

```bash
#!/usr/bin/env bash
# Does a server that a case starts with subprocess.Popen outlive the run of purba?
# usage: probe.sh <venv with the purba wheel> <folder with test_server.py>
set -u
VENV=$1
cd "$2"
export PROBE_PID_FILE=$PWD/../server.pid
rm -f "$PROBE_PID_FILE"
echo "\$ purba test_server.py"
"$VENV/bin/purba" test_server.py
echo "exit=$?"
pid=$(cat "$PROBE_PID_FILE")
sleep 1
echo "\$ kill -0 $pid   # one second after the run ended"
if kill -0 "$pid" 2>/dev/null; then echo "server $pid is alive"; else echo "server $pid is gone"; fi
ps -o pid=,cmd= -p "$pid"
kill "$pid" 2>/dev/null
wait 2>/dev/null
```

The probe ran under one command that also asks `ss` whether port 18777 is bound, before and after. Its paths are shortened here:

```
(ss -ltn 2>/dev/null | grep -q ':18777 ' && echo PORT-BUSY || echo port-free) && timeout 60 probe.sh $VENV run 2>&1 | tee out.txt; ss -ltn 2>/dev/null | grep ':18777 ' || echo "port 18777 free after kill"
```

```
port-free
$ purba test_server.py
test_server.py::test_get passed
test_server.py::test_head raised: OSError: [Errno 98] Address already in use
2 cases: 1 passed, 1 raised
rerun 1 raised: purba @.purba/failed.q
exit=4
$ kill -0 1145883   # one second after the run ended
server 1145883 is alive
1145883 /home/snregales/.claude/jobs/6e5a1f96/tmp/1484/venv/bin/python -m http.server 18777 --bind 127.0.0.1
port 18777 free after kill
```

**Result:** the server outlives the run, and the later case cannot bind its port. Port 18777 was free before the run, and free again after the probe ended the server.

Not checked: macOS.

Assisted-by: Claude:claude-opus-5-5
