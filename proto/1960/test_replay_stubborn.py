"""The test keeps a file open, so purba replays it, and the replay never ends."""

import os
import tempfile
from own import stubborn

KEPT = []
CASE = os.path.join(os.environ["PROBE_KEPT"], "case.txt")


class Slow:
    def __eq__(self, other: object) -> bool:
        if os.path.exists(CASE) and open(CASE).read() != str(os.getpid()):
            stubborn(300)
        return True


def test_replays() -> None:
    KEPT.append(tempfile.TemporaryFile())
    if not os.path.exists(CASE):
        with open(CASE, "w") as file:
            file.write(str(os.getpid()))
    n, slow = 1, Slow()
    assert n == 1
    assert slow == 2


def test_ends() -> None:
    got = 1
    assert got == 1
