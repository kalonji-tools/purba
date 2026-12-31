"""End purba at random moments of a run, and count the runs that leave a process.

    python stress.py <venv> <kill|twice> <runs> <seed>

`kill` sends purba SIGKILL. `twice` sends purba alone two SIGTERM, 0 to 5 ms apart.
The run holds a stock, a fork for an expectation alone, a replay and a fork hook.
"""

import os
import random
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import uuid
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

venv, how, runs, seed = Path(sys.argv[1]).resolve(), sys.argv[2], int(sys.argv[3]), sys.argv[4]
MODULE = """
import os, threading, time
from pathlib import Path
from purba import Checkpoints, Fingerprints, use

ROW = Path(os.environ["PROBE_OUT"]) / "row"
os.register_at_fork(after_in_child=lambda: time.sleep(0.01))

class Row(Checkpoints[Path, None], Fingerprints[Path]):
    def open(self) -> Path:
        ROW.write_text("clean")
        return ROW
    def checkpoint(self, value: Path, /) -> None:
        return None
    def restore(self, value: Path, checkpoint: None, /) -> None:
        value.write_text("clean")
    def fingerprint(self, value: Path, /) -> object:
        return value.read_text()

def slow(value):
    time.sleep(0.02)
    return value

def test_reads(row: Path = use(Row)) -> None:
    row.write_text("dirty")
    got = slow(1)
    assert got == 1
    assert slow(2) == 2
    assert slow(3) == 3

def test_replays(row: Path = use(Row)) -> None:
    threading.Thread(target=time.sleep, args=(0.05,)).start()
    row.write_text("dirty")
    got = slow(1)
    assert got == 1
    assert slow(2) == 2

def test_hangs(row: Path = use(Row)) -> None:
    row.write_text("dirty")
    time.sleep(30)
    assert row.read_text() == "dirty"
"""


def alive(probe):
    found = []
    for entry in os.scandir("/proc"):
        if entry.name.isdigit():
            try:
                if probe in Path(entry.path, "environ").read_bytes():
                    state = Path(entry.path, "stat").read_text().rsplit(")", 1)[1].split()[0]
                    if state not in "ZX":
                        found.append(int(entry.name))
            except OSError:
                pass
    return found


def run(after):
    folder = Path(tempfile.mkdtemp(prefix="stress-1966-"))
    (folder / "run").mkdir()
    (folder / "run/pyproject.toml").write_text("[tool.purba]\n")
    (folder / "run/test_stress.py").write_text(MODULE)
    probe = uuid.uuid4().hex
    child = subprocess.Popen(
        [venv / "bin/purba", "test_stress.py"],
        cwd=folder / "run",
        env=dict(os.environ, PROBE=probe, PROBE_OUT=str(folder)),
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        process_group=0,
    )
    time.sleep(after)
    if how == "kill":
        child.kill()
    else:
        child.send_signal(signal.SIGTERM)
        time.sleep(random.random() / 200)
        child.send_signal(signal.SIGTERM)
    child.wait()
    start = time.monotonic()
    while (left := alive(probe.encode())) and time.monotonic() - start < 12:
        time.sleep(0.01)
    took = time.monotonic() - start
    for pid in left:
        os.kill(pid, signal.SIGKILL)
    row = folder / "row"
    stock = row.read_text() if row.exists() else "none"
    shutil.rmtree(folder)
    return len(left) > 0, took, stock, after


random.seed(seed)
with ThreadPoolExecutor(8) as pool:
    gave = list(pool.map(run, [random.uniform(0.02, 1.2) for _ in range(runs)]))
stocks = [stock for _, _, stock, _ in gave]
print(
    f"{venv.name} {how}: {sum(left for left, *_ in gave)} of {runs} runs left a process after 12 s;"
    f" longest {max(took for left, took, *_ in gave if not left or True):.2f} s;"
    f" stock clean {stocks.count('clean')}, dirty {stocks.count('dirty')}, never opened {stocks.count('none')}"
)
