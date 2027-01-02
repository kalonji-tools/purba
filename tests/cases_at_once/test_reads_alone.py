import os
import time
from pathlib import Path

from own import log, started, until


# Hangs only in the process that reads the expectation alone, and not in the one of the case.
def reads(name: str, case: int) -> str:
    if os.getpid() != case:
        log(f"+{name}")
        until(lambda: started() >= {"one", "two"})
        if name == "one":
            time.sleep(0.5)
            Path("../marker").touch()
        time.sleep(60)
    return name


def test_one() -> None:
    case = os.getpid()
    got = 1
    assert got == 1
    assert reads("one", case) == "one"


def test_two() -> None:
    case = os.getpid()
    got = 1
    assert got == 1
    assert reads("two", case) == "two"
