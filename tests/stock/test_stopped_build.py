import time
from pathlib import Path

from purba import use
from stocks import Users


# tests/interrupt.bats sends a Ctrl-C once `marker` exists.
def slow() -> int:
    Path("../marker").touch()
    time.sleep(3)
    return 1


def test_stopped(users: Path = use(Users), n: int = use(slow)) -> None:
    Path("../called").touch()
