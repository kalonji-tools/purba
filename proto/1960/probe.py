"""PROTOTYPE (#1960), throwaway: what a run prints, undoes and leaves when a test runs past the time limit.

Usage: probe.py <purba> [scenario ...]

It runs purba as the foreground job of a small shell on a new terminal, so
that Ctrl-C and Ctrl-Z act as they do for a tester. The limit is 1 s, and the
kill comes 10 s after the ask.
"""

import concurrent.futures
import contextlib
import os
import pathlib
import pty
import re
import select
import shutil
import signal
import subprocess
import sys
import tempfile
import termios
import time

HERE = pathlib.Path(__file__).resolve().parent
PROMPT = "(Pdb) "
FG = "<fg>"
BEGUN = "<the case began>"  # its input made `begun.txt`
SCALE = int(os.environ.get("PROBE_SCALE", "1"))  # a slow machine: each limit and wait times this
# name: the modules, steps, what the environment adds. A number waits that many seconds.
SCENARIOS: dict[str, tuple[list[str], list[str | float], dict[str, str]]] = {}


def both(name: str, modules: list[str], steps: list[str | float] | None = None, **env: str) -> None:
    SCENARIOS[name] = (modules, steps or [], env)


both("a test, an input and an undo hang", ["waits"])
both("tests that a soft stop does not end", ["refuses"])
both("loops in the body of a test", ["loops"])
both("the first module of the docs of the outcome", ["report", "stock", "server", "audit"])
both("a killed case leaves its stock changed", ["leaves"])
both("tests that wait for a child", ["children"])
both("a load hangs in Python", ["load_waits", "other"])
both("a load hangs in C", ["load_c", "other"])
both("a load hangs in the process of each test", ["load_again"])
both("a replay hangs", ["replay"])
both("a replay goes on when asked to stop", ["replay_stubborn"])
both("a reader hangs", ["reader"])
both("a reader goes on when asked to stop", ["reader_stubborn"])
both("a comment sets the limit of a test", ["comment"])
both("a module handles SIGUSR1 itself", ["handles"])
both("names beyond ASCII, a deep stack, and a test that uses SIGUSR1", ["edges"])
both("the process of a test hangs after the test", ["after"])
both("a known failure hangs", ["known"])
both("the atexit function of a module hangs", ["atexit", "other"])
both("Ctrl-Z for 3 s, then fg", ["naps"], [0.3, "\x1a", 3.0, FG])
both("the limit passes as an undo of 0.8 s runs", ["undoes"])
both("an undo hangs", ["undo_hangs"])
both("Ctrl-C 0.5 s before the limit, then an undo of 0.8 s", ["grace"], [BEGUN, 0.5, "\x03"])
both("Ctrl-C as the undo runs in the grace", ["grace"], [BEGUN, 1.5, "\x03"])
both("Ctrl-C twice as the undo runs in the grace", ["grace"], [BEGUN, 1.5, "\x03", 0.2, "\x03"])
both("Ctrl-C in the grace of a test in C", ["leaves"], [BEGUN, 1.5, "\x03"])
both("Ctrl-C before the limit of a test in C", ["leaves"], [BEGUN, 0.5, "\x03"])
both("Ctrl-C twice in the grace of a test in C", ["leaves"], [BEGUN, 1.5, "\x03", 0.2, "\x03"])
both(
    "two prompts past the limit",
    ["prompts"],
    [PROMPT, 12.0, "p name\n", PROMPT, "c\n", PROMPT, 3.0, "p name\n", PROMPT, "c\n"],
)
both("PYTHONBREAKPOINT=0", ["prompts"], PYTHONBREAKPOINT="0")
both("pdb.set_trace and pdb.post_mortem", ["debuggers"], [PROMPT, 2.0, "c\n", PROMPT, 2.0, "c\n"])
both("a load calls the debugger", ["debugs_load"], [PROMPT, 2.0, "c\n"])
both("a fork hook hangs", ["hooks"])


def alive(group: str) -> list[tuple[int, str]]:
    listed = subprocess.run(["ps", "-A", "-o", "pid=,pgid=,stat=,args="], capture_output=True, text=True).stdout
    rows = [line.split(None, 3) for line in listed.splitlines()]
    left = [(int(row[0]), row[3]) for row in rows if row[1] == group and row[2][0] != "Z"]
    return sorted(left, key=lambda one: one[1])


def shell(purba: str, modules: list[str], report: int, resume: int) -> None:
    """The session leader: starts purba in the foreground, and continues it when it stops and `resume` speaks."""
    signal.signal(signal.SIGTTOU, signal.SIG_IGN)
    pid = os.fork()
    if pid == 0:
        os.setpgid(0, 0)
        os.tcsetpgrp(0, os.getpid())
        for one in (signal.SIGINT, signal.SIGTTOU, signal.SIGTSTP):
            signal.signal(one, signal.SIG_DFL)
        os.close(report)
        os.close(resume)
        query = [f"test_{modules[0]}.py"] if len(modules) == 1 else []
        os.execv(purba, [purba, *query])
    try:
        os.setpgid(pid, pid)
    except OSError:
        pass
    signal.signal(signal.SIGINT, signal.SIG_IGN)
    os.write(report, f"{pid}\n".encode())
    while True:
        _, status = os.waitpid(pid, os.WUNTRACED)
        if os.WIFSTOPPED(status):
            os.tcsetpgrp(0, os.getpid())
            os.write(report, b"stopped\n")
            os.read(resume, 1)
            os.tcsetpgrp(0, pid)
            os.killpg(pid, signal.SIGCONT)
            continue
        os.write(report, f"ended {os.waitstatus_to_exitcode(status)}\n".encode())
        os.read(resume, 1)
        os._exit(0)


def run(purba: str, name: str) -> str:
    modules, steps, env = SCENARIOS[name]
    folder = pathlib.Path(tempfile.mkdtemp(prefix="purba-1960-")).resolve()
    own, kept = folder / "tmp", pathlib.Path(tempfile.mkdtemp(prefix="purba-1960-kept-")).resolve()
    own.mkdir()
    (folder / "pyproject.toml").write_text("[tool.purba]\n")
    shutil.copytree(HERE / "shop", folder / "shop")
    for source in ("own.py", *(f"test_{module}.py" for module in modules)):
        (folder / source).write_text((HERE / source).read_text())
    report, resume = os.pipe(), os.pipe()
    pid, terminal = pty.fork()
    if pid == 0:
        os.chdir(folder)
        os.environ.update(
            {
                "PURBA_TIMEOUT": f"{SCALE}s",
                "PYTHONPATH": str(folder),
                "PYTHONDONTWRITEBYTECODE": "1",
                "TERM": "dumb",
                "TMPDIR": str(own),
                "PROBE_KEPT": str(kept),
                **env,
            }
        )
        try:
            os.close(report[0])
            os.close(resume[1])
            shell(purba, modules, report[1], resume[0])
        finally:
            os._exit(127)
    os.close(report[1])
    os.close(resume[0])
    text, seen, said, waits = b"", 0, b"", None
    began = time.monotonic()
    until = began + 80 + 20 * SCALE
    took = None
    while time.monotonic() < until and b"ended" not in said:
        ready = select.select([terminal, report[0]], [], [], 0.005)[0]
        if terminal in ready:
            text += os.read(terminal, 65536)
        if report[0] in ready:
            said += os.read(report[0], 4096)
            took = time.monotonic() - began
        if not steps:
            continue
        step = steps[0]
        if isinstance(step, float):
            waits = waits or time.monotonic() + step * SCALE
            if time.monotonic() < waits:
                continue
            waits = None
        elif step == BEGUN:
            if not (kept / "begun.txt").exists():
                continue
        elif step == PROMPT:
            at = text.find(step.encode(), seen)
            if at < 0:
                continue
            seen = at + len(step)
        elif step == FG:
            os.write(resume[1], b"c")
        else:
            os.write(terminal, step.encode())
        steps = steps[1:]
    left = alive(said.decode().split()[0])
    while select.select([terminal], [], [], 0.05)[0]:
        try:
            text += os.read(terminal, 65536)
        except OSError:
            break
    for one, _ in left:
        with contextlib.suppress(ProcessLookupError):
            os.kill(one, signal.SIGKILL)
    try:
        os.write(resume[1], b"x")
        os.kill(pid, signal.SIGKILL)
    except OSError:
        pass
    os.waitpid(pid, 0)
    ended = said.decode().split("ended ")[1].strip() if b"ended" in said else None
    end = f"exit {ended}, {took:.1f} s" if ended is not None else "!! still runs at the end of the probe"
    stops = said.count(b"stopped")
    shown = text.decode(errors="replace").replace("\r\n", "\n").replace(str(folder) + "/", "").replace(str(pathlib.Path.home()), "~")
    lines = [f"| {line}" for line in shown.splitlines()]
    lines += [f"left alive: {re.sub(r'^[^ ]*/', '', args)}" for _, args in left]
    lines += [f"left in the temporary folder: {re.sub(r'[0-9]{3,}', '<pid>', path.name)}" for path in own.iterdir()]
    if (rows := kept / "rows.txt").exists():
        lines.append(f"rows.txt after the run: {rows.read_text()!r}")
    return "\n".join([f"## {name}", f"[{end}{f', stopped {stops} time' if stops else ''}]", *lines, ""])


def main() -> None:
    purba, wanted = sys.argv[1], sys.argv[2:] or list(SCENARIOS)
    with concurrent.futures.ProcessPoolExecutor(int(os.environ.get("PROBE_JOBS", "8"))) as pool:
        for shown in pool.map(run, [purba] * len(wanted), wanted):
            print(shown, flush=True)


if __name__ == "__main__":
    main()
