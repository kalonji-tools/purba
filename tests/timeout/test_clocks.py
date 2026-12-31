import os
import time

from own import run_of
from purba import use


# Each wait here is shorter than the limit of 2 seconds, and two of them are longer.
def waits(ends: bool = True) -> int:
    if ends:
        time.sleep(1.3)
    return 1


def test_input_and_body(n: int = use(waits)) -> None:
    time.sleep(1.3)
    got = n + 1
    assert got == 2


def test_case_and_replay() -> None:
    run_of("case_and_replay")
    time.sleep(1.3)
    assert 1 == 1
    assert 2 == 2


def test_case_and_reading() -> None:
    case = os.getpid()
    time.sleep(1.3)
    assert 1 == 1
    assert waits(os.getpid() != case) == 1
