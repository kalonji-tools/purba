"""A slow `__eq__`, read alone in the second and in the third expectation."""

import time


class Slow:
    def __eq__(self, other: object) -> bool:
        time.sleep(4)
        return True


def test_reads() -> None:
    n, slow = 1, Slow()
    assert n == 1
    assert slow == 2
    assert slow == 3


def test_beside() -> None:
    time.sleep(6)
    got = 1
    assert got == 1
