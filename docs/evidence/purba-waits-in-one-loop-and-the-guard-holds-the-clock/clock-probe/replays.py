"""Probe for #1785: what a slow case costs the replays of the cases after it, when purba reads in test order.

Usage: replays.py <purba> [<runs>]
40 tests in one module, 4 cases at once. The first one sleeps 1 s. Each of the 39 others keeps a file open,
so purba reads its second expectation by a replay, and its act takes 50 ms.
`plain` holds the same tests without the open file, so no replay.
"""

import os
import pathlib
import re
import statistics
import subprocess
import sys
import tempfile
import time

HEAD = "import tempfile, time\nKEPT = []\n\ndef test_00_slow() -> None:\n    time.sleep(SLOW)\n    n = 1\n    assert n == 1\n\n"
CASE = "def test_{i:02}() -> None:\n{keep}    time.sleep(0.05)\n    n, m = 1, 2\n    assert n == 1\n    assert m == 2\n\n"
KEEP = "    KEPT.append(tempfile.TemporaryFile())\n"


def suite(slow: float, replays: bool) -> str:
    cases = (CASE.format(i=i, keep=KEEP if replays else "") for i in range(1, 40))
    return HEAD.replace("SLOW", str(slow)) + "".join(cases)


def one(purba: str, slow: float, replays: bool, cases: int) -> tuple[float, str]:
    folder = pathlib.Path(tempfile.mkdtemp(prefix="purba-1785-")).resolve()
    (folder / "pyproject.toml").write_text("[tool.purba]\n")
    (folder / "test_many.py").write_text(suite(slow, replays))
    env = {**os.environ, "PYTHONDONTWRITEBYTECODE": "1", "TMPDIR": str(folder), "PURBA_PROTO_CASES": str(cases)}
    began = time.perf_counter()
    ran = subprocess.run([purba], cwd=folder, env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True)
    took = time.perf_counter() - began
    return 1000 * took, re.sub(r"\d+ ms|\d+\.\d+ s", "", ran.stdout).strip().splitlines()[-1] + f" exit {ran.returncode}"


purba, runs = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 5
print(subprocess.run(["uptime"], capture_output=True, text=True).stdout.strip())
for replays in (False, True):
    for slow in (0.05, 1.0):
        for cases in (1, 4):
            got = [one(purba, slow, replays, cases) for _ in range(runs)]
            print(
                f"replays={replays!s:5} first={slow} s N={cases}: median {statistics.median(ms for ms, _ in got):.0f} ms, "
                f"{min(ms for ms, _ in got):.0f} to {max(ms for ms, _ in got):.0f}; {sorted({last for _, last in got})}"
            )
