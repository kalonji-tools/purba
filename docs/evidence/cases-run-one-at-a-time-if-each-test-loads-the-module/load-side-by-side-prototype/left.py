"""What does the load of one test module leave? Prints one JSON line.

Usage: left.py ROOT FILE. The lists come just before and just after the import
of FILE, as the zygote's do, in a fresh process of the suite's own interpreter.
With PYTEST_FIRST set, pytest loads before the first list. No conftest.py loads.
"""

import importlib
import json
import os
import sys
import threading
from pathlib import Path


def fds():
    out = {}
    for fd in os.listdir("/proc/self/fd"):
        try:
            out[fd] = os.readlink(f"/proc/self/fd/{fd}")
        except OSError:
            pass
    return out


def maps():
    out = set()
    for line in Path("/proc/self/maps").read_text().splitlines():
        part = line.split(maxsplit=5)
        if part[1][3] == "s":
            out.add((part[0], part[5] if len(part) > 5 else ""))
    return out


def children():
    return Path(f"/proc/self/task/{os.getpid()}/children").read_text().split()


root, file = Path(sys.argv[1]), Path(sys.argv[2])
if "PYTEST_FIRST" in os.environ:
    import pytest  # noqa: F401

base = file.parent
while (base / "__init__.py").exists():
    base = base.parent
name = ".".join(file.relative_to(base).with_suffix("").parts)
sys.path[:0] = [str(base), str(root)]
os.chdir(root)
before = fds(), maps(), set(threading.enumerate()), children()
row = {"file": str(file.relative_to(root))}
try:
    importlib.import_module(name)
except BaseException as error:  # noqa: BLE001
    row["raised"] = f"{type(error).__name__}: {error}"[:120]
after = fds(), maps(), set(threading.enumerate()), children()
row["fds"] = [v for k, v in after[0].items() if before[0].get(k) != v and "/proc/" not in v]
row["maps"] = [m[1] for m in after[1] - before[1]]
row["threads"] = [t.name for t in after[2] - before[2]]
row["children"] = len(set(after[3]) - set(before[3]))
print(json.dumps(row), flush=True)
os._exit(0)
