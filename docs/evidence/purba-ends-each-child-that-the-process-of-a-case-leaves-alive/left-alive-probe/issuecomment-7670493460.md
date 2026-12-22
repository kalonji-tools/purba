## Probe: a process that a case leaves alive, on `main` and in five ways of seeing it

Five questions:

1. On `main`, what does a run print when a case leaves a server alive? What does the server do to the next case, the next run, and a run whose output goes through a pipe?
2. Which way of seeing such a process sees which leak, and what does each way cost for each case?
3. How long does a process stay alive after its case, when it ends by itself, or when `terminate()` ended it with no `wait()`?
4. What does it take to end what a case left, by SIGTERM and then SIGKILL?
5. After purba ends a server, can the next case bind the server's port?

Each probe ran on Linux 7.3.6, on CPython 3.13.13 (GIL build). No probe ran on macOS.

### 1. A case that leaves a server alive, on `main`

A wheel of `main` at `3088186f` (`mise run build`, the dev profile). The folder holds `pyproject.toml` with `[tool.purba]`.

```python
import socket
import subprocess
import sys
import time

PORT = 18766


def test_get() -> None:
    proc = subprocess.Popen([sys.executable, "-m", "http.server", str(PORT), "--bind", "127.0.0.1"])
    time.sleep(0.5)  # the server binds; nothing stops it after the case
    assert proc.poll() is None, "the server runs"


def test_head() -> None:
    s = socket.socket()
    s.bind(("127.0.0.1", PORT))  # a later case that needs the port
    port = s.getsockname()[1]
    s.close()
    assert port == 18766, "the port was free"
```

The first run passes the case that started the server, and the later case raises:

```text
test_server.py::test_get passed
test_server.py::test_head raised: OSError: [Errno 98] Address already in use
2 cases: 1 passed, 1 raised
rerun 1 raised: purba @.purba/failed.q
```

The server outlives the run, in the process group that the run had. A second run fails `test_get` too, because its own server cannot bind the port. The server's traceback goes to the terminal:

```text
OSError: [Errno 98] Address already in use
test_server.py::test_get failed
    assert proc.poll() is None, "the server runs"
      expected  is None
      reading   1
test_server.py::test_head raised: OSError: [Errno 98] Address already in use
2 cases: 1 failed, 1 raised
```

A run whose output goes through a pipe waits until each child that the run left ends, because the child holds the pipe. A test whose child sleeps 4 s:

```python
def test_leaves_a_sleeper() -> None:
    proc = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(4)"])
    assert proc.pid > 0, "the child started"
```

| output of `purba test_sleeper.py` | time of the run |
|---|---|
| to a file | 66 ms |
| through `\| cat` | 4,073 ms |

With the server of `test_server.py`, `purba test_server.py | tee` did not end in 120 s.

### 2. Five ways of seeing a process that a case leaves alive

`mechanisms.py` forks a process for each case, as purba does. The case starts one kind of leak, and ends. Then five ways look for the leak:

| way | where it looks | when |
|---|---|---|
| children | the case's process is a Linux subreaper (`prctl(PR_SET_CHILD_SUBREAPER)`), and lists its children | before the case's process ends |
| waitpid | the case's process asks `waitpid(-1, WNOHANG)`, with no subreaper, as on macOS | before the case's process ends |
| pipe | the case's stdout and stderr are a pipe; the parent waits 100 ms for its end, as nextest does | after the case's process ends |
| pgid | the parent lists the processes of its own process group | after the case's process ends |
| environ | the case puts a token in its environment; the parent reads `/proc/*/environ` | after the case's process ends |

```text
3.13.13, Linux 7.3.6, 475 processes on the box

leak                  children  waitpid   pipe   pgid  environ
none                        -        -      -      -        -
popen                     seen     seen   seen   seen     seen
popen-devnull             seen     seen     -    seen     seen
popen-env-empty           seen     seen   seen   seen       -
os.fork                   seen     seen   seen   seen       -
daemon                    seen       -    seen     -      seen
daemon-devnull            seen       -      -      -      seen
terminated-no-wait          -        -      -      -        -

cost of one check, a case with no leak (ms): children 0.369, waitpid 0.047, pipe 0.050, pgid 11.23, environ 6.34
pipe wait in a case with a leak (ms): 100.8
```

`daemon` is a double fork with a session of its own, as a daemon starts. `-devnull` sends the child's stdout and stderr to `/dev/null`. `env-empty` starts the child with `env={}`. `terminated-no-wait` is a `terminate()` with no `wait()`, checked 50 ms later. `environ` misses `os.fork`, because `/proc/<pid>/environ` shows the environment that the process had when it started, and a fork starts no program.

Only the children of a subreaper see each of the six leaks. With no subreaper, `waitpid` misses both daemons.

### 3. How long a process that is ending stays alive

`race.py` and `ending.py`, 100 rounds each:

| the case leaves | alive at once | 1 ms later | 10 ms later | 100 ms later |
|---|---|---|---|---|
| `terminate()` of a child, with no `wait()` | 100/100 | 34/100 | 0/100 | not run |
| `Popen(["true"])`, with no `wait()` | 100/100 | not run | 0/100 | 0/100 |

### 4. Ending what a case left

`ending.py`: the case's process is a subreaper. It sends SIGTERM to each child, waits up to 100 ms, sends SIGKILL to each child still alive, and repeats for each grandchild that comes to it.

```text
P6 http.server          alive 1: ended in    4.0 ms, SIGTERM 1, SIGKILL 0, left 0
P6 ignores SIGTERM      alive 1: ended in  103.4 ms, SIGTERM 1, SIGKILL 1, left 0
P6 child + grandchild   alive 1: ended in  103.7 ms, SIGTERM 1, SIGKILL 1, left 0
P6 setsid daemon        alive 1: ended in    2.7 ms, SIGTERM 1, SIGKILL 0, left 0
```

The grandchild came to the case's process when its parent ended, and got SIGKILL after the wait of its parent's SIGTERM.

### 5. The port of a server that purba ended

`rebind2.py` starts `http.server`, sends one request or none, ends the server by SIGTERM and `wait()`, then binds the port, 10 rounds each:

```text
server served a request=False  next bind sets SO_REUSEADDR=False  binds 10/10
server served a request=False  next bind sets SO_REUSEADDR=True   binds 10/10
server served a request=True   next bind sets SO_REUSEADDR=False  binds 0/10
server served a request=True   next bind sets SO_REUSEADDR=True   binds 10/10
```

A server that served a request leaves its connection in `TIME_WAIT`. A bind with no `SO_REUSEADDR` then fails, though the server ended.

Not checked: macOS, the free-threaded build, and a process that a replay starts.

<details><summary><code>mechanisms.py</code></summary>

```python
"""Which way of seeing a process that a case leaves alive catches which leak, and at what cost.

Each round forks a "case" process, as purba forks each case. The case starts one kind of
leak and ends. Then five ways of seeing look for the leak:

  children  the case's process is a Linux subreaper and lists its children before it ends
  waitpid   the case's process asks waitpid(-1, WNOHANG) before it ends (no subreaper, as macOS)
  pipe      the case's stdout and stderr are a pipe; the parent waits 100 ms for EOF (nextest)
  pgid      the parent lists processes of its own process group, after the case ends
  environ   the case sets a token in its environment; the parent scans /proc/*/environ for it
"""

import ctypes
import os
import select
import subprocess
import sys
import time

PR_SET_CHILD_SUBREAPER = 36
SLEEP = [sys.executable, "-c", "import time; time.sleep(3)"]
DAEMON = [sys.executable, "-c", "import os,time\nif os.fork(): os._exit(0)\nos.setsid()\ntime.sleep(3)"]


def leak(kind: str) -> None:
    if kind == "popen":
        subprocess.Popen(SLEEP)
    elif kind == "popen-devnull":
        subprocess.Popen(SLEEP, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    elif kind == "popen-env-empty":
        subprocess.Popen(SLEEP, env={})
    elif kind == "os.fork":
        if os.fork() == 0:
            time.sleep(3)
            os._exit(0)
    elif kind == "daemon":  # double fork, a session of its own, as a daemon starts
        subprocess.Popen(DAEMON, start_new_session=True).wait()
    elif kind == "daemon-devnull":
        subprocess.Popen(DAEMON, start_new_session=True, stdout=subprocess.DEVNULL,
                         stderr=subprocess.DEVNULL).wait()
    elif kind == "terminated-no-wait":  # a discard that ends its server and never waits
        subprocess.Popen(SLEEP).terminate()
    elif kind == "none":
        pass


def children_of_self() -> list[int]:
    with open(f"/proc/self/task/{os.getpid()}/children") as f:
        pids = [int(p) for p in f.read().split()]
    alive = []
    for p in pids:
        with open(f"/proc/{p}/stat") as f:
            state = f.read().rsplit(")", 1)[1].split()[0]
        if state != "Z":
            alive.append(p)
    return alive


def waitpid_sees_a_child() -> bool:
    try:
        pid, _ = os.waitpid(-1, os.WNOHANG)
    except ChildProcessError:
        return False
    return pid == 0 or waitpid_sees_a_child()  # pid != 0: it reaped one that had ended


def pgid_scan(pgid: int, skip: set[int]) -> list[int]:
    found = []
    for name in os.listdir("/proc"):
        if not name.isdigit() or int(name) in skip:
            continue
        try:
            with open(f"/proc/{name}/stat") as f:
                fields = f.read().rsplit(")", 1)[1].split()
        except OSError:
            continue
        if fields[0] != "Z" and int(fields[2]) == pgid:
            found.append(int(name))
    return found


def environ_scan(token: bytes) -> list[int]:
    found = []
    for name in os.listdir("/proc"):
        if not name.isdigit():
            continue
        try:
            with open(f"/proc/{name}/environ", "rb") as f:
                if token in f.read():
                    found.append(int(name))
        except OSError:
            continue
    return found


def ms(t0: float) -> float:
    return (time.perf_counter() - t0) * 1000


def round_(kind: str, subreaper: bool = True) -> dict:
    token = f"PURBA_CASE_PROBE={kind}-{time.monotonic_ns()}"
    out_r, out_w = os.pipe()
    report_r, report_w = os.pipe()
    case = os.fork()
    if case == 0:
        os.close(out_r)
        os.close(report_r)
        os.dup2(out_w, 1)
        os.dup2(out_w, 2)
        os.close(out_w)
        os.environ["PURBA_CASE_PROBE"] = token.split("=", 1)[1]
        if subreaper:
            ctypes.CDLL(None, use_errno=True).prctl(PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0)
        leak(kind)
        time.sleep(0.05)  # a daemon's middle process exits, so its child reparents to the case
        t0 = time.perf_counter()
        kids = children_of_self()
        t_children = ms(t0)
        # waitpid without subreaper: count only the direct children that Popen/fork made
        t0 = time.perf_counter()
        seen = waitpid_sees_a_child()
        t_wait = ms(t0)
        os.write(report_w, repr((len(kids), t_children, seen, t_wait)).encode())
        os._exit(0)
    os.close(out_w)
    os.close(report_w)
    n_kids, t_children, seen_wait, t_wait = eval(os.read(report_r, 256))
    os.waitpid(case, 0)
    # pipe: wait up to 100 ms for EOF on the case's stdout and stderr
    t0 = time.perf_counter()
    held = True
    deadline = time.monotonic() + 0.1
    while time.monotonic() < deadline:
        r, _, _ = select.select([out_r], [], [], max(0.0, deadline - time.monotonic()))
        if r and os.read(out_r, 4096) == b"":
            held = False
            break
    t_pipe = ms(t0)
    t0 = time.perf_counter()
    in_group = pgid_scan(os.getpgid(0), {os.getpid()})
    t_pgid = ms(t0)
    t0 = time.perf_counter()
    in_env = environ_scan(token.encode())
    t_env = ms(t0)
    for p in set(in_group) | set(in_env):  # clean up what the round left
        try:
            os.kill(p, 9)
        except ProcessLookupError:
            pass
    os.close(out_r)
    return dict(kind=kind, children=n_kids > 0, waitpid=seen_wait, pipe=held,
                pgid=bool(in_group), environ=bool(in_env),
                t_children=t_children, t_wait=t_wait, t_pipe=t_pipe, t_pgid=t_pgid, t_env=t_env)


KINDS = ["none", "popen", "popen-devnull", "popen-env-empty", "os.fork", "daemon",
         "daemon-devnull", "terminated-no-wait"]

if __name__ == "__main__":
    os.setpgid(0, 0)  # the probe stands for purba: its own process group
    rows = [round_(k) for k in KINDS]
    for r, k in zip(rows, KINDS):  # waitpid as on macOS: no subreaper in the case
        r["waitpid"] = round_(k, subreaper=False)["waitpid"]
    nproc = sum(1 for n in os.listdir("/proc") if n.isdigit())
    mark = {True: "seen", False: "  - "}
    print(f"{sys.version.split()[0]}, {os.uname().sysname} {os.uname().release}, {nproc} processes on the box\n")
    print(f"{'leak':20} {'children':>9} {'waitpid':>8} {'pipe':>6} {'pgid':>6} {'environ':>8}")
    for r in rows:
        print(f"{r['kind']:20} {mark[r['children']]:>9} {mark[r['waitpid']]:>8} {mark[r['pipe']]:>6} "
              f"{mark[r['pgid']]:>6} {mark[r['environ']]:>8}")
    none = rows[0]
    print(f"\ncost of one check, a case with no leak (ms): children {none['t_children']:.3f}, "
          f"waitpid {none['t_wait']:.3f}, pipe {none['t_pipe']:.3f}, pgid {none['t_pgid']:.2f}, "
          f"environ {none['t_env']:.2f}")
    print(f"pipe wait in a case with a leak (ms): {rows[1]['t_pipe']:.1f}")
    expected = {"none": (False,) * 5}
    assert all(not v for v in [none["children"], none["waitpid"], none["pipe"], none["pgid"], none["environ"]]), \
        "a case with no leak must be seen by no check, or the probe measures noise"
    assert rows[1]["children"], "a plain Popen must be seen by the subreaper's children list, or the probe is broken"
```

</details>

<details><summary><code>race.py</code></summary>

```python
"""A discard that sends SIGTERM and returns without wait(): is the process still alive at once?"""

import os
import subprocess
import sys
import time

ROUNDS = 100
SLEEP = [sys.executable, "-c", "import time; time.sleep(30)"]


def alive_children() -> int:
    with open(f"/proc/self/task/{os.getpid()}/children") as f:
        pids = f.read().split()
    n = 0
    for p in pids:
        try:
            with open(f"/proc/{p}/stat") as f:
                if f.read().rsplit(")", 1)[1].split()[0] != "Z":
                    n += 1
        except OSError:
            pass
    return n


def rate(wait_ms: float) -> int:
    hits = 0
    for _ in range(ROUNDS):
        proc = subprocess.Popen(SLEEP)
        time.sleep(0.05)  # the server is up
        proc.terminate()  # discard ends the server, and does not wait
        if wait_ms:
            time.sleep(wait_ms / 1000)
        hits += alive_children() > 0
        proc.wait()
    return hits


if __name__ == "__main__":
    for wait_ms in (0, 1, 10):
        print(f"check {wait_ms:>2} ms after terminate(): still alive in {rate(wait_ms)}/{ROUNDS}")
    assert alive_children() == 0, "the probe must reap each child it started"
```

</details>

<details><summary><code>ending.py</code></summary>

```python
"""Round 2 facts for a process that a case leaves alive.

P5  a fire-and-forget child that ends by itself (`true`): is it still alive when the case ends?
P6  purba ends what the case left: SIGTERM, then SIGKILL after a grace. What does it take?
"""

import ctypes
import os
import signal
import subprocess
import sys
import time

ROUNDS = 100
PR_SET_CHILD_SUBREAPER = 36


def alive_children() -> list[int]:
    with open(f"/proc/self/task/{os.getpid()}/children") as f:
        pids = [int(p) for p in f.read().split()]
    alive = []
    for p in pids:
        try:
            with open(f"/proc/{p}/stat") as f:
                if f.read().rsplit(")", 1)[1].split()[0] != "Z":
                    alive.append(p)
        except OSError:
            pass
    return alive


def reap() -> None:
    while True:
        try:
            pid, _ = os.waitpid(-1, os.WNOHANG)
        except ChildProcessError:
            return
        if pid == 0:
            return


def wait_gone(grace_s: float) -> bool:
    deadline = time.monotonic() + grace_s
    while time.monotonic() < deadline:
        reap()
        if not alive_children():
            return True
        time.sleep(0.001)
    reap()
    return not alive_children()


def p5() -> None:
    for wait_ms in (0, 10, 100):
        hits = 0
        for _ in range(ROUNDS):
            subprocess.Popen(["true"])  # fire and forget, ends by itself
            if wait_ms:
                wait_gone(wait_ms / 1000)
            hits += bool(alive_children())
            wait_gone(1.0)
        print(f"P5 `true`, no wait(): alive {wait_ms:>3} ms after the case: {hits}/{ROUNDS}")


SERVER = [sys.executable, "-m", "http.server", "18767", "--bind", "127.0.0.1"]
STUBBORN = [sys.executable, "-c", "import signal,time\nsignal.signal(signal.SIGTERM, signal.SIG_IGN)\ntime.sleep(30)"]
TREE = [sys.executable, "-c",
        "import subprocess,sys,time\nsubprocess.Popen([sys.executable,'-c','import time; time.sleep(30)'])\n"
        "time.sleep(30)"]
DAEMON = [sys.executable, "-c", "import os,time\nif os.fork(): os._exit(0)\nos.setsid()\ntime.sleep(30)"]


def end_all(grace_s: float) -> tuple[float, int, int]:
    """SIGTERM each child, wait grace_s; SIGKILL what stays; repeat for reparented grandchildren."""
    t0 = time.perf_counter()
    termed = killed = 0
    for _ in range(10):
        kids = alive_children()
        if not kids:
            break
        for p in kids:
            os.kill(p, signal.SIGTERM)
            termed += 1
        if wait_gone(grace_s):
            continue
        for p in alive_children():
            os.kill(p, signal.SIGKILL)
            killed += 1
        wait_gone(1.0)
    return (time.perf_counter() - t0) * 1000, termed, killed


def p6() -> None:
    ctypes.CDLL(None, use_errno=True).prctl(PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0)
    for name, argv, kw in [("http.server", SERVER, {}), ("ignores SIGTERM", STUBBORN, {}),
                           ("child + grandchild", TREE, {}),
                           ("setsid daemon", DAEMON, {"start_new_session": True})]:
        p = subprocess.Popen(argv, **kw)
        if name == "setsid daemon":
            p.wait()
        time.sleep(0.4)  # the process is up
        n = len(alive_children())
        ms, termed, killed = end_all(grace_s=0.1)
        left = alive_children()
        print(f"P6 {name:20} alive {n}: ended in {ms:6.1f} ms, SIGTERM {termed}, SIGKILL {killed}, left {len(left)}")
        assert not left, f"{name}: purba must leave no child alive"


if __name__ == "__main__":
    print(f"{sys.version.split()[0]}, {os.uname().sysname} {os.uname().release}")
    p5()
    p6()
```

</details>

<details><summary><code>rebind2.py</code></summary>

```python
"""After purba ends a server that a case left, which next binds of its port work?"""
import signal, socket, subprocess, sys, time, urllib.request

def round_(port: int, request: bool, reuse: bool) -> bool:
    p = subprocess.Popen([sys.executable, "-m", "http.server", str(port), "--bind", "127.0.0.1"],
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(0.4)
    if request:
        urllib.request.urlopen(f"http://127.0.0.1:{port}/").read()
    p.send_signal(signal.SIGTERM)
    p.wait()
    s = socket.socket()
    if reuse:
        s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    try:
        s.bind(("127.0.0.1", port))
        return True
    except OSError:
        return False
    finally:
        s.close()

port = 18800
for request in (False, True):
    for reuse in (False, True):
        ok = 0
        for _ in range(10):
            ok += round_(port, request, reuse)
            port += 1
        print(f"server served a request={request!s:5}  next bind sets SO_REUSEADDR={reuse!s:5}  binds {ok}/10")
```

</details>

Assisted-by: Claude:claude-opus-5-5
