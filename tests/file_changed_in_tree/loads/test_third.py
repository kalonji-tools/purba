import os
import threading
from pathlib import Path

# A thread that the load leaves makes each case load the module in its own process.
threading.Thread(target=threading.Event().wait, daemon=True).start()
Path("third.txt").write_text(str(os.getpid()))


def test_next() -> None:
    got = int(Path("third.txt").read_text()) == os.getpid()
    assert got is True


def test_makes() -> None:
    got = Path("own.txt").write_text("a")
    assert got == 1
