"""PROTOTYPE (#1960), throwaway: what the time limit costs, how late it comes, and each line of the dial.

Usage: measure.py near <purba>            40 tests that sleep from 0.90 s to 1.29 s, under a limit of 1 s
       measure.py long <purba>            the limit of 60 s that nobody set, then the 10 s to the kill
       measure.py cost <purba> <purba>    120 tests that do nothing, and one that asks for 200,000 frames, on both
       measure.py loops <purba>           80 tests that compute in their own body and never end
       measure.py stuck <purba>           a case that hands in its result while purba stands still
       measure.py dial <purba>            each level of the dial, and each wrong value
"""

import collections
import concurrent.futures
import os
import pathlib
import re
import signal
import statistics
import subprocess
import sys
import tempfile
import time


def project(tests: str, settings: str = "") -> pathlib.Path:
    folder = pathlib.Path(tempfile.mkdtemp(prefix="purba-1960-")).resolve()
    (folder / "pyproject.toml").write_text(f"[tool.purba]\n{settings}")
    (folder / "test_it.py").write_text(tests)
    return folder


def ran(purba: str, folder: pathlib.Path, *arguments: str, **env: str) -> tuple[int, str]:
    kept = {name: value for name, value in os.environ.items() if not name.startswith("PURBA_")}
    env = {**kept, "PYTHONDONTWRITEBYTECODE": "1", "KEPT": tempfile.mkdtemp(prefix="purba-1960-kept-"), **env}
    pipes = {"stdin": subprocess.DEVNULL, "stdout": subprocess.PIPE, "stderr": subprocess.STDOUT, "text": True}
    done = subprocess.run([purba, *arguments], cwd=folder, env=env, check=False, **pipes)
    shown = "".join(line for line in done.stdout.splitlines(keepends=True) if not line.startswith("--random-seed"))
    return done.returncode, re.sub(r" --random-seed \d+", "", shown)


NEAR = """import os
import pathlib
import time


def timed(seconds):
    # The start of this process, which `/proc` and `ps` give in whole ticks, is the fork itself.
    try:
        time.sleep(seconds)
    finally:
        pathlib.Path(os.environ["KEPT"], f"{seconds:.2f}").write_text(str(time.monotonic() - BEGAN))


BEGAN = 0.0


def begins():
    global BEGAN
    BEGAN = time.monotonic()


os.register_at_fork(after_in_child=begins)
"""


def near(purba: str) -> None:
    tests = "".join(
        f"\n\ndef test_{i:02}() -> None:\n    timed({(90 + i) / 100})\n    got = 1\n    assert got == 1\n" for i in range(40)
    )
    folder = project(NEAR + tests)
    kept = tempfile.mkdtemp(prefix="purba-1960-kept-")
    out = ran(purba, folder, "--timeout", "1s", KEPT=kept)[1]
    lived: dict[str, list[float]] = {"passed": [], "timed out": []}
    torn = 0
    for i, how in re.findall(r"^test_it.py::test_(\d\d) (passed|timed out)", out, re.M):
        wrote = pathlib.Path(kept, f"{(90 + int(i)) / 100:.2f}")
        text = wrote.read_text() if wrote.exists() else ""
        if text:
            lived[how].append(1000 * float(text))
        else:
            torn += 1  # the stop landed before the test wrote its time
    for how, times in lived.items():
        print(f"{len(times)} {how}, after {min(times):.0f} to {max(times):.0f} ms")
    print(f"{torn} stopped before they wrote their time")


HANDS = """import os
import pathlib
import time


def test_hands_in_a_long_reading() -> None:
    pathlib.Path(os.environ["KEPT"], "began").write_text("")
    time.sleep(0.3)
    text = "a" * 400_000
    assert text == "b"


def test_hangs() -> None:
    pathlib.Path(os.environ["KEPT"], "began").write_text("")
    time.sleep(300)
    got = 1
    assert got == 1
"""


def stuck(purba: str) -> None:
    """Stops purba alone for 4 s, so that nobody reads what the case hands in. The limit is 1 s."""
    for test in ("test_hands_in_a_long_reading", "test_hangs"):
        kept = pathlib.Path(tempfile.mkdtemp(prefix="purba-1960-kept-"))
        env = {**os.environ, "PYTHONDONTWRITEBYTECODE": "1", "KEPT": str(kept)}
        asked = [purba, "--timeout", "1s", f"test_it.py::{test}"]
        started = subprocess.Popen(asked, cwd=project(HANDS), env=env, stdout=subprocess.PIPE, text=True)
        while not (kept / "began").exists():
            time.sleep(0.01)
        os.kill(started.pid, signal.SIGSTOP)
        time.sleep(4)
        os.kill(started.pid, signal.SIGCONT)
        out = started.communicate()[0]
        print("\n".join(line[:100] for line in out.splitlines()) + "\n", flush=True)


LOOPS = "def test_{i}() -> None:\n    n = 0\n    while n >= 0:\n        n += 1\n    assert n == 1\n"


def loops(purba: str) -> None:
    """80 tests whose own body computes and never ends: 8 runs at once, of 10 tests each."""
    folder = project("\n\n".join(LOOPS.format(i=i) for i in range(10)))
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        outs = [out for _, out in pool.map(lambda _: ran(purba, folder, "--timeout", "1s"), range(8))]
    told = [line.split(" ", 1)[1] for out in outs for line in out.splitlines() if line.startswith("test_it.py::")]
    for line, count in collections.Counter(told).items():
        print(f"{count} of {len(told)}: {line}")


LONG = """import itertools
import time


def test_waits() -> None:
    time.sleep(300)
    got = 1
    assert got == 1


def test_runs_c_code() -> None:
    got = sum(itertools.repeat(1, 10**13))
    assert got == 1
"""


def long(purba: str) -> None:
    for test in ("test_waits", "test_runs_c_code"):
        began = time.monotonic()
        code, out = ran(purba, project(LONG), f"test_it.py::{test}")
        print(f"{test}: exit {code} after {time.monotonic() - began:.1f} s\n{out}", flush=True)


FRAMES = """import sys
import time


def asks():
    began = time.perf_counter()
    for _ in range(200_000):
        sys._getframe()
    print("frames", time.perf_counter() - began)


def test_asks_for_frames() -> None:
    asks()
    got = 1
    assert got == 1
"""


def cost(*wheels: str) -> None:
    folder = project("\n\n".join(f"def test_{i:03}() -> None:\n    got = 1\n    assert got == 1\n" for i in range(120)))
    frames = project(FRAMES)
    took: dict[str, list[float]] = {purba: [] for purba in wheels}
    asked: dict[str, list[float]] = {purba: [] for purba in wheels}
    for turn in range(7):
        for purba in wheels if turn % 2 else reversed(wheels):
            began = time.perf_counter()
            out = ran(purba, folder)[1]
            took[purba].append(1000 * (time.perf_counter() - began))
            assert "120 cases: 120 passed" in out, out[-400:]
            asked[purba].append(float(re.search(r"^frames (.+)", ran(purba, frames)[1], re.M)[1]) / 200_000 * 1e9)
    for purba in wheels:
        ms = took[purba]
        name = pathlib.Path(purba).parent.parent.name
        print(
            f"{name:12} 120 tests: median {statistics.median(ms):5.0f} ms, from {min(ms):5.0f} to {max(ms):5.0f}; "
            f"a call of sys._getframe: {statistics.median(asked[purba]):4.0f} ns"
        )


WAITS = "import time\n\n\n{comment}def test_waits() -> None:\n    time.sleep(1.5)\n    got = 1\n    assert got == 1\n"


def dial(purba: str) -> None:
    def show(name: str, *arguments: str, settings: str = "", comment: str = "", **env: str) -> None:
        folder = project(WAITS.format(comment=comment), settings)
        code, out = ran(purba, folder, *arguments, **env)
        print(f"## {name}\n[exit {code}]\n" + "".join(f"| {line}\n" for line in out.splitlines()), flush=True)

    long, short = 'timeout = "60 s"\n', 'timeout = "1 s"\n'
    show("the project says 1 s", settings=short)
    show("the variable says 60s over the project's 1 s", settings=short, PURBA_TIMEOUT="60s")
    show("the variable says 1s over the project's 60 s", settings=long, PURBA_TIMEOUT="1s")
    show("the flag says 1s over the variable's 60s", "--timeout", "1s", PURBA_TIMEOUT="60s")
    show("the flag as one word", "--timeout=1 s")
    show("the comment says 60 s over the flag's 1s", "--timeout", "1s", comment="# purba: timeout[60 s]\n")
    show("the comment says 1 s over the flag's 60s", "--timeout", "60s", comment="# purba: timeout[1 s]\n")
    for value in ("60", "0", "0s", "1.5s", "1m", "-1s", "abc"):
        show(f"--timeout {value}", "--timeout", value)
    show("--timeout with no value", "--timeout")
    show("--timeout twice", "--timeout", "1s", "--timeout", "2s")
    show("PURBA_TIMEOUT=60", PURBA_TIMEOUT="60")
    show("an empty PURBA_TIMEOUT", PURBA_TIMEOUT="")
    show("PURBA_TIMEOUTS=60s", PURBA_TIMEOUTS="60s")
    for value in ("60", '"60"', "0", '"0 s"', "1.5", '"1 min"', "true", "[60]"):
        show(f"timeout = {value}", settings=f"timeout = {value}\n")
    for value in ("60", "0 s", "", "5 min"):
        show(f"timeout[{value}]", comment=f"# purba: timeout[{value}]\n")
    show("two comments", comment="# purba: timeout[60 s]\n# purba: timeout[2 s]\n")
    show("a comment above no test", comment="# purba: timeout[60 s]\nN = 1\n\n\n")
    show("a comment with no bracket at its end", comment="# purba: timeout[60 s\n")
    show("a comment near purba", comment="# purb: timeout[60 s]\n")


if __name__ == "__main__":
    {"near": near, "long": long, "cost": cost, "loops": loops, "stuck": stuck, "dial": dial}[sys.argv[1]](*sys.argv[2:])
