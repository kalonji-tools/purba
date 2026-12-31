"""cost.py <venv> <venv> <tests> <runs>: the wall time of a run under each wheel, in turn."""
import random, shutil, statistics, subprocess, sys, tempfile, time
from pathlib import Path

venvs, tests, runs = sys.argv[1:3], int(sys.argv[3]), int(sys.argv[4])
folder = Path(tempfile.mkdtemp(prefix="cost-1966-"))
(folder / "pyproject.toml").write_text("[tool.purba]\n")
(folder / "test_cost.py").write_text(
    "".join(f"def test_{n}() -> None:\n    assert {n} == {n}\n    assert 1 == 1\n" for n in range(tests))
)
took = {venv: [] for venv in venvs}
for _ in range(runs):
    for venv in random.sample(venvs, 2):
        start = time.perf_counter()
        # `timeout` ends a run that hangs. The one of Python looks only each 50 ms.
        done = subprocess.run(["timeout", "30", f"{venv}/bin/purba", "--random-seed", "1", "test_cost.py"], cwd=folder, stdout=subprocess.DEVNULL)
        took[venv].append((time.perf_counter() - start) * 1000)
        assert done.returncode == 0, done
shutil.rmtree(folder)
for venv, each in took.items():
    low, middle, high = statistics.quantiles(each, n=4)
    print(f"{tests:3} tests {Path(venv).name:12} n={runs:3} median {middle:8.2f} ms, middle half {low:.2f} to {high:.2f}, longest {max(each):.2f}", flush=True)
