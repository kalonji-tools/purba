"""Probe for #1785: what each home of the clock of a time limit gives, on the prototype of the time limit.

Usage: stuck.py <purba> [<runs>]

The limit is 1 s. purba asks a case to stop at the limit, and kills it 10 s later.

`stuck`: 4 cases at once. Three tests fail at once, and each line holds 120,000 characters. The fourth test hangs.
         Nobody reads purba's output for 4 s, as when a tester reads the first screen of a pager.
`alone`: 1 case at a time. Its test hangs. Something kills the guard, the first process that purba forks.

The clock stands in the guard, or in purba (PURBA_PROTO_CLOCK=purba). With `still`, the clock of a case
stands still while the case hands purba what it found (PURBA_PROTO_HANDS=still).
"""

import concurrent.futures
import os
import pathlib
import re
import signal
import subprocess
import sys
import tempfile
import time

HANGS = """def test_hangs() -> None:
    began = time.monotonic()
    pathlib.Path("began.txt").write_text("")
    try:
        time.sleep(60)
    finally:
        pathlib.Path("lived.txt").write_text(f"{time.monotonic() - began:.1f}")
    n = 1
    assert n == 1
"""
FAILS = "def test_fails_{i}() -> None:\n    text = 'a' * 40000\n    assert text == '" + "b" * 40000 + "'\n\n\n"
CLOCKS = {
    "in the guard": {"PURBA_PROTO_CLOCK": "guard"},
    "in the guard, still": {"PURBA_PROTO_CLOCK": "guard", "PURBA_PROTO_HANDS": "still"},
    "in purba": {"PURBA_PROTO_CLOCK": "purba"},
}


def start(purba: str, tests: str, clock: str, cases: int) -> tuple[subprocess.Popen[str], pathlib.Path]:
    folder = pathlib.Path(tempfile.mkdtemp(prefix="purba-1785-")).resolve()
    (folder / "pyproject.toml").write_text("[tool.purba]\n")
    (folder / "test_it.py").write_text("import pathlib\nimport time\n\n\n" + tests)
    added = {
        "PYTHONDONTWRITEBYTECODE": "1",
        "TMPDIR": str(folder),
        "PURBA_PROTO_CASES": str(cases),
        "PURBA_PROTO_LIMIT_MS": "1000",
        "PURBA_PROTO_GRACE_MS": "10000",
    }
    env = {**os.environ, **added, **CLOCKS[clock]}
    pipes = {"stdin": subprocess.DEVNULL, "stdout": subprocess.PIPE, "text": True}
    ran = subprocess.Popen([purba], cwd=folder, env=env, start_new_session=True, **pipes)
    while not (folder / "began.txt").exists():
        time.sleep(0.01)
    return ran, folder


def lived(folder: pathlib.Path) -> str:
    kept = folder / "lived.txt"
    return f"lived {kept.read_text()} s" if kept.exists() else "still runs"


def stuck(purba: str, clock: str) -> str:
    ran, folder = start(purba, "".join(FAILS.format(i=i) for i in range(3)) + HANGS, clock, 4)
    time.sleep(4)
    then = lived(folder)
    out = ran.communicate(timeout=20)[0]
    told = re.findall(r"^test_it.py::(\w+) (failed|timed out)", out, re.M)
    return f"after 4 s the hung test {then}, at the end it {lived(folder)}; " + ", ".join(f"{name} {how}" for name, how in told)


def alone(purba: str, clock: str) -> str:
    ran, folder = start(purba, HANGS, clock, 1)
    children = pathlib.Path(f"/proc/{ran.pid}/task/{ran.pid}/children").read_text().split()
    os.kill(min(map(int, children)), signal.SIGKILL)
    time.sleep(4)
    then = lived(folder)
    os.killpg(ran.pid, signal.SIGKILL)
    ran.communicate()
    return f"4 s after the kill of the guard, the hung test {then}"


if __name__ == "__main__":
    purba, runs = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 3
    asked = [(probe, clock, run) for probe in (stuck, alone) for clock in CLOCKS for run in range(runs)]
    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        for (probe, clock, run), told in zip(asked, pool.map(lambda one: one[0](purba, one[1]), asked)):
            print(f"{probe.__name__}, clock {clock}, run {run + 1}: {told}", flush=True)
