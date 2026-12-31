"""audit.py <purba>...: the time of one audit event in a test, median of 5 runs each, in turn."""

import re
import statistics
import subprocess
import sys
import tempfile
from pathlib import Path

TEST = """
import sys
import time


def test_events() -> None:
    start = time.perf_counter()
    for _ in range(200_000):
        sys.audit("purba.probe", 1)
    took = time.perf_counter() - start
    print("ns", round(took * 1e9 / 200_000))
    got = 1
    assert got == 2
"""
took = {purba: [] for purba in sys.argv[1:]}
with tempfile.TemporaryDirectory() as folder:
    Path(folder, "pyproject.toml").write_text("[tool.purba]\n")
    Path(folder, "test_a.py").write_text(TEST)
    for _ in range(5):
        for purba, each in took.items():
            run = subprocess.run([purba], cwd=folder, capture_output=True, text=True)
            each.append(int(re.search(r"ns (\d+)", run.stdout)[1]))
for purba, each in took.items():
    print(f"{Path(purba).parts[-3]}: {statistics.median(each)} ns an event, from {min(each)} to {max(each)}")
