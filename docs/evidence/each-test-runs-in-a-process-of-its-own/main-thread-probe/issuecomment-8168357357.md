## Probe 3: what a main thread that is done changes for the tester

**The head:** [`e18c9447`](https://github.com/kalonji-tools/purba/commit/e18c9447e054330519963570495beb4b98617463), against its base `f6816afa`. The wheel of the head is built from a tree with the same crates.

Linux, on CPython 3.12.15, 3.13.13, 3.14.4 and 3.14.10 free-threaded. Each run is `timeout 6 purba test_it.py` in a folder whose `pyproject.toml` holds `[tool.purba]`, or a script that calls the test in plain Python. The four versions agree in each row.

| the module | `f6816afa` | `e18c9447` | plain Python |
|---|---|---|---|
| 1. a worker of an executor waits for the main thread | no end in 6 s | no end in 6 s | no end in 6 s |
| 2. an `atexit` function forks a process, and that process leaves a thread | `passed`, exit 0, and the thread runs to its end | `passed`, exit 0, and the thread is cut off | exit 0, and the thread is cut off |
| 3. a daemon thread waits for the main thread, and raises while another thread runs | `passed`, exit 0 | `passed` and a project error, exit 4 | prints the traceback, exit 0 |

A module that differs from module 3 in one line has a daemon thread that sleeps 0.2 s in place of the wait. It gets the project error on `f6816afa` too, with exit 4.

<details><summary>Module 1</summary>

```python
import threading
from concurrent.futures import ThreadPoolExecutor

POOLS = []


def test_worker_waits_for_main() -> None:
    pool = ThreadPoolExecutor(1)
    POOLS.append(pool)
    pool.submit(threading.main_thread().join)
    assert int("41") == 41
```

</details>

<details><summary>Module 2</summary>

The file `ended` says that the thread ran to its end.

```python
import atexit
import multiprocessing
import threading
import time
from pathlib import Path


def slow() -> None:
    time.sleep(0.5)
    Path("ended").write_text("child thread ran to its end")


def child() -> None:
    threading.Thread(target=slow).start()


def ended() -> None:
    process = multiprocessing.get_context("fork").Process(target=child)
    process.start()
    process.join()


def test_forks_in_atexit() -> None:
    atexit.register(ended)
    assert int("41") == 41
```

</details>

<details><summary>Module 3</summary>

```python
import threading
import time


def late() -> None:
    threading.main_thread().join()
    raise ValueError("daemon")


def test_daemon_waits_for_main_then_raises() -> None:
    threading.Thread(target=late, name="late", daemon=True).start()
    threading.Thread(target=time.sleep, args=(0.6,)).start()
    assert int("41") == 41
```

</details>

Assisted-by: Claude:claude-opus-5-6
