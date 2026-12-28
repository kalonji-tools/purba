"""echo.py <purba> <runs> [shell [wrapper]]: N=1. At the first (Pdb), sends Ctrl-C, waits 0.5 s, and sends Ctrl-C again.

Says whether the terminal echoes what is typed once purba ended. With a shell, starts purba from it, and asks `stty` after it.
With a wrapper too, a script that outlives the Ctrl-C starts purba, and exits with 1.
Linux only.
"""

import collections
import concurrent.futures
import os
import pathlib
import pty
import re
import select
import signal
import sys
import tempfile
import termios
import time

TEST = "def test_debugged() -> None:\n    total = 41\n    breakpoint()\n    assert total == 41\n"


def one(purba: str, shell: str, wrapper: str) -> str:
    folder = pathlib.Path(tempfile.mkdtemp(prefix="purba-1808-"))
    (folder / "pyproject.toml").write_text("[tool.purba]\n")
    (folder / "test_debugged.py").write_text(TEST)
    (folder / ".zshrc").write_text("")
    (folder / "task").write_text(f"trap : INT\n{purba} test_debugged.py\nexit 1\n")
    pid, terminal = pty.fork()
    if pid == 0:
        try:
            os.chdir(folder)
            signal.signal(signal.SIGINT, signal.SIG_DFL)
            os.environ.update(TERM="dumb", PYTHONDONTWRITEBYTECODE="1", HOME=str(folder))
            program = [shell, "-i"] if shell else [purba, "test_debugged.py"]
            os.execvp(program[0], program)
        finally:
            os._exit(127)
    text = b""

    def reads(seconds: float, word: bytes = b"") -> None:
        nonlocal text
        end = time.monotonic() + seconds
        while time.monotonic() < end and not (word and word in text):
            if select.select([terminal], [], [], 0.01)[0]:
                try:
                    text += os.read(terminal, 65536)
                except OSError:
                    break

    if shell:
        reads(1.5)
        os.write(terminal, b"sh ./task\r" if wrapper else f"{purba} test_debugged.py\r".encode())
    reads(8, b"(Pdb) ")
    if b"(Pdb) " not in text:
        os.kill(pid, signal.SIGKILL)
        os.waitpid(pid, 0)
        return "no prompt came"
    for _ in range(2):
        reads(0.5)
        os.write(terminal, b"\x03")
    reads(0.7)
    if shell:
        text = b""
        os.write(terminal, b"stty -a\r")
        reads(1)
        found = re.search(rb"[ -]echo\b", text)
        said = "no answer of stty" if not found else "echo off" if found[0].startswith(b"-") else "echo on"
        said += ", typed text shows" if b"stty -a" in text else ", typed text does not show"
    else:
        said = "echo on" if termios.tcgetattr(terminal)[3] & termios.ECHO else "echo off"
    try:
        os.kill(pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    os.waitpid(pid, 0)
    return said


purba, runs, shell, wrapper = [*sys.argv[1:], "", ""][:4]
runs = int(runs)
with concurrent.futures.ProcessPoolExecutor(6) as pool:
    counted = collections.Counter(pool.map(one, [purba] * runs, [shell] * runs, [wrapper] * runs))
print(f"{shell or 'no shell'}{wrapper and ', in a wrapper'}, {runs} runs: {dict(counted)}")
