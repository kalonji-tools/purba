import os
import time
from pathlib import Path

from own import Rows, goes_on
from purba import use


# A process that purba forks from the test reads the second expectation alone.
def test_reader_sleeps() -> None:
    case = os.getpid()

    def got() -> int:
        if os.getpid() != case:
            time.sleep(60)
        return 1

    assert 1 == 1
    assert got() == 1


def test_reader_goes_on(rows: Path = use(Rows)) -> None:
    case = os.getpid()

    def got() -> int:
        if os.getpid() != case:
            goes_on()
        return 1

    assert rows.read_text() == ""
    assert got() == 1


# purba killed the reading, and not the case, which undid its stock.
def test_takes_the_rows(rows: Path = use(Rows)) -> None:
    assert rows.read_text() == ""


# purba: timeout[1 s]
def test_reader_under_a_comment() -> None:
    case = os.getpid()

    def got() -> int:
        if os.getpid() != case:
            time.sleep(60)
        return 1

    assert 1 == 1
    assert got() == 1
