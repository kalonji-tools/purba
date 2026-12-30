import os
import signal
from pathlib import Path

from purba import Checkpoints, Fingerprints, use


class Slow(Checkpoints[Path, int], Fingerprints[Path]):
    taken = 0

    def open(self):
        path = Path("../slow.txt")
        path.write_text("0")
        return path

    def checkpoint(self, value, /):
        return 0

    def restore(self, value, mark, /):
        Path("../restored").touch()

    def fingerprint(self, value, /):
        self.taken += 1
        if self.taken == 2:
            os.kill(os.getppid(), signal.SIGINT) if False else signal.raise_signal(signal.SIGINT)
        return value.read_text()


def test_stops(slow: Path = use(Slow)) -> None:
    slow.write_text("1")

    assert slow.read_text() == "1"


def test_never_runs() -> None:
    items = [1]

    assert len(items) == 1
