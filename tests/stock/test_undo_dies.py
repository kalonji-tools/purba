import atexit
import os
import threading

from purba import use
from stocks import Held


def die() -> None:
    os._exit(0)


# purba runs the atexit functions after the undo, and this one ends the process.
# A thread alive at the first expectation would make a replay read the second one.
def test_dies(held: str = use(Held)) -> None:
    atexit.register(die)
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = len(held)
    assert got == 4
    assert got > 3
