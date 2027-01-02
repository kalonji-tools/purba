import pdb
import time

from turns import ASKS, STOPPED, until


# It ends while the first one has the terminal, and its line waits though it comes first.
def test_before() -> None:
    until(STOPPED)
    got = 1
    assert got == 1


# It has the terminal from its first stop until it ends, and the second one asks between.
def test_first() -> None:
    breakpoint()
    STOPPED.touch()
    until(ASKS)
    time.sleep(0.3)
    print("between the stops")
    breakpoint()
    got = 1
    assert got == 1


# It ends then too, and test_second starts.
def test_fails() -> None:
    until(STOPPED)
    print("what it wrote")
    got = 1
    assert got == 2


# purba: timeout[2 s]
def test_second() -> None:
    print("what the second one wrote")
    ASKS.touch()
    pdb.set_trace()
    got = 1
    assert got == 1


def test_last() -> None:
    got = 1
    assert got == 1
