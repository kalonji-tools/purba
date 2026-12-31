"""A test that takes 60 % of the limit, and one that never ends."""

import time

from own import pause


def test_naps() -> None:
    pause(0.6)
    got = 1
    assert got == 1


def test_sleeps() -> None:
    time.sleep(300)
    got = 1
    assert got == 1
