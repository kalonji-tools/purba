## Resolved

**Yes. Execution lists each process that a case leaves alive, after the undo of each stock and before the case's process joins its threads. It names each one under the case, under `process-left-alive`, and ends it.** The person decided this on 2026-12-13, in three rounds on this issue. The third round came after [the rating](https://github.com/kalonji-tools/purba/issues/1495#issuecomment-7675066128).

1. **Execution sees each process that a case leaves alive, in the process of the case.** On Linux, the case's process is a subreaper, so a daemon that the case starts comes back to it, and it lists its children. On macOS, it sees only its own children.
2. **The check runs after the undo of each stock, and before the case's process joins its threads and runs its `atexit` functions.** Each of those two waits can hold the case while the process lives: the join of a thread that reads the process's output, and the join of each `multiprocessing` child that is not a daemon, in an `atexit` function.
3. **The check waits up to 100 ms for each process to end.** A process still alive then is a breach of the case, under `process-left-alive`: a [project error](https://github.com/kalonji-tools/purba/blob/74bd5cb6/CONTEXT.md#project-error) of the case, which keeps its outcome, in the [practice tier](https://github.com/kalonji-tools/purba/blob/74bd5cb6/CONTEXT.md#practice-tier).
4. **purba then ends the process: SIGTERM, then SIGKILL after 100 ms.** A suppression of `process-left-alive` still ends it, because [a suppression is an outcome and not a switch](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome).
5. **The line names the case, and each process by its pid and its command, or as "a fork of the case's process", and says that purba ended it.** These are the words that the raters scored:

   ```text
   [process-left-alive] the case left a process alive (pid 4242: a fork of the case's process), which is ended
   ```

6. **A first interrupt in a case still runs the check, and a second one skips it,** as it does for [the undo of each stock](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md?plain=1#L46-L51).
7. **One new record holds this.** [Write the record that purba ends each process that a case leaves alive](https://github.com/kalonji-tools/purba/issues/1508) writes it.

| fact that the person weighed | source |
|---|---|
| on `main`, the process of a test sends its outcome, joins each thread that is not a daemon, runs its `atexit` functions, and ends | [`zygote.rs` L900-L921 at `74bd5cb6`](https://github.com/kalonji-tools/purba/blob/74bd5cb6/crates/execution/src/zygote.rs#L900-L921), [each test runs in a process of its own, L39](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L39) |
| in an `atexit` function, `multiprocessing` joins each child that is not a daemon | [`util.py` L420-L428 at `v3.13.13`](https://github.com/python/cpython/blob/v3.13.13/Lib/multiprocessing/util.py#L420-L428) |
| on `main`, a case that leaves a `multiprocessing.Process` that is not a daemon prints no line, and the run is still alive after 10 s | [the probe of the rating](https://github.com/kalonji-tools/purba/issues/1495#issuecomment-7673968601) |
| on `main`, a case that leaves a server whose output a thread that is not a daemon reads prints no line, and the run is still alive after 10 s; with a daemon thread, the run passes both cases, exits 0, and the server outlives it | the probe below |
| the rated runner checks after the discard of each stock, then ends the case's process by `os._exit`, so no join and no `atexit` function runs before the check | [`run.py` L2841-L2845 at `b87d472b`](https://github.com/kalonji-tools/purba/blob/b87d472b/prototypes/1015-form/run.py#L2841-L2845) |
| the rating scored what the line tells at 4.00 for the form with the check, 2.00 for pytest and oxitest, and 1.00 for the form without it | [the rating](https://github.com/kalonji-tools/purba/issues/1495#issuecomment-7675066128) |
| a Linux subreaper that lists its children sees each of six leaks, for 0.369 ms a case; `waitpid` with no subreaper, as on macOS, misses both daemons | [the probe, part 2](https://github.com/kalonji-tools/purba/issues/1487#issuecomment-7670493460) |
| a child that `terminate()` ended with no `wait()` is alive at once in 100 of 100 rounds, and in 0 of 100 after 10 ms | [the probe, part 3](https://github.com/kalonji-tools/purba/issues/1487#issuecomment-7670493460) |
| SIGTERM, a wait of 100 ms, then SIGKILL ended each of four leaks within 104 ms, and left none | [the probe, part 4](https://github.com/kalonji-tools/purba/issues/1487#issuecomment-7670493460) |

The options that the person rejected:

- **purba sees nothing.** A later case fails on the process, and the line names that case, not the one that left it.
- **purba waits for the end of the case's output, as nextest does.** It misses a process whose output goes to `/dev/null`, and costs 100 ms for each case that leaves a process.
- **A line of the Downside, and no breach.**
- **purba keeps the process, as it keeps a file that a case left in the tree.** The process holds its port, and the next case or run fails on it.
- **No wait before the charge.** A `discard` that calls `terminate()` with no `wait()` would leave a process that is still ending, and purba would charge the case.
- **The check runs after the join of the threads, and before the `atexit` functions.** A thread that reads the process's output holds the case, with no line.
- **The check runs after the `atexit` functions, as rounds 1 and 2 agreed.** The join of `multiprocessing` and the join of such a thread each hold the case, with no line.
- **The line also names the fixture or the stock that started the process.** Execution would list the children after each fixture's build, and the new words would owe a rating, which would block this issue again.

The costs that the person accepted, for the record's Downside:

- **A process that a thread or an `atexit` function of the case would stop is charged, and ended first.** activesoup stops its server in an `atexit` function ([`conftest.py` L118 at `3ae6c830`](https://github.com/jelford/activesoup/blob/3ae6c8301222824bb4fed151e8ca77ebebbbac66/tests/conftest.py#L118)).
- **A process that a thread or an `atexit` function starts after the check is not seen,** and outlives the run.
- **The line calls a `multiprocessing.Process` only "a fork of the case's process".** It names neither the fixture that started the process nor the stock whose `discard` left it, and says nothing of what to change, as each rater wrote.
- **On macOS, a daemon that a case starts outlives the run.**
- **A later case can still fail to bind the port of a server that purba ended.** A server that served a request leaves its connection in `TIME_WAIT`, so a bind with no `SO_REUSEADDR` fails ([the probe, part 5](https://github.com/kalonji-tools/purba/issues/1487#issuecomment-7670493460)).
- **A case that leaves a process waits up to 100 ms before the charge, and up to 100 ms more between SIGTERM and SIGKILL.**

Not decided here:

- **A process that a [replay](https://github.com/kalonji-tools/purba/blob/74bd5cb6/CONTEXT.md#replay) leaves alive.** A replay runs the test again, to read one expectation alone ([each test runs in a process of its own, L42](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L42)). No answer says whether purba lists the processes that it leaves. [Does a replay get a temporary directory of its own, does purba walk the tree after the last replay, and does purba see a process that a replay leaves alive?](https://github.com/kalonji-tools/purba/issues/1504) asks it.
- **A process that a module's load leaves alive** lands on the design of execution, [as round 2 ruled](https://github.com/kalonji-tools/purba/issues/1487#issuecomment-7670515889).

Not checked: macOS, and a CPython other than 3.13.13 on `main`.

<details>
<summary>The probe of a thread that reads the output of the process</summary>

A wheel of `main` at `3088186f`, whose code under `crates/` is the code at `74bd5cb6`, on CPython 3.13.13 and Linux 7.3.6. `pumpdaemon/test_pump.py` differs from `pump/test_pump.py` only in `daemon=True` on line 20.

```text
$ probe.sh <dir> <main-venv>/bin/purba
=== pump
the run is still alive after 10 s; its processes (pid ppid stat wchan args):
  1552210 1552207 SN   anon_pipe_read         <main-venv>/bin/python …
  1552213 1552210 SN   do_wait                <main-venv>/bin/python …
  1552214 1552213 SNl  futex_do_wait          <main-venv>/bin/python …
  1552215 1552214 SN   hrtimer_nanosleep      <main-venv>/bin/python -u 
its output so far:
the probe ended each process of the run
=== pumpdaemon
the run ended by itself in 1 s, exit 0; its output:
  | test_pump.py::test_start passed
  | test_pump.py::test_later passed
  | 2 cases: 2 passed
  alive after the run: 1552656    2245       00:00 <main-venv>/bin/python -u -c import time p
```

`probe.sh`:

```bash
#!/usr/bin/env bash
# Probe for #1487 round 3. Usage: probe.sh <dir> <main-purba>
#   <dir>/pump/test_pump.py        a case whose server's output a thread that is not a daemon reads
#   <dir>/pumpdaemon/test_pump.py  the same, with a daemon thread
#   <main-purba>                   the purba of a wheel built from main at 3088186f, on CPython 3.13.13
# A run still alive after 10 s is reported, then each of its processes is ended by its exact pid.
set -uo pipefail
D=$1 PURBA=$2

tree() { echo "$1"; for c in $(ps -o pid= --ppid "$1" 2>/dev/null); do tree "$c"; done; }
probe() { # probe <label>
  local label=$1 dir=$D/$1
  echo "=== $label"
  rm -rf "$dir/.purba"
  (cd "$dir" && exec "$PURBA") >"$D/$label.out" 2>&1 &
  local pid=$! start=$SECONDS
  for _ in $(seq 1 100); do
    kill -0 "$pid" 2>/dev/null || break
    sleep 0.1
  done
  if kill -0 "$pid" 2>/dev/null; then
    echo "the run is still alive after 10 s; its processes (pid ppid stat wchan args):"
    local all
    all=$(tree "$pid")
    for p in $all; do printf '  %s\n' "$(ps -o pid=,ppid=,stat=,wchan:22=,args= -p "$p" 2>/dev/null | cut -c1-110)"; done
    echo "its output so far:"
    sed 's/^/  | /' "$D/$label.out"
    kill $all 2>/dev/null
    sleep 0.5
    kill -9 $all 2>/dev/null
    wait "$pid" 2>/dev/null
    echo "the probe ended each process of the run"
  else
    wait "$pid"
    local rc=$?
    echo "the run ended by itself in $((SECONDS - start)) s, exit $rc; its output:"
    sed 's/^/  | /' "$D/$label.out"
    local left
    left=$(pgrep -f "r3pump1487" || true)
    for p in $left; do
      printf '  alive after the run: %s\n' "$(ps -o pid=,ppid=,etime=,args= -p "$p" | cut -c1-110)"
      kill "$p"
    done
  fi
}

"$PURBA" --version 2>/dev/null || true
probe pump
probe pumpdaemon
```

`pump/test_pump.py`:

```python
import subprocess
import sys
import threading
import time

LOG: list[str] = []


def pump(proc: subprocess.Popen[str]) -> None:
    for line in proc.stdout or ():  # ends only when the server closes its output
        LOG.append(line)


def test_start() -> None:
    proc = subprocess.Popen(
        [sys.executable, "-u", "-c", "import time\nprint('up')\ntime.sleep(3600)  # r3pump1487"],
        stdout=subprocess.PIPE,
        text=True,
    )
    threading.Thread(target=pump, args=(proc,)).start()  # not a daemon; nothing stops the server
    time.sleep(0.5)
    assert LOG == ["up\n"], "the server printed"


def test_later() -> None:
    assert len(LOG) == 0, "a later case starts with no log"
```

</details>

Assisted-by: Claude:claude-opus-5-5
