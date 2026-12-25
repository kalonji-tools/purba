"""Read the raw output of time-purba.sh and print purba's cost of a case.

Usage: python -I summarize-purba.py /tmp/claude-t2-1778/raw/purba
"""

import json
import re
import statistics
import sys
from collections import Counter
from pathlib import Path

out = Path(sys.argv[1])


def wall(m: str) -> float:
    """Median wall time of a module, in ms."""
    data = json.loads((out / f"wall-{m}.json").read_text())
    # hyperfine 2.0: each run is a measurement with its own wall clock.
    runs = data["results"][0]["measurements"]
    return statistics.median(r["time_wall_clock"]["value"] for r in runs) * 1000


def cpu(m: str) -> tuple[float, float]:
    """Median own and children CPU of a module, in ms."""
    rows = [line.split() for line in (out / f"cpu-{m}.txt").read_text().splitlines()]
    own = statistics.median(float(r[3]) for r in rows) * 1000
    children = statistics.median(float(r[5]) for r in rows) * 1000
    return own, children


def clones(m: str) -> list[float]:
    """Duration of each clone that the zygote made, in ms."""
    by_pid: dict[str, list[float]] = {}
    for line in (out / f"strace-clone-{m}.txt").read_text().splitlines():
        hit = re.match(r"(\d+) +clone.*<([\d.]+)>$", line)
        if hit:
            by_pid.setdefault(hit[1], []).append(float(hit[2]) * 1000)
    # The zygote is the pid that cloned most: one test's process per test.
    return max(by_pid.values(), key=len)


def pycs(m: str) -> list[int]:
    """Count of .pyc files each test's process opened, for each test's process."""
    counts = Counter()
    pids = []
    for line in (out / f"strace-openat-{m}.txt").read_text().splitlines():
        pid = line.split()[0]
        if pid not in pids:
            pids.append(pid)
        if ".pyc" in line:
            counts[pid] += 1
    # The first pid is purba, the second the zygote; the rest are test processes.
    return [counts[p] for p in pids[2:]]


w = {m: wall(m) for m in (
    "trivial_10", "trivial_100", "trivial_1000", "warm_10", "warm_100", "warm_1000",
    "three_10", "three_100", "thread_10", "thread_100", "replay_10", "replay_100",
)}
print("median wall, ms (5 runs):")
for m, ms in w.items():
    print(f"  {m:13} {ms:9.1f}")

case = (w["trivial_1000"] - w["trivial_100"]) / 900
warm = (w["warm_1000"] - w["warm_100"]) / 900
print(f"\na case, trivial test        {case:7.2f} ms  (slope 100 -> 1000)")
print(f"a case, warm zygote         {warm:7.2f} ms  (the zygote holds inspect, typing, weakref)")
print(f"  so the imports in a case  {case - warm:7.2f} ms  ({(case - warm) / case:.0%} of a case)")
print(f"start of a run, fixed       {w['trivial_100'] - 100 * case:7.1f} ms")
print(f"a fork that reads alone     {(w['three_100'] - w['trivial_100']) / 200:7.2f} ms each  (3 vs 1 expectation, N=100)")
print(f"a thread started            {(w['thread_100'] - w['trivial_100']) / 100:7.2f} ms a case")
print(f"a replay                    {(w['replay_100'] - w['thread_100']) / 200:7.2f} ms each  (2 replays a case, N=100)")

own1, ch1 = cpu("trivial_100")
own2, ch2 = cpu("trivial_1000")
wown1, wch1 = cpu("warm_100")
wown2, wch2 = cpu("warm_1000")
print("\nCPU, median of 3, ms (own = purba's process; children = zygote + each test's process):")
for m, (o, c) in {"trivial_100": (own1, ch1), "trivial_1000": (own2, ch2),
                  "warm_100": (wown1, wch1), "warm_1000": (wown2, wch2)}.items():
    print(f"  {m:13} own {o:8.0f}  children {c:8.0f}")
print(f"a case, trivial: own {(own2 - own1) / 900:6.3f} ms, children {(ch2 - ch1) / 900:6.2f} ms")
print(f"a case, warm:    own {(wown2 - wown1) / 900:6.3f} ms, children {(wch2 - wch1) / 900:6.2f} ms")
print("  (CPU ticks are 10 ms; own rounds to whole ticks per run)")

for m in ("trivial_1000", "warm_1000"):
    d = sorted(clones(m))
    print(f"\nclone in the zygote, {m}: {len(d)} clones, median {statistics.median(d):.3f} ms, "
          f"p90 {d[int(len(d) * 0.9)]:.3f} ms (strace -T, clone alone traced)")

for m in ("trivial_10", "warm_10"):
    c = pycs(m)
    print(f".pyc opened by each test's process, {m}: {c}")

print("\ntemporary directory, make + remove:", (out / "tmpdir.txt").read_text().strip())
