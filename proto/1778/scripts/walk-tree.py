"""Time one walk of a tree: each file's lstat, as the watch of the tree reads it.

Usage: python -I walk-tree.py <folder>...
Prints, per folder: the file count and the median of 5 walks after 1 warmup.
The record's walk (purba checkout, 60,848 files: 269-387 ms) counts .git too.
"""

import os
import statistics
import sys
import time


def walk(root: str) -> int:
    files = 0
    for folder, _, names in os.walk(root):
        for name in names:
            os.lstat(os.path.join(folder, name))
            files += 1
    return files


for root in sys.argv[1:]:
    walk(root)
    times = []
    for _ in range(5):
        start = time.perf_counter()
        files = walk(root)
        times.append((time.perf_counter() - start) * 1000)
    print(f"{root}: {files} files, walk {statistics.median(times):.1f} ms (median of 5)")
