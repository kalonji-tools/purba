## Probe 13: what a daemon meets after the run, and where no mark tells its case

The third post pass found two states where a daemon still keeps its pid at [`4ecf4b82`](https://github.com/kalonji-tools/purba/commit/4ecf4b82). [`658d65df`](https://github.com/kalonji-tools/purba/commit/658d65df) holds a test of each. Both pass on `main`, and both fail at `4ecf4b82`:

```text
$ bats tests/process_left_alive.bats
not ok 12 a test that stops a daemon sees its pid go away under a low hard limit, on Linux
not ok 13 a program that calls purba keeps its child, and adopts no daemon after the run
```

On the code of the next push, 30 of 30 tests of that file pass.

Each run below is on Linux 7.3.9 with CPython 3.12.14, but where it names 3.14.4. `main` is the wheel of [`c11349e7`](https://github.com/kalonji-tools/purba/commit/c11349e7), and "new" is a wheel of the code of the next push. Each run has `PYTHONPATH=.`, beside the modules of `tests/process_left_alive`. Nothing ran on macOS.

### The limits that the records name

| the run | on `main` | new |
|---|---|---|
| `purba test_parent.py`: the parent of a daemon is purba, and the limit of file locks of the test is the pid of its process | neither | both |
| `purba test_changes.py`: a daemon changes its limit of file locks | no line | no line, and the daemon lives on |
| `purba test_resets.py`: a daemon takes the limit of purba, and the test waits until its pid is gone | passes | fails: the pid stays |
| `purba test_early_hook.py`: a fork hook of the load starts a daemon | no line | no line, and the daemon lives on |
| `purba test_nested.py`: a purba in the test leaves a process after its own check | no line | no line, and the process lives on |
| `bash -c 'ulimit -x 100; purba test_double_fork.py'` | no line | no line, and the daemon lives on |
| `bash -c 'ulimit -x 0; purba test_daemon.py'` | passes | fails: the pid stays |
| `unshare --user --map-root-user --pid --fork --mount-proc purba test_reuse.py`: the third case gets the pid of the first one, whose process still runs | 3 passed | 3 passed, and the third case gets the line of that process |
| `python host_limit.py`: a child of the program that calls purba has another limit of file locks, and exits 3 | the program reads 3 | the program reads 0 |
| `purba test_exits.py`: a load starts a process, and calls `os._exit(3)` | the process lives on | the process lives on |

### CPython 3.14.4: the lines on stderr come after purba ended

`purba test_pool.py`, in three runs: 2 lines on stderr as purba ended, and 22 lines 3 seconds later. [Probe 12](https://github.com/kalonji-tools/purba/pull/1999#issuecomment-8222117854) counted too early in one of its runs.

### Three older runs again

| the module | on `main` | new |
|---|---|---|
| `test_replays.py`, whose case has two replays: the processes alive after the run | 1 | 2 |
| `test_c1.py` to `test_c4.py`: the processes that the line names | no line | 1, 2, 3 and 5 |
| `test_empty.py`, whose process has one empty argument | no line | `the case left a process alive (pid N), which is ended` |

<details>
<summary>The modules</summary>

`test_parent.py`:

```python
import os
import resource
from pathlib import Path
from daemons import start, stop

def test_parent():
    pid = start()
    parent = int(Path(f"/proc/{pid}/stat").read_text().rsplit(")")[1].split()[1])
    purba = int(Path(f"/proc/{os.getppid()}/stat").read_text().rsplit(")")[1].split()[1])
    limit = resource.getrlimit(10)[0]
    stop(pid)
    got = [parent == purba, limit == os.getpid()]
    assert got == [True, True]
```

`test_changes.py`:

```python
import subprocess
import sys

CODE = """
import os, resource, time
if os.fork():
    os._exit(0)
resource.setrlimit(10, (77, resource.getrlimit(10)[1]))
print(os.getpid(), file=open("pids", "a"))
time.sleep(20)
"""


def test_starts() -> None:
    null = subprocess.DEVNULL
    subprocess.run([sys.executable, "-c", CODE], stdin=null, stdout=null, stderr=null, check=True)
    got = 1 + 1
    assert got == 2
```

`test_resets.py`:

```python
import subprocess
from pathlib import Path
from daemons import stop
# The daemon puts the limit back to the one that purba itself has, as a program that sets each limit does.
def test_stops() -> None:
    subprocess.run(["bash", "-c", "(ulimit -S -x unlimited; exec sleep 20 >/dev/null 2>&1) & echo $! >>pids"], check=True)
    import time; time.sleep(0.2)
    stopped = stop(int(Path("pids").read_text().split()[-1]))
    assert stopped is True
```

`test_early_hook.py`:

```python
import os, subprocess
# A hook of the load double-forks in the test's process, before that process has its mark.
def hook():
    if os.environ.get("GUARD"): return
    subprocess.run(["sh", "-c", "sleep 20 >/dev/null 2>&1 & echo $! >>pids"], env={**os.environ, "GUARD": "1"})
def test_one():
    got = 2
    assert got == 2
os.register_at_fork(after_in_child=hook)
```

`test_nested.py`:

```python
import os
import subprocess


def test_runs_purba() -> None:
    ran = subprocess.run(["purba", "test_double_exit.py"], cwd="inner", env={**os.environ, "PYTHONPATH": ".."})
    assert ran.returncode == 0
```

`inner/test_double_exit.py`:

```python
import atexit

from processes import leave


def test_leaves_one_after_the_check() -> None:
    atexit.register(leave, "sleep", "20")
    got = 1 + 1
    assert got == 2
```

`test_reuse.py`:

```python
import atexit
import os
import subprocess
from pathlib import Path

LAST = Path("/proc/sys/kernel/ns_last_pid")


def leave() -> None:
    Path("first").write_text(str(os.getpid()))
    null = subprocess.DEVNULL
    subprocess.Popen(["sleep", "20"], stdin=null, stdout=null, stderr=null)


def test_first() -> None:
    atexit.register(leave)
    got = 1 + 1
    assert got == 2


def test_second() -> None:
    first = int(Path("first").read_text())
    LAST.write_text(str(first - 1))
    got = 1 + 1
    assert got == 2


def test_third() -> None:
    same = os.getpid() == int(Path("first").read_text())
    assert same is True
```

`test_exits.py`:

```python
import os
from processes import leave
leave("sleep", "20")
os._exit(3)
def test_one():
    assert 1 == 1
```

`test_pool.py`:

```python
from concurrent.futures import ProcessPoolExecutor

POOL = []

def test_open():
    pool = ProcessPoolExecutor(1)
    POOL.append(pool)
    assert pool.submit(abs, -3).result() == 3
```

`test_replays.py`:

```python
import threading

from processes import leave

leave("sleep", "20")


def test_three():
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = [1]
    assert got == [1]
    assert len(got) == 1
    assert got[0] == 1
```

`test_c1.py`:

```python
from processes import leave


def started() -> int:
    leave("sleep", "20")
    return 1


def test_c() -> None:
    n = 1
    assert started() == 1
    assert n == 1
    assert n + 1 == 2
```

`test_c2.py`:

```python
from processes import leave


def started() -> int:
    leave("sleep", "20")
    return 1


def test_c() -> None:
    n = 1
    assert n == 1
    assert started() == 1
    assert n + 1 == 2
```

`test_c3.py`:

```python
from processes import leave


def started() -> int:
    leave("sleep", "20")
    return 1


def test_c() -> None:
    n = 1
    assert started() == 1
    assert started() == 1
    assert n + 1 == 2
```

`test_c4.py`:

```python
from processes import leave


def started() -> int:
    leave("sleep", "20")
    return 1


def test_c() -> None:
    n = 1
    assert started() == 1
    assert started() == 1
    assert started() == 1
```

`test_empty.py`:

```python
import subprocess

LEFT = []


def test_starts() -> None:
    process = subprocess.Popen([""], executable="/bin/sh", stdin=subprocess.PIPE)
    LEFT.append(process)
    got = process.poll()
    assert got is None
```

`host_limit.py` is `host.py` of `658d65df` with `ulimit -S -x 5; exit 3` in place of `exit 3`.

</details>

Assisted-by: Claude:claude-opus-5-6
