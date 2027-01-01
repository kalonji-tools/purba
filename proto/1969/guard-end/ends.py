"""ends.py <name=purba>...: when purba and each process that it started end, after the last SIGTERM.

Each run lasts about 2 s. `strace` gives the times, so this runs on Linux alone.
"""
import fcntl
import os
import signal
import subprocess
import sys
import tempfile
import time


def children(pid: int) -> list[int]:
    return [int(child) for child in open(f"/proc/{pid}/task/{pid}/children").read().split()]


def run(purba: str, full: bool, signals: int) -> None:
    read, write = os.pipe()
    if full:
        fcntl.fcntl(write, fcntl.F_SETFL, os.O_NONBLOCK)
        try:
            while True:
                os.write(write, b"x" * 4096)
        except BlockingIOError:
            fcntl.fcntl(write, fcntl.F_SETFL, 0)
    trace = tempfile.mktemp()
    strace = subprocess.Popen(["strace", "-f", "-q", "-ttt", "-e", "trace=kill", "-o", trace, purba, "test_held.py"],
                              stdout=write, stderr=subprocess.DEVNULL, start_new_session=True)
    time.sleep(1.5)
    [pid] = children(strace.pid)
    guard, zygote = children(pid)
    [test] = children(zygote)
    for _ in range(signals):
        last = time.time()
        try:
            os.kill(pid, signal.SIGTERM)
        except ProcessLookupError:
            print("   purba had ended before the last SIGTERM")
        time.sleep(0.15)
    strace.wait()
    ends = {}
    for line in open(trace):
        who, at, what = line.split(None, 2)
        if what.startswith("+++"):
            ends[int(who)] = (float(at) - last, what.strip(" +\n"))
    for name, who in (("the test", test), ("the zygote", zygote), ("the guard", guard), ("purba", pid)):
        print(f"   {name:<10} {ends[who][0]:6.3f} s, {ends[who][1]}")


for full, signals in ((False, 2), (True, 2), (True, 3)):
    for pair in sys.argv[1:]:
        name, purba = pair.split("=", 1)
        print(f"== {name}, {signals} SIGTERM, {'a stdout that is full and that nobody reads' if full else 'a stdout with room'}")
        run(purba, full, signals)
