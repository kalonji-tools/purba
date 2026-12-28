"""PROTOTYPE (#1808), throwaway: what a tester sees at a prompt and at a second Ctrl-C, with cases side by side.

Usage: probe.py <purba> [scenario ...]

It runs purba as the foreground job of a new terminal. Each step waits for a
text on the screen, and then types. Linux only.
"""

import concurrent.futures
import os
import pathlib
import pty
import re
import select
import signal
import subprocess
import sys
import tempfile
import termios
import time

HERE = pathlib.Path(__file__).parent
PROMPT = "(Pdb) "
SAID = "exits at once"
# name: module, cases at once, steps, how purba gets its streams. A number waits that many seconds.
SCENARIOS = {
    "one breakpoint, N=4": ("one", 4, [PROMPT, "p total\n", PROMPT, "c\n"], ""),
    "one breakpoint, N=1": ("one", 1, [PROMPT, "p total\n", PROMPT, "c\n"], ""),
    "two breakpoints, N=4": ("turns", 4, [PROMPT, 1.0, "p name\n", PROMPT, "c\n", PROMPT, "p name\n", PROMPT, "c\n"], ""),
    "two breakpoints, N=16": ("turns", 16, [PROMPT, 1.0, "p name\n", PROMPT, "c\n", PROMPT, "p name\n", PROMPT, "c\n"], ""),
    "two cases of one test, N=4": ("sampled", 4, [PROMPT, "p text\n", PROMPT, "c\n", PROMPT, "p text\n", PROMPT, "c\n"], ""),
    "one test stops twice, N=4": ("twice", 4, [PROMPT, "p total\n", PROMPT, "c\n", PROMPT, "p total\n", PROMPT, "c\n"], ""),
    "one test stops twice with pdb.set_trace(), N=4": ("trace", 4, [PROMPT, "c\n", PROMPT, "c\n"], ""),
    "two cases of one test, N=1": ("sampled", 1, [PROMPT, "p text\n", PROMPT, "c\n", PROMPT, "p text\n", PROMPT, "c\n"], ""),
    "ctrl-c twice, N=4": ("hangs", 4, [1.0, "\x03", SAID, 0.5, "\x03"], ""),
    "ctrl-c twice, N=1": ("hangs", 1, [1.0, "\x03", SAID, 0.5, "\x03"], ""),
    "ctrl-c at the prompt, N=4": ("prompt", 4, [PROMPT, 0.7, "p to", 0.3, "\x03", SAID, PROMPT, "p total\n", PROMPT, "c\n"], ""),
    "ctrl-c twice at the prompt, N=4": ("prompt", 4, [PROMPT, 0.7, "\x03", SAID, PROMPT, "\x03"], ""),
    "ctrl-c twice at the prompt, N=1": ("sampled", 1, [PROMPT, 0.7, "\x03", SAID, PROMPT, "\x03"], ""),
    "a breakpoint before a replay, N=4": ("replay", 4, [PROMPT, "p total\n", PROMPT, "c\n"], ""),
    "no terminal, N=4": ("turns", 4, [], "none"),
    "stdout is a file, N=4": ("one", 4, [PROMPT, "p total\n", PROMPT, "c\n"], "file"),
    "a test reads the hook, N=4": ("hook", 4, [], ""),
    "ctrl-c twice, a fork of a test lives on, N=4": ("forks", 4, [1.0, "\x03", SAID, 0.3, "\x03"], ""),
    "a breakpoint in the load, N=4": ("load", 4, [PROMPT, "p total\n", PROMPT, "c\n"], ""),
    "a breakpoint in a load that each test repeats, N=1": ("ownload", 1, [PROMPT, "c\n", PROMPT, "c\n", PROMPT, "c\n"], ""),
    "a breakpoint in a load that each test repeats, N=4": ("ownload", 4, [PROMPT, "c\n", PROMPT, "c\n", PROMPT, "c\n"], ""),
    "ctrl-c twice in a load, N=1": ("loads", 1, [1.0, "\x03", SAID, 0.5, "\x03"], ""),
    "ctrl-c twice in a load, N=4": ("loads", 4, [1.0, "\x03", SAID, 0.5, "\x03"], ""),
    "ctrl-c twice, 60 failures wait, N=4": ("many", 4, [2.0, "\x03", SAID, 0.3, "\x03"], ""),
    "ctrl-c twice, 60 failures wait, nobody reads stdout, N=4": ("many", 4, [2.0, "\x03", SAID, 0.3, "\x03"], "pipe"),
}


def alive(session: int) -> list[str]:
    listed = subprocess.run(["ps", "-s", str(session), "-o", "pid=,stat=,args="], capture_output=True, text=True).stdout
    return [line.split(None, 2)[0] for line in listed.splitlines() if line.split(None, 2)[1][0] != "Z"]


def run(purba: str, name: str) -> str:
    module, cases, steps, streams = SCENARIOS[name]
    folder = pathlib.Path(tempfile.mkdtemp(prefix="purba-1808-"))
    (folder / "pyproject.toml").write_text("[tool.purba]\n")
    for source in (f"test_{module}.py", "own.py"):
        (folder / source).write_text((HERE / source).read_text())
    unread = os.pipe()  # this process keeps its other end open, and never reads it
    pid, terminal = pty.fork()
    if pid == 0:
        os.chdir(folder)
        signal.signal(signal.SIGINT, signal.SIG_DFL)  # a shell ignores SIGINT for a job it starts with `&`
        if streams == "none":
            os.dup2(os.open("/dev/null", os.O_RDONLY), 0)
        if streams == "pipe":
            os.dup2(unread[1], 1)
        if streams == "file":
            os.dup2(os.open("shown.txt", os.O_CREAT | os.O_WRONLY), 1)
        os.environ.update(PURBA_PROTO_CASES=str(cases), PYTHONPATH=str(folder), PYTHONDONTWRITEBYTECODE="1", TERM="dumb")
        try:
            os.execv(purba, [purba, f"test_{module}.py"])
        finally:
            os._exit(127)
    before = termios.tcgetattr(terminal)[3]
    text, seen, last, ended = b"", 0, time.monotonic(), None
    until = last + 25
    waits = None
    while time.monotonic() < until and ended is None:
        if select.select([terminal], [], [], 0.005)[0]:
            try:
                text += os.read(terminal, 65536)
            except OSError:
                pass
        done, status = os.waitpid(pid, os.WNOHANG)
        if done:
            ended = os.waitstatus_to_exitcode(status)
            took = time.monotonic() - last
        elif steps:
            step = steps[0]
            if isinstance(step, float):
                waits = waits or time.monotonic() + step
                if time.monotonic() >= waits:
                    waits = None
                    steps = steps[1:]
            elif step in (PROMPT, SAID):
                at = text.find(step.encode(), seen)
                if at >= 0:
                    seen, steps = at + len(step), steps[1:]
            else:
                os.write(terminal, step.encode())
                last, steps = time.monotonic(), steps[1:]
    left = alive(pid)
    after = termios.tcgetattr(terminal)[3]
    while select.select([terminal], [], [], 0.05)[0]:
        try:
            text += os.read(terminal, 65536)
        except OSError:
            break
    for one in left:
        os.kill(int(one), signal.SIGKILL)
    if ended is None:
        os.waitpid(pid, 0)
    end = f"exit {ended}, {took:.2f} s after the last key" if ended is not None else "!! still runs"
    echo = "the terminal is as before" if before == after else f"!! the terminal changed: echo {'on' if after & termios.ECHO else 'off'}"
    shown = text.decode(errors="replace").replace("\r\n", "\n").replace(str(folder) + "/", "")
    shown = re.sub(r"x{100,}", lambda many: f"<{len(many[0])} x>", shown)
    lines = shown.splitlines()
    if len(lines) > 60:
        lines = [*lines[:12], f"… {len(lines) - 24} lines …", *lines[-12:]]
    if streams == "file":
        lines += ["-- shown.txt", *(folder / "shown.txt").read_text().splitlines()]
    held = [path.name for path in pathlib.Path(tempfile.gettempdir()).glob("purba-proto-1808-*")] if len(sys.argv) == 3 else []
    return "\n".join([f"## {name}", f"[{end}; {len(left)} processes left; {echo}]", *[f"| {line}" for line in lines], *held, ""])


def main() -> None:
    purba, wanted = sys.argv[1], sys.argv[2:] or list(SCENARIOS)
    with concurrent.futures.ProcessPoolExecutor(6) as pool:
        for shown in pool.map(run, [purba] * len(wanted), wanted):
            print(shown)


main()
