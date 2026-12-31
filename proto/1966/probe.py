"""Kill purba, or interrupt it twice, and say what stays alive and what was undone.

    python probe.py <venv> [scenario ...]

Each scenario runs in a folder of its own, and all of them run at once.
A process belongs to a run when its environment holds the run's PROBE variable.
"""

import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import uuid
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

VENV = Path(sys.argv[1]).resolve()
PURBA = str(VENV / "bin/purba")
WATCH = 14.0

STOCK = """
import os, signal, sys, threading, time
from pathlib import Path
from purba import Checkpoints, Fingerprints, use

OUT = Path(os.environ["PROBE_OUT"])

def mark(name="marker"):
    (OUT / name).touch()

class Row(Checkpoints[Path, None], Fingerprints[Path]):
    def open(self) -> Path:
        path = OUT / "row"
        path.write_text("clean")
        return path
    def checkpoint(self, value: Path, /) -> None:
        return None
    def restore(self, value: Path, checkpoint: None, /) -> None:
        value.write_text("clean")
    def fingerprint(self, value: Path, /) -> object:
        return value.read_text()
"""

SCENARIOS = {
    # A test that sleeps, whose stock is changed.
    "test": STOCK + """
def test_one(row: Path = use(Row)) -> None:
    row.write_text("dirty")
    mark()
    time.sleep(20)
    assert row.read_text() == "dirty"
""",
    # The same, with C code that no signal ends.
    "test-blocks-sigterm": STOCK + """
def test_one(row: Path = use(Row)) -> None:
    row.write_text("dirty")
    signal.pthread_sigmask(signal.SIG_BLOCK, [signal.SIGTERM])
    mark()
    time.sleep(20)
    assert row.read_text() == "dirty"
""",
    "load": STOCK + """
mark()
time.sleep(20)
def test_one() -> None:
    assert 1 == 1
""",
    "load-atexit": STOCK + """
import atexit
atexit.register(mark, "atexit")
def test_one() -> None:
    mark()
    time.sleep(20)
    assert 1 == 1
""",
    "test-atexit": STOCK + """
def test_one() -> None:
    import atexit
    atexit.register(mark, "atexit")
    mark()
    time.sleep(20)
    assert 1 == 1
""",
    "reader": STOCK + """
CASE = []
def slow():
    if os.getpid() != CASE[0]:
        mark()
        time.sleep(20)
    return 1
def test_one(row: Path = use(Row)) -> None:
    CASE.append(os.getpid())
    row.write_text("dirty")
    got = 1
    assert got == 1
    assert slow() == 1
""",
    "replay": STOCK + """
def slow():
    if (OUT / "first").exists():
        mark()
        time.sleep(20)
    mark("first")
    return 1
def test_one(row: Path = use(Row)) -> None:
    threading.Thread(target=time.sleep, args=(0.3,)).start()
    row.write_text("dirty")
    got = 1
    assert got == 1
    assert slow() == 1
""",
    "reloads": STOCK + """
threading.Thread(target=threading.Event().wait, daemon=True).start()
def test_one(row: Path = use(Row)) -> None:
    row.write_text("dirty")
    mark()
    time.sleep(20)
    assert row.read_text() == "dirty"
""",
    # The process of a test runs a fork hook of the module.
    "hook": STOCK + """
def hold() -> None:
    mark()
    time.sleep(3)
    mark("ended")
os.register_at_fork(after_in_child=hold)
def test_one() -> None:
    assert 1 == 1
""",
    "touches": STOCK + """
mark("loaded")
def test_one() -> None:
    assert 1 == 1
""",
    "long": """
def test_long():
    raise ValueError("x" * 300_000)
def test_two():
    assert 1 == 1
""",
}

# A debugger that takes the place of `os.fork`, and does nothing more.
FOLLOWS = """
import os
fork = os.fork
def follow():
    return fork()
os.fork = follow
"""

# https://github.com/kalonji-tools/purba/issues/1998
RAISES = """
import os, signal, time
fork, purba = os.fork, os.getpid()
def bad():
    if os.getpid() == purba:
        return fork()
    os.kill(purba, signal.SIGSTOP)
    if fork() == 0:
        time.sleep(0.4)
        os.kill(purba, signal.SIGCONT)
        os._exit(0)
    pid = fork()
    if pid:
        time.sleep(0.2)
        raise OSError("cannot attach")
    return pid
os.fork = bad
"""

# The debugger raises in purba, after it forked the zygote.
RAISES_IN_PURBA = """
import os, time
fork, purba = os.fork, os.getpid()
def bad():
    pid = fork()
    if pid and os.getpid() == purba:
        raise OSError("cannot attach")
    return pid
os.fork = bad
"""

# name: (module, what the signal is, the debugger)
RUNS = {
    "test": ("test", "kill", None),
    "test, a debugger follows": ("test", "kill", FOLLOWS),
    "test blocks SIGTERM": ("test-blocks-sigterm", "kill", None),
    "load": ("load", "kill", None),
    "load's atexit": ("load-atexit", "kill", None),
    "test's atexit": ("test-atexit", "kill", None),
    "reader": ("reader", "kill", None),
    "replay": ("replay", "kill", None),
    "each test loads": ("reloads", "kill", None),
    "fork hook": ("hook", "kill", None),
    "fork hook, a debugger follows": ("hook", "kill", FOLLOWS),
    "fork hook, two SIGTERM": ("hook", "twice", None),
    "fork hook, two SIGTERM, a debugger follows": ("hook", "twice", FOLLOWS),
    "a debugger raises": ("long", None, RAISES),
    "a debugger raises in purba": ("touches", None, RAISES_IN_PURBA),
    "a shell reads the output": ("test", "shell", None),
    "Ctrl-Z, then SIGKILL, in a shell's job": ("test", "stopped-job", None),
    "Ctrl-Z, then SIGKILL, below a script, then fg": ("test", "stopped-script", None),
}


def alive(probe):
    """The pids of the run that have not ended, with the state of each."""
    found = {}
    for entry in os.scandir("/proc"):
        if not entry.name.isdigit():
            continue
        try:
            if probe not in Path(entry.path, "environ").read_bytes():
                continue
            stat = Path(entry.path, "stat").read_text()
        except OSError:
            continue
        state = stat.rsplit(")", 1)[1].split()[0]
        if state not in "ZX":
            found[int(entry.name)] = state
    return found


def until(limit, ready):
    end = time.monotonic() + limit
    while not (value := ready()) and time.monotonic() < end:
        time.sleep(0.005)
    return value


def run(name):
    module, how, debugger = RUNS[name]
    folder = Path(tempfile.mkdtemp(prefix="probe-1966-"))
    (folder / "run").mkdir()
    (folder / "site").mkdir()
    (folder / "run/pyproject.toml").write_text("[tool.purba]\n")
    (folder / "run/test_probe.py").write_text(SCENARIOS[module])
    probe = uuid.uuid4().hex
    env = dict(os.environ, PROBE=probe, PROBE_OUT=str(folder))
    if debugger:
        (folder / "site/sitecustomize.py").write_text(debugger)
        env["PYTHONPATH"] = str(folder / "site")
    probe = probe.encode()
    command = [PURBA, "test_probe.py"]
    if how == "stopped-script":
        command = ["sh", "-c", f'"{PURBA}" test_probe.py; exit 9']
    if how == "shell":
        # The shell and the file descriptor 9 each wait for the last process that holds them.
        script = f'got=$( {{ "{PURBA}" test_probe.py & echo $! >../pid; wait; }} 9>&1 )'
        shell = subprocess.Popen(["sh", "-c", script], cwd=folder / "run", env=env, process_group=0)
        until(20, (folder / "marker").exists)
        start = time.monotonic()
        os.kill(int((folder / "pid").read_text()), signal.SIGKILL)
        shell.wait(timeout=40)
        took = time.monotonic() - start
        for pid in alive(probe):
            os.kill(pid, signal.SIGKILL)
        shutil.rmtree(folder)
        return f"the shell goes on after {took:.2f} s"
    with open(folder / "printed", "wb") as printed:
        child = subprocess.Popen(
            command,
            cwd=folder / "run",
            env=env,
            stdout=printed,
            stderr=printed,
            process_group=0,
        )
        said = []
        purba = child.pid
        if how and not until(20, (folder / "marker").exists):
            child.kill()
            return "NO MARKER: " + (folder / "printed").read_text()
        if how == "stopped-script":
            children = Path(f"/proc/{purba}/task/{purba}/children")
            purba = int(children.read_text().split()[0])
        if how and how.startswith("stopped"):
            os.killpg(child.pid, signal.SIGTSTP)
            time.sleep(0.3)
            said.append("stopped: " + "".join(sorted(alive(probe).values())))
        start = time.monotonic()
        if how == "twice":
            child.send_signal(signal.SIGTERM)
            time.sleep(0.3)
            child.send_signal(signal.SIGTERM)
        elif how:
            os.kill(purba, signal.SIGKILL)
        if how == "stopped-script":
            time.sleep(1.5)
            said.append(f"1.5 s after SIGKILL: {len(alive(probe))} left")
            os.killpg(child.pid, signal.SIGCONT)
            start = time.monotonic()
        status = child.wait(timeout=40)
        gone = until(WATCH, lambda: not alive(probe))
        took = time.monotonic() - start
    left = alive(probe)
    for pid in left:
        os.kill(pid, signal.SIGKILL)
    said.append(f"exit {status}")
    if how:
        said.append(f"gone after {took:.2f} s" if gone else f"{len(left)} ALIVE after {WATCH:.0f} s")
    for file in ("atexit", "ended", "loaded"):
        if (folder / file).exists():
            said.append(f"`{file}` ran")
    if (folder / "row").exists():
        said.append("stock " + (folder / "row").read_text())
    if how is None:
        text = (folder / "printed").read_text().splitlines()
        said += ["\n      " + line[:110] for line in text]
    shutil.rmtree(folder)
    return "; ".join(said)


names = [name for name in RUNS if not sys.argv[2:] or any(arg in name for arg in sys.argv[2:])]
with ThreadPoolExecutor(len(names)) as pool:
    for name, said in zip(names, pool.map(run, names)):
        print(f"{name:<46} {said}")
