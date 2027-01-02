import os
import signal
import time

from turns import ASKS, STOPPED, until

PURBA = os.getppid()


# The first one calls it at its prompt, once the second one waits for its turn.
def strike() -> None:
    STOPPED.touch()
    until(ASKS)
    time.sleep(0.5)
    os.kill(PURBA, signal.SIGTERM)
    time.sleep(20)


def test_first() -> None:
    breakpoint()


def test_waits() -> None:
    until(STOPPED)
    ASKS.touch()
    try:
        breakpoint()
    finally:
        print("the cleanup of the one that waits")
