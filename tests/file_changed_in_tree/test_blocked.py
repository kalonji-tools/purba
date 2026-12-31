import atexit
import threading
from pathlib import Path

from purba import Checkpoints, Fingerprints, use

# A thread that the load leaves makes each case load the module in its own process. The
# end of that process removes the file that the load made.
threading.Thread(target=threading.Event().wait, daemon=True).start()
PID = Path("server.pid")
PID.write_text("1")
atexit.register(PID.unlink)


class Drawer(Checkpoints[list[int], None], Fingerprints[list[int]]):
    def open(self) -> list[int]:
        return []

    def checkpoint(self, value: list[int], /) -> None:
        return None

    def restore(self, value: list[int], mark: None, /) -> None:
        return None

    def fingerprint(self, value: list[int], /) -> object:
        return tuple(value)


def test_leaves(drawer: list[int] = use(Drawer)) -> None:
    drawer.append(1)
    got = len(drawer)
    assert got == 1


def test_takes(drawer: list[int] = use(Drawer)) -> None:
    got = len(drawer)
    assert got == 0


def test_next() -> None:
    got = PID.read_text()
    assert got == "1"


def test_makes() -> None:
    got = Path("made.txt").write_text("a")
    assert got == 1
