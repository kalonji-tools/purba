"""PROTOTYPE (#1975), throwaway: a `breakpoint()` in a library, in a terminal of its own.

usage: python -I prompt.py <purba of main> <purba of the prototype>
"""
import os
import pty
import re
import select
import sys
import tempfile
import time
from pathlib import Path

for purba in sys.argv[1:]:
    with tempfile.TemporaryDirectory(prefix="purba-1975-") as home:
        home = Path(home)
        (home / "libs").mkdir()
        (home / "libs" / "lbreaks.py").write_text("ONE = 1\nbreakpoint()\nTWO = 2\n")
        (home / "project").mkdir()
        (home / "project" / "pyproject.toml").write_text("[tool.purba]\n")
        for n in (1, 2):
            (home / "project" / f"test_{n}.py").write_text("import lbreaks\n\n\ndef test_a() -> None:\n    got = lbreaks.TWO\n    assert got == 2\n")
        pid, tty = pty.fork()
        if pid == 0:
            os.chdir(home / "project")
            env = {"PATH": os.environ["PATH"], "HOME": str(home), "PYTHONPATH": str(home / "libs"), "TERM": "dumb", "PYTHON_BASIC_REPL": "1", "NO_COLOR": "1"}
            os.execve(purba, [purba, "--random-seed", "7", "."], env)
        out, limit = b"", time.monotonic() + 8
        while time.monotonic() < limit:
            if select.select([tty], [], [], 0.2)[0]:
                try:
                    out += os.read(tty, 4096)
                except OSError:
                    break
                # Python 3.14 colours its prompt.
                if re.sub(rb"\x1b\[[0-9;?]*[a-zA-Z]", b"", out).endswith(b"(Pdb) "):
                    os.write(tty, b"ONE ;; c\n")
        else:
            os.kill(pid, 9)
        print(f"== {'main' if 'main' in purba else 'the prototype'}: exit {os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1])}")
        print(re.sub(r"\x1b\[[0-9;?]*[a-zA-Z]", "", out.decode().replace(str(home), "<home>").replace("\r", "")))
