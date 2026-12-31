"""cost.py <rounds> <name=purba>...: what the held text costs, for each purba in turn.

Each round runs each purba once on each project, so a slow moment reaches all of them.
Prints the median and the least time, and the median of what each purba adds in a round
to the first one, for one case or one module.
"""

import os
import statistics
import subprocess
import sys
import tempfile
import time

rounds, *given = sys.argv[1:]
purbas = [item.split("=", 1) for item in given]

SILENT = "def test_{0}() -> None:\n    got = {0}\n    assert got == {0}\n\n\n"
WRITES = "def test_{0}() -> None:\n    print('x' * 1023)\n    got = {0}\n    assert got == {0}\n\n\n"
LONG = (
    "import os\n\n\ndef test_long() -> None:\n    for _ in range(1600):\n"
    "        os.write(1, b'y' * 65535 + b'\\n')\n    got = 1\n    assert got == {0}\n"
)
PROJECTS = {
    "30 silent cases": ({"test_a.py": "".join(SILENT.format(n) for n in range(30))}, 30),
    "30 cases of 1 KB": ({"test_a.py": "".join(WRITES.format(n) for n in range(30))}, 30),
    "20 modules": ({f"test_{n}.py": SILENT.format(n) for n in range(20)}, 20),
    "a pass of 100 MB": ({"test_a.py": LONG.format(1)}, 1),
    "a failure of 100 MB": ({"test_a.py": LONG.format(2)}, 1),
}

WANTED = os.environ.get("PROJECTS", "")

with tempfile.TemporaryDirectory() as folder:
    for project, (files, parts) in PROJECTS.items():
        if WANTED not in project:
            continue
        run = os.path.join(folder, project.replace(" ", "-"))
        os.mkdir(run)
        for name, text in {**files, "pyproject.toml": "[tool.purba]\n"}.items():
            with open(os.path.join(run, name), "w") as file:
                file.write(text)
        took: dict[str, list[float]] = {name: [] for name, _ in purbas}
        for turn in range(int(rounds) + 1):
            for name, purba in purbas if turn % 2 else purbas[::-1]:
                start = time.perf_counter()
                subprocess.run(
                    [purba, "--random-seed", "1"],
                    cwd=run,
                    stdin=subprocess.DEVNULL,
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                    check=False,
                )
                took[name].append(time.perf_counter() - start)
        print(f"{project}:", flush=True)
        first = took[purbas[0][0]][1:]
        for name, _ in purbas:
            each = took[name][1:]  # the first round fills the caches
            adds = statistics.median(b - a for a, b in zip(first, each, strict=True))
            print(
                f"  {name:<8} median {statistics.median(each) * 1000:7.1f} ms, "
                f"least {min(each) * 1000:7.1f} ms, adds {adds * 1e6 / parts:9.0f} us each"
            )
