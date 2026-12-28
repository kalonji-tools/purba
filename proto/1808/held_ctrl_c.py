"""held_ctrl_c.py <purba, or python> <gap> <runs>: N=1. At the first (Pdb), types `p to`, waits <gap> seconds, and sends Ctrl-C.

Says whether a new prompt comes within 1.5 s, and if not, what one Enter does then.
Given a python, it runs a script that calls breakpoint(), with no purba. Linux only.
"""

import collections
import concurrent.futures
import os
import pathlib
import pty
import select
import signal
import sys
import tempfile
import time

TEST = "def test_debugged() -> None:\n    total = 41\n    breakpoint()\n    assert total == 41\n"


def one(program: str, gap: float) -> str:
    folder = pathlib.Path(tempfile.mkdtemp(prefix="purba-1808-"))
    (folder / "pyproject.toml").write_text("[tool.purba]\n")
    (folder / "test_debugged.py").write_text(TEST)
    (folder / "script.py").write_text("total = 41\nbreakpoint()\nprint(total)\n")
    pid, terminal = pty.fork()
    if pid == 0:
        try:
            os.chdir(folder)
            signal.signal(signal.SIGINT, signal.SIG_DFL)
            os.environ.update(TERM="dumb", PYTHONDONTWRITEBYTECODE="1")
            os.execv(program, [program, "script.py" if "python" in pathlib.Path(program).name else "test_debugged.py"])
        finally:
            os._exit(127)
    text = b""

    def shows(prompts: int, limit: float) -> bool:
        nonlocal text
        end = time.monotonic() + limit
        while time.monotonic() < end and text.count(b"(Pdb) ") < prompts:
            if select.select([terminal], [], [], 0.01)[0]:
                try:
                    text += os.read(terminal, 65536)
                except OSError:
                    break
        return text.count(b"(Pdb) ") >= prompts

    if not shows(1, 8):
        return "no first prompt"
    time.sleep(0.7)
    os.write(terminal, b"p to")
    time.sleep(gap)
    os.write(terminal, b"\x03")
    said = "a new prompt at once"
    if not shows(2, 1.5):
        os.write(terminal, b"\n")
        said = "no prompt, and Enter gives one" if shows(2, 1.5) else "no prompt, and Enter gives none"
        said += "; `KeyboardInterrupt` shows" if b"KeyboardInterrupt" in text else "; no `KeyboardInterrupt` shows"
    if "python" not in pathlib.Path(program).name:
        said += "; purba printed its interrupt line" if b"exits at once" in text else "; purba printed no interrupt line"
    os.killpg(pid, signal.SIGKILL)
    os.waitpid(pid, 0)
    return said


program, gap, runs = sys.argv[1], float(sys.argv[2]), int(sys.argv[3])
with concurrent.futures.ProcessPoolExecutor(6) as pool:
    counted = collections.Counter(pool.map(one, [program] * runs, [gap] * runs))
print(f"{gap} s between the key and Ctrl-C, {runs} runs")
for said, count in counted.most_common():
    print(f"  {count}x {said}")
