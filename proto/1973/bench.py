"""bench.py [lean]: seconds of each build and count, the least and the median of the runs, which go in turn.

Each module imports the standard modules that purba's own code imports in a case. With `lean`, it imports only `time`:
one case at a time then pays for those imports in each test, and cases side by side pay once, in the zygote.
"""
import statistics, subprocess, sys, time
LEAN = "lean" in sys.argv
HELD = "time" if LEAN else "ast, dis, inspect, linecache, re, time, tokenize, typing, weakref"
def module(name, count, body):
    with open(name, "w") as out:
        out.write(f"import {HELD}  # noqa\n\n\ndef spin(n):\n    total = 0\n    for i in range(n):\n        total += i\n    return total\n")
        for i in range(count):
            out.write(f"\n\ndef test_{i}():\n{body}")
module("test_b_tiny.py", 300, "    got = spin(3)\n    assert got == 3\n")
module("test_b_cpu.py", 60, "    got = spin(1_200_000)\n    assert got == 719999400000\n")
module("test_b_wait.py", 60, "    time.sleep(0.05)\n    got = 1\n    assert got == 1\n")
builds = [("main", None), ("proto", 1), ("proto", 2), ("proto", 4), ("proto", 8), ("proto", 16), ("proto", 22)]
for name in ["test_b_tiny.py"] if LEAN else ["test_b_tiny.py", "test_b_cpu.py", "test_b_wait.py"]:
    took = {b: [] for b in builds}
    for _ in range(3 if LEAN or "tiny" not in name else 7):
        for venv, n in builds:
            command = [f"/tmp/claude-1973/venv-{venv}-3.14/bin/purba", "--random-seed", "81", *(["--cases-at-once", str(n)] if n else []), name]
            start = time.perf_counter(); run = subprocess.run(command, capture_output=True, text=True); took[venv, n].append(time.perf_counter() - start)
            assert run.returncode == 0, run.stdout[-400:] + run.stderr
    print(name, "; ".join(f"{v}{'' if n is None else f' at {n}'}: {min(t):.3f} / {statistics.median(t):.3f}" for (v, n), t in took.items()))
