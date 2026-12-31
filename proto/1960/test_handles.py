"""A module that takes SIGUSR1 for its own use."""

import os
import signal
import time

HEARD = []
signal.signal(signal.SIGUSR1, lambda signum, frame: HEARD.append(signum))


def test_hears_its_own_signal() -> None:
    os.kill(os.getpid(), signal.SIGUSR1)
    got = len(HEARD)
    assert got == 1


def test_hangs() -> None:
    time.sleep(300)
    got = 1
    assert got == 1
