# A case that imports pdb at its first stop asks late on a busy machine, so the load does it.
import pdb
import time
from pathlib import Path

from turns import ASKS, STOPPED, until

THIRD_ASKS = Path("../third-asks")


# It has the debugger until it ends, and the two others ask meanwhile.
def test_first() -> None:
    pdb.set_trace()
    STOPPED.touch()
    until(ASKS)
    time.sleep(0.3)
    got = 1
    assert got == 1


# It asks after the third one.
def test_second() -> None:
    until(THIRD_ASKS)
    time.sleep(0.5)
    ASKS.touch()
    pdb.set_trace()
    got = 1
    assert got == 1


def test_third() -> None:
    until(STOPPED)
    THIRD_ASKS.touch()
    pdb.set_trace()
    got = 1
    assert got == 1
