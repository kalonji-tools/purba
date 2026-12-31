"""A module whose `atexit` function never ends."""

import atexit
import os
import time

LOADED = os.getpid()


@atexit.register
def wait() -> None:
    if os.getpid() == LOADED:
        time.sleep(300)


def test_ends() -> None:
    got = 1
    assert got == 1
