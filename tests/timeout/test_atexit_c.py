import atexit
import os

from own import runs_c_code

LOADED = os.getpid()


@atexit.register
def flush() -> None:
    if os.getpid() == LOADED:
        runs_c_code()


def test_ends() -> None:
    assert 1 == 1
