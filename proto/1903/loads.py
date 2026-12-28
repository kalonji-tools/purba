"""Times the load of each test module of a suite in a process of its own.

own    : each fork starts from an interpreter that holds pytest and nothing of the suite,
         as each zygote of purba starts from a process that loaded no module.
shared : each fork starts from an interpreter that already holds each library module that
         two or more test modules import (an upper bound: found by running, not by text).

usage: loads.py <suite> <root> <glob>...
"""
import json
import os
import statistics
import sys
import time
from collections import Counter
from pathlib import Path

import pytest  # noqa: F401  purba's tests import no pytest, so no measure counts it
from _pytest.pathlib import import_path

suite, root = sys.argv[1], Path(sys.argv[2]).resolve()
files = sorted({p for g in sys.argv[3:] for p in root.glob(g)})
os.chdir(root)


def load(path):
    """Fork, import `path` there; give (seconds from fork to end, modules, error)."""
    r, w = os.pipe()
    start = time.perf_counter()
    pid = os.fork()
    if pid == 0:
        os.close(r)
        devnull = os.open(os.devnull, os.O_WRONLY)
        os.dup2(devnull, 1)
        os.dup2(devnull, 2)
        before, error = set(sys.modules), None
        try:
            import_path(path, root=root, consider_namespace_packages=False)
        except BaseException as e:
            error = f"{type(e).__name__}: {e}"[:120]
        done = time.perf_counter()
        # CLOCK_MONOTONIC is one clock for both processes
        new = [m for m in list(sys.modules) if m not in before]
        with os.fdopen(w, "w") as f:
            json.dump([done, new, error], f)
        os._exit(0)
    os.close(w)
    with os.fdopen(r) as f:
        done, new, error = json.load(f)
    os.waitpid(pid, 0)
    return done - start, new, error


def total(paths):
    return sum(load(p)[0] for p in paths)


first = {p: load(p) for p in files}  # also warms the .pyc files
ok = [p for p in files if first[p][2] is None]
failed = {str(p.relative_to(root)): first[p][2] for p in files if first[p][2]}
own = [total(ok) for _ in range(3)]

count = Counter(m for p in ok for m in first[p][1])
own_names = {p.stem for p in files}
shared = [
    m
    for p in ok
    for m in first[p][1]
    if count[m] >= 2 and m.rsplit(".", 1)[-1] not in own_names and "conftest" not in m
]
shared = list(dict.fromkeys(shared))
start = time.perf_counter()
skipped = 0
for m in shared:
    try:
        __import__(m)
    except BaseException:
        skipped += 1
once = time.perf_counter() - start
with_shared = [total(ok) for _ in range(3)]

print(
    json.dumps(
        {
            "suite": suite,
            "modules": len(files),
            "loaded": len(ok),
            "failed": failed,
            "own_s": round(statistics.median(own), 3),
            "own_runs": [round(x, 3) for x in own],
            "shared_s": round(statistics.median(with_shared) + once, 3),
            "shared_runs": [round(x, 3) for x in with_shared],
            "once_s": round(once, 3),
            "shared_modules": len(shared),
            "shared_not_imported": skipped,
        }
    )
)
