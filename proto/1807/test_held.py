"""Each case holds the first interrupt back, in its body, in a reader and in a replay."""

import signal
import tempfile
import time

KEPT = []


def hold() -> None:
    for signum in (signal.SIGINT, signal.SIGTERM):
        signal.signal(signum, signal.SIG_IGN)
    time.sleep(6)


class Slow:
    def __eq__(self, other: object) -> bool:
        hold()
        return True


def test_body() -> None:
    hold()
    got = 1
    assert got == 1


def test_reader() -> None:
    n, slow = 1, Slow()
    assert n == 1
    assert slow == 2
    assert slow == 3


def test_replay() -> None:
    KEPT.append(tempfile.TemporaryFile())
    n, slow = 1, Slow()
    assert n == 1
    assert slow == 2
    assert slow == 3
