import atexit
import time
from pathlib import Path

LATE = Path("late.txt")


# It runs after the test, as the process of the case ends. By the time that it writes, a
# walk that does not wait for that end is over.
def writes_late() -> None:
    time.sleep(0.5)
    LATE.touch()


def test_makes_late() -> None:
    atexit.register(writes_late)
    assert LATE.exists() is False


def test_next() -> None:
    assert LATE.exists() is True
