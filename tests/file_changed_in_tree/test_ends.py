import os
import threading
from pathlib import Path

# A thread that the load leaves makes each case load the module in its own process. The
# load ends the process of the first case.
threading.Thread(target=threading.Event().wait, daemon=True).start()
LOG = Path("load.log")
with LOG.open("a") as text:
    text.write("load\n")
if LOG.read_text() == "load\nload\n":
    os._exit(3)


def test_next() -> None:
    got = 1
    assert got == 1


def test_makes() -> None:
    got = Path("made.txt").write_text("a")
    assert got == 1
