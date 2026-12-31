import time
from pathlib import Path

from purba import Checkpoints, Fingerprints, use
from stocks import Server, log


# tests/interrupt.bats sends a Ctrl-C once `marker` exists.
class Slow(Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> int:
        return 1

    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> None:
        log("Slow.restore")
        Path("../marker").touch()
        time.sleep(3)
        log("Slow.restored")

    def fingerprint(self, value: int, /) -> object:
        log("Slow.fingerprint")
        return value


def test_stopped(url: str = use(Server), rows: int = use(Slow)) -> None:
    got = rows
    assert got == 1
