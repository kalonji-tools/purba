"""Item 8 of #1437: what the runner's walk of a tree costs, and what a fingerprint of one SQLite
file costs, by its bytes and by its rows. Each time is the median of five runs, with a warm page
cache.

    python cost.py <scratch folder> <tree …>
"""

from __future__ import annotations

import hashlib
import sqlite3
import statistics
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import run  # noqa: E402

from library import dumped  # noqa: E402


def median(fn: object, times: int = 5) -> float:
    took = []
    for _ in range(times):
        began = time.perf_counter()
        fn()  # type: ignore[operator]
        took.append(time.perf_counter() - began)
    return statistics.median(took)


scratch = Path(sys.argv[1])
run.JOBS[:] = [str(scratch / "no-jobs")]
run.TMP = str(scratch / "no-tmp")
print("walk of a tree, once (a case walks it twice: before and after)")
for tree in sys.argv[2:]:
    files = len(run.walk(tree))
    print(f"  {files:>7} files  {median(lambda: run.walk(tree)) * 1000:8.1f} ms  {tree}")

print("fingerprint of one SQLite file")
for rows in (10_000, 100_000, 1_000_000):
    path = scratch / f"rows-{rows}.db"
    with sqlite3.connect(path) as db:
        db.execute("create table users (id integer primary key, name text)")
        db.executemany(
            "insert into users (name) values (?)", ((f"user number {i:09d}",) for i in range(rows))
        )
    size = path.stat().st_size / 2**20
    by_bytes = median(lambda: hashlib.sha256(path.read_bytes()).hexdigest())
    by_rows = median(lambda: dumped(path))
    print(
        f"  {rows:>9} rows {size:7.1f} MiB  bytes {by_bytes * 1000:8.1f} ms  "
        f"rows (iterdump) {by_rows * 1000:8.1f} ms"
    )
    path.unlink()
