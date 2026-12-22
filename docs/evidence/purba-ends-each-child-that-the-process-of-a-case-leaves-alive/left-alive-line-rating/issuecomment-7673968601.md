## Probe: activesoup's `tests/test_forms.py`, and a case that leaves a `multiprocessing.Process` alive

The person picked activesoup's [`tests/test_forms.py`](https://github.com/jelford/activesoup/blob/3ae6c8301222824bb4fed151e8ca77ebebbbac66/tests/test_forms.py) at `3ae6c830` as the second port. Each of its 5 tests takes the fixture `localwebserver` ([`conftest.py` L135-L140](https://github.com/jelford/activesoup/blob/3ae6c8301222824bb4fed151e8ca77ebebbbac66/tests/conftest.py#L135-L140)). The fixture starts a Flask server in a `multiprocessing.Process` that is not a daemon, on the fixed port 60123 ([L105-L119](https://github.com/jelford/activesoup/blob/3ae6c8301222824bb4fed151e8ca77ebebbbac66/tests/conftest.py#L105-L119)). It stops the server by `terminate()` and `join()` ([L121-L123](https://github.com/jelford/activesoup/blob/3ae6c8301222824bb4fed151e8ca77ebebbbac66/tests/conftest.py#L121-L123)), through a finalizer and through `atexit`. activesoup is under the MIT license.

The probe ran on Linux 7.3.6. pytest and the 1015 runner ran on CPython 3.12.15, with pytest 9.2.0, Flask 3.1.3, and activesoup 0.3.1 from a clone at `3ae6c830`. Its pin `typing_extensions ^3.10` installs 3.10.0.2. Main ran a wheel built from `3088186f`, on CPython 3.13.13. No file of code changed from `3088186f` to `61b2e5e8`.

| what runs | the runner | outcome |
|---|---|---|
| `test_forms.py` as it is | pytest | 5 passed. No process holds port 60123 after the run. |
| `test_forms.py`, where each case builds its own server and nothing stops it | pytest | 5 passed. The run is still alive after 10 s. |
| a case that leaves a `multiprocessing.Process` alive, then a case that binds its port | main | No line. The run is still alive after 10 s. |
| the same two cases | the 1015 runner at `e3fdfd67` | The first passes. The second fails on `OSError: [Errno 98] Address already in use`. The run ends, and the server outlives it. |
| the same two cases, with `daemon=True` | main | 2 passed. No process holds the port after the run. |

- In the second row, cases 2 to 5 reach the server of case 1. The server of each of them prints `Address already in use` and ends.
- When a process ends, `multiprocessing` joins each child that is not a daemon ([`util.py` L420-L428 at `v3.13.13`](https://github.com/python/cpython/blob/v3.13.13/Lib/multiprocessing/util.py#L420-L428)). In the second row, pytest's process waits on the server of case 1 (`do_wait`). In the third row, the process of the case waits on its server (`do_wait`), so the case's line does not print. With `daemon=True`, `multiprocessing` ends the server instead, and the run ends.
- On main, the process of a test runs the test's `atexit` functions after the test returns ([each test runs in a process of its own, L39](https://github.com/kalonji-tools/purba/blob/61b2e5e8/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L39)). The 1015 runner ends the process of a case by `os._exit(0)` ([`run.py` L2761](https://github.com/kalonji-tools/purba/blob/e3fdfd67/prototypes/1015-form/run.py#L2761)), so no `atexit` function runs there.
- [The status comment on #1487](https://github.com/kalonji-tools/purba/issues/1487#issuecomment-7670515889) says: "The check runs after the undo of each stock and after the case's `atexit` functions." On main, a case that leaves a `multiprocessing.Process` that is not a daemon does not reach that check.

<details><summary><code>probe-all.sh</code></summary>

```bash
#!/usr/bin/env bash
# Probe for #1495. Usage: probe-all.sh <dir> <main-purba> <run.py>
#   <dir>/src/activesoup  a clone of jelford/activesoup at 3ae6c830
#   <dir>/p4/test_mp.py   a case that leaves a multiprocessing.Process alive (below)
#   <main-purba>          the purba of a wheel built from main at 3088186f, on CPython 3.13.13
#   <run.py>              the runner of the 1015 form at e3fdfd67
# A run that is still alive after 10 s is reported, then each of its processes is
# ended by its exact pid.
set -uo pipefail
D=$1 PURBA=$2 RUNPY=$3
SRC=$D/src/activesoup V=$D/venv

listeners() { ss -ltnpH "sport = :$1" | grep -o 'pid=[0-9]*' | cut -d= -f2 | sort -u | tr '\n' ' ' || true; }
tree() { echo "$1"; for c in $(ps -o pid= --ppid "$1" 2>/dev/null); do tree "$c"; done; }
probe() {  # probe <label> <dir> <port> <command...>
  local label=$1 dir=$2 port=$3; shift 3
  echo "=== $label   (port $port before: [$(listeners "$port")])"
  rm -rf "$dir/.purba"
  (cd "$dir" && exec "$@") > "$D/$label.out" 2>&1 &
  local pid=$! start=$SECONDS
  for _ in $(seq 1 100); do kill -0 "$pid" 2>/dev/null || break; sleep 0.1; done
  if kill -0 "$pid" 2>/dev/null; then
    echo "the run is still alive after 10 s; its processes (pid ppid stat wchan args):"
    local all; all=$(tree "$pid")
    for p in $all; do printf '  %s\n' "$(ps -o pid=,ppid=,stat=,wchan:22=,args= -p "$p" 2>/dev/null | cut -c1-95)"; done
    echo "port $port: [$(listeners "$port")]"
    echo "its output so far:"; grep -vE '^\s*$' "$D/$label.out" | grep -E "$FILTER" | sed 's/^/  | /'
    kill $all 2>/dev/null; sleep 0.5; kill -9 $all 2>/dev/null; wait "$pid" 2>/dev/null
    echo "the probe ended each process of the run"
  else
    wait "$pid"; local rc=$?
    echo "the run ended by itself in $((SECONDS - start)) s, exit $rc; its output:"
    grep -vE '^\s*$' "$D/$label.out" | grep -E "$FILTER" | sed 's/^/  | /'
    local left; left=$(listeners "$port")
    echo "port $port after the run: [$left]"
    for p in $left; do printf '  alive: %s\n' "$(ps -o pid=,etime=,args= -p "$p" | cut -c1-95)"; kill "$p"; done
  fi
  sleep 0.5
  echo "port $port at the end: [$(listeners "$port")]"
}

echo "--- 1. install"
[ -d "$V" ] || uv venv -q --python 3.12.15 "$V"
uv pip install -q --python "$V/bin/python" pytest flask requests-mock "$SRC"
"$V/bin/python" -c 'import sys, importlib.metadata as m; print("python", sys.version.split()[0], *(f"| {p} {m.version(p)}" for p in ("pytest", "flask", "typing_extensions", "activesoup")))'

FILTER='passed|failed|PASSED|FAILED|Address already in use'
echo "--- 2. pytest, the file as it is"
probe pytest-as-is "$SRC" 60123 "$V/bin/python" -m pytest -p no:cacheprovider -q --no-header -rA tests/test_forms.py

L=$D/leak
rm -rf "$L" && cp -r "$SRC" "$L"
sed -i 's/@pytest.fixture(scope="session")/@pytest.fixture()/; /request.addfinalizer(lws.stop)/d; /atexit.register(self.stop)/d' "$L/tests/conftest.py"
echo "--- 3. pytest, each case builds its own server and nothing stops it"
diff "$SRC/tests/conftest.py" "$L/tests/conftest.py"
probe pytest-leak "$L" 60123 "$V/bin/python" -m pytest -p no:cacheprovider -q --no-header -rA tests/test_forms.py

FILTER='.'
cp "$D/p4/test_mp.py" "$D/p4daemon/test_mp.py" 2>/dev/null || { mkdir -p "$D/p4daemon"; cp "$D/p4/test_mp.py" "$D/p4daemon/"; }
sed -i 's/Process(target=serve)  # not a daemon, as activesoup.s server; nothing stops it/Process(target=serve, daemon=True)  # a daemon; nothing stops it/' "$D/p4daemon/test_mp.py"
printf '[tool.purba]\n' | tee "$D/p4/pyproject.toml" > "$D/p4daemon/pyproject.toml"
echo "--- 4. a case that leaves a multiprocessing.Process alive"
cat "$D/p4/test_mp.py"
probe main "$D/p4" 18767 "$PURBA"
probe runner-1015 "$D/p4" 18767 "$V/bin/python" "$RUNPY" test_mp.py
echo "--- 5. the same case, with daemon=True"
diff "$D/p4/test_mp.py" "$D/p4daemon/test_mp.py"
probe main-daemon "$D/p4daemon" 18767 "$PURBA"
```

</details>

<details><summary>its output</summary>

```text
--- 1. install
python 3.12.15 | pytest 9.2.0 | flask 3.1.3 | typing_extensions 3.10.0.2 | activesoup 0.3.1
--- 2. pytest, the file as it is
=== pytest-as-is   (port 60123 before: [])
the run ended by itself in 1 s, exit 0; its output:
  | PASSED tests/test_forms.py::test_form_submission_includes_form_fields_which_arent_specified
  | PASSED tests/test_forms.py::test_unspecified_fields_can_be_suppressed_on_form_submission
  | PASSED tests/test_forms.py::test_can_submit_form_without_explicit_method
  | PASSED tests/test_forms.py::test_can_submit_form_without_explicit_action
  | PASSED tests/test_forms.py::test_submits_checked_checkboxes_and_selected_radios
  | 5 passed in 1.11s
port 60123 after the run: []
port 60123 at the end: []
--- 3. pytest, each case builds its own server and nothing stops it
118d117
<         atexit.register(self.stop)
135c134
< @pytest.fixture(scope="session")
---
> @pytest.fixture()
138d136
<     request.addfinalizer(lws.stop)
=== pytest-leak   (port 60123 before: [])
the run is still alive after 10 s; its processes (pid ppid stat wchan args):
  1440863 1440678 SN   do_wait                <dir>/venv
  1440871 1440863 SN   poll_schedule_timeout. <dir>/venv
  1440893 1440863 ZN   -                      [python] <defunct>
port 60123: [1440871 ]
its output so far:
  | Address already in use
  | Address already in use
  | PASSED tests/test_forms.py::test_form_submission_includes_form_fields_which_arent_specified
  | PASSED tests/test_forms.py::test_unspecified_fields_can_be_suppressed_on_form_submission
  | PASSED tests/test_forms.py::test_can_submit_form_without_explicit_method
  | PASSED tests/test_forms.py::test_can_submit_form_without_explicit_action
  | PASSED tests/test_forms.py::test_submits_checked_checkboxes_and_selected_radios
  | 5 passed in 1.15s
the probe ended each process of the run
port 60123 at the end: []
--- 4. a case that leaves a multiprocessing.Process alive
import multiprocessing
import socket
import time

PORT = 18767


def serve() -> None:
    s = socket.socket()
    s.bind(("127.0.0.1", PORT))
    s.listen()
    time.sleep(3600)


def test_start() -> None:
    proc = multiprocessing.Process(target=serve)  # not a daemon, as activesoup's server; nothing stops it
    proc.start()
    time.sleep(0.5)
    assert proc.exitcode is None, "the server runs"


def test_later() -> None:
    s = socket.socket()
    s.bind(("127.0.0.1", PORT))  # a later case that needs the port
    port = s.getsockname()[1]
    s.close()
    assert port == 18767, "the port was free"
=== main   (port 18767 before: [])
the run is still alive after 10 s; its processes (pid ppid stat wchan args):
  1441073 1440678 SN   anon_pipe_read         <main-venv>
  1441076 1441073 SN   do_wait                <main-venv>
  1441077 1441076 SN   do_wait                <main-venv>
  1441078 1441077 SN   hrtimer_nanosleep      <main-venv>
port 18767: [1441078 ]
its output so far:
the probe ended each process of the run
port 18767 at the end: []
=== runner-1015   (port 18767 before: [])
the run ended by itself in 1 s, exit 1; its output:
  | ── test_mp.py
  |  test_start  (test_mp.py:15)
  |    ✓ test_start › proc.exitcode is None   None
  |  test_later  (test_mp.py:22)
  |    ✗ test_later › act   test_mp.py:22
  |        what      the act raised OSError: [Errno 98] Address already in use
  |                  at test_mp.py:24  s.bind(("127.0.0.1", PORT))  # a later case that needs the port
  |    ⊘ test_later › port == 18767   blocked: the act did not end as the test says
  |        random was seeded for this case; python run.py --seed 706072 test_mp.py repeats it
  | ══ 2 cases: 1 passed · 1 failed · 0 refused · 0 blocked   (1 checks held) · seed 706072 · slowest test_start (test_mp.py:15) 0.52 s
port 18767 after the run: [1441247 ]
  alive: 1441247       00:00 <dir>/venv/bin/python <1015-form>/run.py
port 18767 at the end: []
--- 5. the same case, with daemon=True
16c16
<     proc = multiprocessing.Process(target=serve)  # not a daemon, as activesoup's server; nothing stops it
---
>     proc = multiprocessing.Process(target=serve, daemon=True)  # a daemon; nothing stops it
=== main-daemon   (port 18767 before: [])
the run ended by itself in 1 s, exit 0; its output:
  | test_mp.py::test_start passed
  | test_mp.py::test_later passed
  | 2 cases: 2 passed
port 18767 after the run: []
port 18767 at the end: []
```

</details>

Assisted-by: Claude:claude-opus-5-5
