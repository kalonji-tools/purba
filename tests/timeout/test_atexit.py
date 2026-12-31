import atexit
import os
import time

LOADED = os.getpid()


@atexit.register
def flush() -> None:
    if os.getpid() == LOADED:
        time.sleep(60)


def test_ends() -> None:
    assert 1 == 1
