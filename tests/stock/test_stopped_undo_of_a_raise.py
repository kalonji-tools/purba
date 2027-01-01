import time
from pathlib import Path

from purba import Checkpoints, Fingerprints, use


# tests/interrupt.bats sends a Ctrl-C once `marker` exists.
class Slow(Checkpoints[int, int], Fingerprints[int]):
    def open(self) -> int:
        return 1

    def checkpoint(self, value: int, /) -> int:
        return 0

    def restore(self, value: int, mark: int, /) -> None:
        Path("../marker").touch()
        time.sleep(3)

    def fingerprint(self, value: int, /) -> object:
        return value


def raises() -> int:
    raise ValueError("closed")


def test_stopped(rows: int = use(Slow), n: int = use(raises)) -> None:
    got = rows + n
    assert got == 2
