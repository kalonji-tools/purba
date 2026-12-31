"""An `__eq__` that never ends, in the process that reads one expectation alone."""

import os
from own import stubborn

CASE = os.getpid()


class Slow:
    def __init__(self) -> None:
        self.case = os.getpid()

    def __eq__(self, other: object) -> bool:
        if os.getpid() != self.case:
            stubborn(300)
        return True


def test_reads() -> None:
    n, slow = 1, Slow()
    assert n == 1
    assert slow == 2


def test_ends() -> None:
    got = 1
    assert got == 1
