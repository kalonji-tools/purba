"""What a deep copy costs in a test. Each round runs each purba once.

usage: cost.py <rounds> <name>=<purba>...
"""

import pathlib
import re
import statistics
import subprocess
import sys
import tempfile

TEST = """\
import copy
import time


def test_copies() -> None:
    rows = [{"a": [n]} for n in range(20_000)]
    start = time.perf_counter()
    copy.deepcopy(rows)
    took = time.perf_counter() - start
    assert took == 0
"""

rounds, *named = sys.argv[1:]
purbas = dict(each.split("=", 1) for each in named)
took: dict[str, list[float]] = {name: [] for name in purbas}
with tempfile.TemporaryDirectory() as folder:
    pathlib.Path(folder, "pyproject.toml").write_text("[tool.purba]\n")
    pathlib.Path(folder, "test_copies.py").write_text(TEST)
    for _ in range(int(rounds)):
        for name, purba in purbas.items():
            run = subprocess.run(
                [purba],
                cwd=folder,
                stdin=subprocess.DEVNULL,
                capture_output=True,
                text=True,
                check=False,
            )
            read = re.search(r"reading +([0-9.e-]+)", run.stdout)
            assert read, run.stdout
            took[name].append(float(read[1]) * 1000)
print(f"{rounds} rounds")
for name, each in took.items():
    print(f"{name}: median {statistics.median(each):.1f} ms, least {min(each):.1f} ms")
