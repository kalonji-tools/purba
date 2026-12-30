## Probe 8: what the second post pass found in the code

The new code is that of [`1830ae1e`](https://github.com/kalonji-tools/purba/commit/1830ae1e), whose files are those of the signed commits. `main` is [`c11349e7`](https://github.com/kalonji-tools/purba/commit/c11349e7), before the one loop. Each run is of a wheel, on CPython 3.12.14, on Linux 7.3.9, but for the last section.

### A test that stops a daemon fails, and passes on `main`

The process of the case adopts the daemon, and never waits for it. So the pid of the daemon stays once the daemon ended. This test gives up after 3 seconds. A test with no limit waits without end.

`main`:

```text
$ purba test_daemon.py
test_daemon.py::test_stops_its_daemon passed
1 case: 1 passed
exit 0
```

The new code:

```text
$ purba test_daemon.py
test_daemon.py::test_stops_its_daemon failed
    assert stopped == "gone"
      expected  'gone'
      reading   'still there'
1 case: 1 failed
rerun 1 failed: purba @.purba/failed.q
exit 1
```

<details>
<summary><code>daemon.py</code> and <code>test_daemon.py</code></summary>

```python
import os, signal, time

def start():
    "Starts a daemon by a double fork, and gives its pid."
    read, write = os.pipe()
    if os.fork() == 0:
        os.setsid()
        if os.fork() == 0:
            null = os.open(os.devnull, os.O_RDWR)
            for fd in (0, 1, 2):
                os.dup2(null, fd)
            os.write(write, str(os.getpid()).encode())
            os.close(write)
            time.sleep(8)
        os._exit(0)
    os.wait()
    os.close(write)
    pid = int(os.read(read, 20))
    os.close(read)
    return pid

def stop(pid, limit=3):
    "Stops a daemon, and says whether its pid went away."
    end = time.monotonic() + limit
    while time.monotonic() < end:
        try:
            os.kill(pid, signal.SIGTERM)
        except ProcessLookupError:
            return "gone"
        time.sleep(0.05)
    return "still there"
```

```python
from daemon import start, stop

def test_stops_its_daemon():
    pid = start()
    stopped = stop(pid)
    assert stopped == "gone"
```

</details>

### purba in a test can wait for a process that it need not wait for

A test runs purba on a module whose process dies, while another process holds the pipe of that run for 12 seconds. The purba inside is that of the new code both times. The one outside decides how long it takes:

| the purba outside | the purba inside took |
|---|---|
| `main` | 0.4 s |
| the new code | 12.3 s |

[`test_runs`](https://github.com/kalonji-tools/purba/blob/1830ae1e/crates/execution/src/process.rs#L491-L494) asks whether the pid exists. The pid of a process that ended still exists here, for the same reason as above.

<details>
<summary>The two modules</summary>

`test_nested.py`:

```python
import os, subprocess, time
def test_outer():
    start = time.monotonic()
    got = subprocess.run([os.environ["PURBA"], "test_holds.py"], cwd="inner", capture_output=True, text=True, timeout=30)
    print(got.stdout, got.stderr, "inner took", round(time.monotonic() - start, 1), "s")
    assert got.returncode == 4
```

`inner/test_holds.py`:

```python
import atexit, os, signal, time
def leave():
    if os.fork() == 0:
        null = os.open(os.devnull, os.O_RDWR)
        os.dup2(null, 1); os.dup2(null, 2)
        time.sleep(12)
        os._exit(0)
def test_one():
    atexit.register(leave)
    os.kill(os.getppid(), signal.SIGKILL)
    time.sleep(0.3)
    got = os.getpid()
    assert got > 0
```

</details>

### The line can say that a process is ended, while it lives on

The test gives up its rights, so purba may not end the process. The run is in a user namespace:

```text
$ unshare --user --map-auto --map-root-user purba test_other_user.py; pgrep -a -x sleep
test_other_user.py::test_drops passed
test_other_user.py::test_drops project error: [process-left-alive] the case left a process alive (pid N: sleep 6), which is ended
1 case: 1 passed; 1 project error
N sleep 6
```

```python
import os
import subprocess

LEFT = []


def test_drops() -> None:
    LEFT.append(subprocess.Popen(["sleep", "6"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
    os.setresuid(1, 1, 1)
    got = 1 + 1
    assert got == 2
```

### Two lines that name less

A live process that shows no argument gets its pid alone, and a warning in a thread that a fixture starts gets no line of the fixture:

```text
$ purba test_empty.py
test_empty.py::test_empty passed
test_empty.py::test_empty project error: [process-left-alive] the case left a process alive (pid N), which is ended
1 case: 1 passed; 1 project error
exit 4
$ purba test_thread.py
test_thread.py::test_t project error: [unexpected-warning] shelf gave UserWarning: from a thread (test_thread.py:6)
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
exit 4
```

```python
import subprocess
LEFT = []
def test_empty():
    LEFT.append(subprocess.Popen([""], executable="/bin/sh", stdin=subprocess.PIPE))
    assert LEFT[0].poll() is None
```

```python
import functools, threading, warnings
from purba import use


def shout() -> None:
    warnings.warn("from a thread", UserWarning)


def shelf() -> int:
    thread = threading.Thread(target=shout)
    thread.start()
    thread.join()
    return 1


def test_t(n: int = use(shelf)) -> None:
    got = n + 1
    assert got == 2
```

### CPython 3.14.4: Python writes 22 lines on stderr

A test leaves a `ProcessPoolExecutor` open. purba ends the resource tracker of `multiprocessing`, and Python starts another one, which prints a warning and four tracebacks. Three runs of each gave the same:

| the code | exit | lines on stderr |
|---|---|---|
| `main` | 0 | 0 |
| the new code | 4 | 22 |

```python
from concurrent.futures import ProcessPoolExecutor

POOL = []

def test_open():
    pool = ProcessPoolExecutor(1)
    POOL.append(pool)
    assert pool.submit(abs, -3).result() == 3
```

Assisted-by: Claude:claude-opus-5-6
