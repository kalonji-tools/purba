## Probe 6: a worker that gives work to its own executor after the stop

Head `6c8764b7`, against the old base `1fbce502`. Linux, on 2026-12-28, on CPython 3.12.15, 3.13.13 and 3.14.4. pytest 9.2.0 on 3.13.13. The wheel is `maturin build` of `95e7ed00`, and `git diff --stat 95e7ed00 6c8764b7 -- crates tests` prints nothing.

Each run is `timeout 8` of `purba test_worker.py`, of `python -m pytest -q -p no:cacheprovider test_worker.py`, or of a script that calls `test_one`. The folder's `pyproject.toml` holds `[tool.purba]`.

```python
import time
from concurrent.futures import ThreadPoolExecutor
POOL = []
def later():
    time.sleep(0.3)
    POOL[0].submit(print, "ran", flush=True)
def test_one():
    POOL.append(ThreadPoolExecutor(2))
    POOL[0].submit(later)
    assert int("41") == 41
```

Each version gave the same result.

| what ran | result |
|---|---|
| purba at `6c8764b7` | exit 0, `1 passed`, no `ran`, and no error |
| purba at `1fbce502` | `ran`, `1 passed`, then no end in 8 s |
| pytest, and a plain script | exit 0, no `ran`, and no error |
