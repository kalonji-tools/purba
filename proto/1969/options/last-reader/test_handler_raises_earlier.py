import os
import signal
import time
from pathlib import Path

CASE = []


class Stop(Exception):
    pass


def stop(signum, frame):
    raise Stop


class Slow:
    def __eq__(self, other):
        if os.getpid() not in CASE and other == 2:
            Path("../marker-" + Path.cwd().name).touch()
            time.sleep(1.5)
        return True


def test_one():
    CASE.append(os.getpid())
    signal.signal(signal.SIGINT, stop)
    n, slow = 1, Slow()
    assert n == 1
    assert slow == 2
    assert slow == 3


def test_two():
    assert 1 == 1
