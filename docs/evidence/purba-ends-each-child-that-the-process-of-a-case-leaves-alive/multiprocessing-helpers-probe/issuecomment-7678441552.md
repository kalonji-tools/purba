## Probe: the children that `multiprocessing` leaves alive after a correct `join()`

A case forked as purba forks one, made a Linux subreaper as [purba ends each process that a case leaves alive](https://github.com/kalonji-tools/purba/blob/7507eb72/docs/decisions/purba-ends-each-process-that-a-case-leaves-alive.md) has it, starts one `multiprocessing.Process`, joins it, and waits 100 ms. It lists each child it still has, sends each SIGTERM, waits 100 ms, and lists each child still alive. Linux 7.3.6; CPython from uv, run with `-I`. The probe imitates the case's process with a script: it measures what CPython does, not what purba does.

```text
$ python3.13 -I probe_mp.py
3.13.13 GIL, default start method fork
  start method fork: 0 children alive after join + 100 ms
  after SIGTERM + 100 ms: 0 still alive []
$ python3.14 -I probe_mp.py
3.14.4 GIL, default start method forkserver
  start method forkserver: 2 children alive after join + 100 ms
    2278277 python -c from multiprocessing.resource_tracker import main;main(5)
    2278278 python -c import sys; from multiprocessing.forkserver import main; mai
  after SIGTERM + 100 ms: 1 still alive [2278277]
$ python3.14t -I probe_mp.py
3.14.10 free-threaded, default start method forkserver
  start method forkserver: 2 children alive after join + 100 ms
    2278284 python -c from multiprocessing.resource_tracker import main;main(4)
    2278285 python -c import sys; from multiprocessing.forkserver import main; mai
  after SIGTERM + 100 ms: 1 still alive [2278284]
$ python3.13 -I probe_mp.py spawn
3.13.13 GIL, default start method fork
  start method spawn: 1 children alive after join + 100 ms
    2278290 python -c from multiprocessing.resource_tracker import main;main(4)
  after SIGTERM + 100 ms: 1 still alive [2278290]
```

- On CPython 3.14, whose default start method on Linux is `forkserver`, a case that joins each process it starts still has two children: the resource tracker and the fork server of `multiprocessing`. The probe did not watch either one to its end.
- With `spawn`, the resource tracker alone stays. No probe ran on macOS.
- Edited for [post pass 4](https://github.com/kalonji-tools/purba/pull/1515): the first bullet said that each helper lives until the case's process ends, and the second called `spawn` the default on macOS. The probe measured neither.
- The resource tracker outlives SIGTERM, so it takes both waits and SIGKILL.
- On CPython 3.13, whose default on Linux is `fork`, no child stays.

<details><summary><code>probe_mp.py</code></summary>

```python
"""Which processes does a case leave alive after it starts and joins one multiprocessing.Process?

Usage: python -I probe_mp.py [start-method]
The parent forks a "case" process, as purba forks each case. The case makes itself a Linux
subreaper, starts one multiprocessing.Process, joins it, waits 100 ms, then lists each child it
still has, with its command line. It then sends SIGTERM to each child, waits 100 ms, and reports
which children are still alive.
"""

import ctypes
import multiprocessing as mp
import os
import signal
import sys
import time

PR_SET_CHILD_SUBREAPER = 36


def work() -> None:
    pass


def children(pid: int) -> list[int]:
    out: list[int] = []
    for tid in os.listdir(f"/proc/{pid}/task"):
        try:
            with open(f"/proc/{pid}/task/{tid}/children") as f:
                out += [int(c) for c in f.read().split()]
        except FileNotFoundError:
            pass
    return out


def alive(pid: int) -> bool:
    try:
        with open(f"/proc/{pid}/stat") as f:
            return f.read().split(") ")[1][0] != "Z"
    except FileNotFoundError:
        return False


def cmd(pid: int) -> str:
    try:
        with open(f"/proc/{pid}/cmdline", "rb") as f:
            args = f.read().decode(errors="replace").split("\0")
            return "python -c " + args[args.index("-c") + 1][:60] if "-c" in args else " ".join(args)[:60]
    except FileNotFoundError:
        return "?"


def case(method: str | None) -> None:
    ctypes.CDLL(None).prctl(PR_SET_CHILD_SUBREAPER, 1)
    ctx = mp.get_context(method)
    p = ctx.Process(target=work)
    p.start()
    p.join()
    time.sleep(0.1)
    kids = [k for k in children(os.getpid()) if alive(k)]
    print(f"  start method {ctx.get_start_method()}: {len(kids)} children alive after join + 100 ms")
    for k in kids:
        print(f"    {k} {cmd(k)}")
    for k in kids:
        os.kill(k, signal.SIGTERM)
    time.sleep(0.1)
    left = [k for k in kids if alive(k)]
    print(f"  after SIGTERM + 100 ms: {len(left)} still alive {left}")
    for k in left:
        os.kill(k, signal.SIGKILL)
    sys.stdout.flush()
    os._exit(0)


if __name__ == "__main__":
    method = sys.argv[1] if len(sys.argv) > 1 else None
    build = "free-threaded" if hasattr(sys, "_is_gil_enabled") and not sys._is_gil_enabled() else "GIL"
    print(f"{sys.version.split()[0]} {build}, default start method {mp.get_context().get_start_method()}", flush=True)
    pid = os.fork()
    if pid == 0:
        case(method)
    os.waitpid(pid, 0)
```

</details>

Assisted-by: Claude:claude-opus-5-5

