## Probe 4: what a thread that outlives its test may do

Head `3070ee3b`, against the base `1fbce502`. Linux, on 2026-12-28. CPython 3.12.15, 3.13.13 and 3.14.4, and 3.14.10 free-threaded for the head. pytest 9.2.0.

The library in a wheel that `maturin build` makes of `3070ee3b` is the one that probe 3 ran, byte for byte. So probe 3 holds for this head. `git diff --stat 912c2170 3070ee3b -- crates tests` prints nothing.

Each module ran in a folder whose `pyproject.toml` holds `[tool.purba]`, as `timeout -s KILL 6 purba test_<module>.py` and `timeout -s KILL 6 python -m pytest -q -p no:cacheprovider test_<module>.py`.

`test_work.py`:

```python
import threading
import time
from concurrent.futures import ThreadPoolExecutor
def late():
    time.sleep(0.3)
    ThreadPoolExecutor(1).submit(int)
def test_one():
    threading.Thread(target=late).start()
    assert int("41") == 41
```

`test_open.py`:

```python
import threading
import time
from concurrent.futures import ThreadPoolExecutor
def late():
    time.sleep(0.3)
    ThreadPoolExecutor(1)
def test_one():
    threading.Thread(target=late).start()
    assert int("41") == 41
```

`test_load.py`:

```python
import threading
import time
def late():
    time.sleep(0.3)
    from concurrent.futures import ThreadPoolExecutor
def test_one():
    threading.Thread(target=late).start()
    assert int("41") == 41
```

`test_atexit.py`:

```python
import atexit
from concurrent.futures import ThreadPoolExecutor
def leave():
    ThreadPoolExecutor(1).submit(int)
def test_one():
    atexit.register(leave)
    assert int("41") == 41
```

`test_timer.py`:

```python
import threading
def tick():
    threading.Timer(0.2, tick).start()
def test_one():
    tick()
    assert int("41") == 41
```

Each version gave the same result.

| module | `1fbce502` | `3070ee3b` | pytest |
|---|---|---|---|
| `work` | exit 0, `1 passed` | exit 4, `1 passed; 1 project error`, `RuntimeError: cannot schedule new futures after interpreter shutdown` | exit 0, `1 passed`, and the same `RuntimeError` on stderr |
| `open` | exit 0, `1 passed` | exit 0, `1 passed` | exit 0, `1 passed` |
| `load` | exit 0, `1 passed` | exit 4, `1 passed; 1 project error`, `RuntimeError: can't register atexit after shutdown` | exit 0, `1 passed`, and the same `RuntimeError` on stderr |
| `atexit` | exit 0, `1 passed` | exit 0, `1 passed`, and `RuntimeError: cannot schedule new futures after interpreter shutdown` on stderr | the same as `3070ee3b` |
| `timer` | exit 0, `1 passed` | **no end in 6 s** | `1 passed`, then no end in 6 s |
