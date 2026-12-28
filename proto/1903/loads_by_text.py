"""As loads.py's `shared`, but the libraries come from the text of the test modules alone:
each absolute import at a module's top level that two or more test modules name.

usage: loads_by_text.py <suite> <root> <glob>...
"""
import ast
import json
import os
import sys
import time
from collections import Counter
from pathlib import Path

import pytest  # noqa: F401  in both measures, so that neither counts it
from _pytest.pathlib import import_path

suite, root = sys.argv[1], Path(sys.argv[2]).resolve()
files = sorted({p for g in sys.argv[3:] for p in root.glob(g)})
os.chdir(root)


def names(path):
    found = set()
    for node in ast.parse(path.read_bytes()).body:
        if isinstance(node, ast.Import):
            found |= {a.name for a in node.names}
        elif isinstance(node, ast.ImportFrom) and node.level == 0:
            found.add(node.module)
    return found


def load(path):
    r, w = os.pipe()
    start = time.perf_counter()
    pid = os.fork()
    if pid == 0:
        devnull = os.open(os.devnull, os.O_WRONLY)
        os.dup2(devnull, 1)
        os.dup2(devnull, 2)
        try:
            import_path(path, root=root, consider_namespace_packages=False)
            ok = b"1"
        except BaseException:
            ok = b"0"
        os.write(w, ok + str(time.perf_counter()).encode())
        os._exit(0)
    os.close(w)
    with os.fdopen(r, "rb") as f:
        got = f.read()
    os.waitpid(pid, 0)
    return float(got[1:]) - start if got[:1] == b"1" else 0.0


count = Counter(n for p in files for n in names(p))
shared = [n for n in count if count[n] >= 2 and not n.startswith("tests")]
start = time.perf_counter()
for n in shared:
    try:
        __import__(n)
    except BaseException:
        pass
once = time.perf_counter() - start
s = sum(load(p) for p in files)
print(json.dumps({"suite": suite, "by_text_s": round(s + once, 3), "once_s": round(once, 3), "names": len(shared)}))
