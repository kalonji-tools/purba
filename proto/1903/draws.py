"""PROTOTYPE (#1903), throwaway: what do two modules draw from `random` as they load, behind one holder?

The holder gives each zygote its own state of `random`. purba seeds nothing here.

usage: python -I draws.py <purba>
"""
import os
import subprocess
import sys
import tempfile
from pathlib import Path

purba = str(Path(sys.argv[1]).absolute())
LIBS = {"imports random": "import random\n", "calls random.seed(0)": "import random\nrandom.seed(0)\n"}
WAYS = {"today": {}, "a holder": {"PURBA_PROTO_SHARE": "lead", "PURBA_PROTO_ALWAYS": "1"}}
TEST = "import lib\nimport random\n\nX = random.random()\n\n\ndef test_a() -> None:\n    got = X\n    assert got == 9\n"

for does, text in LIBS.items():
    for way, extra in WAYS.items():
        alike = 0
        for _ in range(20):
            with tempfile.TemporaryDirectory(prefix="purba-1903-") as home:
                home = Path(home)
                (home / "libs").mkdir()
                (home / "libs" / "lib.py").write_text(text)
                (home / "project").mkdir()
                (home / "project" / "pyproject.toml").write_text("[tool.purba]\n")
                for number in (1, 2):
                    (home / "project" / f"test_{number}.py").write_text(TEST)
                env = {"PATH": os.environ["PATH"], "HOME": str(home), "PYTHONPATH": str(home / "libs"), **extra}
                out = subprocess.run([purba, "."], cwd=home / "project", env=env, capture_output=True, text=True).stdout
                draws = [line.split("reading", 1)[1].strip() for line in out.splitlines() if "reading" in line]
                assert len(draws) == 2, out
                alike += draws[0] == draws[1]
        print(f"a library that {does:21} {way:9} two modules draw the same value in {alike} of 20 runs")
