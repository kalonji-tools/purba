import time
from pathlib import Path

from own import log, until

CLOSED = Path("../closed")


def test_first() -> None:
    assert 1 == 1


# purba writes its line once the reader of stdout went away, while the two that hang run.
def test_second() -> None:
    until(CLOSED.exists)
    assert 1 == 1


# A purba that waits for no cleanup ends before the line is in the log.
def hangs(name: str) -> None:
    try:
        log(f"+{name}")
        time.sleep(60)
    finally:
        time.sleep(1)
        log(f"-{name}")


def test_hangs() -> None:
    hangs("hangs")


def test_hangs_too() -> None:
    hangs("hangs too")


def test_never_starts() -> None:
    log("+never")
    assert 1 == 1
