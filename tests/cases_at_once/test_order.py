import threading
from pathlib import Path

from own import until

LAST = Path("../last")
SECOND = Path("../second.txt")


# Its line is the first one, and it ends after the two others.
def test_first() -> None:
    print("the first one, as it starts")
    until(LAST.exists)
    print("the first one, once the last one ran")
    got = 1
    assert got == 2


# The thread that it leaves alive makes a replay read the second expectation.
def test_second() -> None:
    with SECOND.open("a") as file:
        file.write("x")
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    print("the second one")
    got = 1
    assert got == 2
    assert got == 3


def test_last() -> None:
    LAST.touch()
    assert SECOND.read_text() == "xx"
