## Probe: a generator function, `@contextmanager`, and when the rest after a `yield` runs

CPython 3.12.15 (`uv python find 3.12.15`), Linux x86_64. The two files are below the output.

- A function with a `yield` in a branch that never runs is a generator function, and its call gives an iterator.
- A function under `@contextmanager` is no generator function, and its call gives a context manager.
- The rest after a `yield` runs when the reader reads the generator to its end (B), and a `finally` around the `yield` runs when the generator is dropped after a `next` (C). Without a read, or for a context manager that no `with` enters, it does not run (A, D, E).

```text
$ cd probe && python3.12 probe.py
python 3.12.15
isgeneratorfunction(temp_db)                True
isgeneratorfunction(dead_branch)            True
isgeneratorfunction(managed_db)             False
isgeneratorfunction(unwrap(managed_db))     True
dead_branch() is an Iterator                True
temp_db() is an Iterator                    True
managed_db() is an AbstractContextManager   True
A: a call alone; LOG                        []
B: list() reads to the end; LOG             ['temp_db: rest ran']
C: next(), then dropped; LOG                ['with_finally: finally ran']
D: next(), then dropped, no finally; LOG    []
E: @contextmanager not entered; LOG         []
F: @contextmanager entered by with; LOG     ['managed_db: rest ran']
```

<details>
<summary><code>probe.py</code></summary>

```python
"""#1514 probe: generator functions, @contextmanager, and when the rest after a yield runs."""

import gc
import inspect
import sys
from collections.abc import Iterator
from contextlib import AbstractContextManager

import fixtures as f

print("python", sys.version.split()[0])
print("isgeneratorfunction(temp_db)               ", inspect.isgeneratorfunction(f.temp_db))
print("isgeneratorfunction(dead_branch)           ", inspect.isgeneratorfunction(f.dead_branch))
print("isgeneratorfunction(managed_db)            ", inspect.isgeneratorfunction(f.managed_db))
print("isgeneratorfunction(unwrap(managed_db))    ", inspect.isgeneratorfunction(inspect.unwrap(f.managed_db)))
print("dead_branch() is an Iterator               ", isinstance(f.dead_branch(), Iterator))
print("temp_db() is an Iterator                   ", isinstance(f.temp_db(), Iterator))
print("managed_db() is an AbstractContextManager  ", isinstance(f.managed_db(), AbstractContextManager))

f.LOG.clear()
g = f.temp_db()
print("A: a call alone; LOG                       ", f.LOG)
del g
gc.collect()

f.LOG.clear()
list(f.temp_db())
print("B: list() reads to the end; LOG            ", f.LOG)

f.LOG.clear()
g = f.with_finally()
next(g)
del g
gc.collect()
print("C: next(), then dropped; LOG               ", f.LOG)

f.LOG.clear()
g = f.temp_db()
next(g)
del g
gc.collect()
print("D: next(), then dropped, no finally; LOG   ", f.LOG)

f.LOG.clear()
cm = f.managed_db()
del cm
gc.collect()
print("E: @contextmanager not entered; LOG        ", f.LOG)

f.LOG.clear()
with f.managed_db() as path:
    pass
print("F: @contextmanager entered by with; LOG    ", f.LOG)
```

</details>

<details>
<summary><code>fixtures.py</code></summary>

```python
"""Fixtures for the #1514 probe: what Python makes of a fixture whose function yields."""

from collections.abc import Iterator
from contextlib import contextmanager

LOG: list[str] = []


def temp_db() -> Iterator[str]:  # the pytest form: yield, then the rest
    yield "db.sqlite"
    LOG.append("temp_db: rest ran")


def dead_branch() -> str:  # a yield in a branch that never runs
    if False:
        yield "never"
    return "value"


def with_finally() -> Iterator[str]:  # the rest in a finally
    try:
        yield "db.sqlite"
    finally:
        LOG.append("with_finally: finally ran")


@contextmanager
def managed_db() -> Iterator[str]:  # a generator under contextmanager
    yield "db.sqlite"
    LOG.append("managed_db: rest ran")
```

</details>

Assisted-by: Claude:claude-opus-5-5
