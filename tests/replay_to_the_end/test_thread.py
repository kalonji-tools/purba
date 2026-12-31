import atexit
import threading
import time
from pathlib import Path

from again import count

LATE = Path("late.txt")


# Python waits for this thread as a process ends, since it is no daemon. Only then does
# it run the `atexit` function, which removes the file.
def late() -> None:
    time.sleep(0.3)
    LATE.touch()
    count("late")


def test_leaves_a_thread() -> None:
    atexit.register(LATE.unlink, missing_ok=True)
    threading.Thread(target=late).start()
    got = 1
    assert got == 1
    assert got > 0
    assert got < 2
