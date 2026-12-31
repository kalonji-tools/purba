import time
from pathlib import Path

from purba import Fingerprints, Samples, use
from stocks import Server, log


# tests/interrupt.bats sends a Ctrl-C once `marker` exists.
class SlowDrop(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return 1

    def discard(self, value: int, /) -> None:
        log("SlowDrop.discard")
        Path("../marker").touch()
        time.sleep(3)
        log("SlowDrop.discarded")

    def fingerprint(self, value: int, /) -> object:
        return value


def test_stopped(url: str = use(Server), rows: int = use(SlowDrop)) -> None:
    got = rows
    assert got == 1
