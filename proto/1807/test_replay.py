"""The test keeps a file open, so purba replays it for its second expectation."""

import tempfile
import time

KEPT = []


class Slow:
    def __eq__(self, other: object) -> bool:
        time.sleep(4)
        return True


def test_replays() -> None:
    KEPT.append(tempfile.TemporaryFile())
    n, slow = 1, Slow()
    assert n == 1
    assert slow == 2
    assert slow == 3


def test_beside() -> None:
    time.sleep(6)
    got = 1
    assert got == 1
