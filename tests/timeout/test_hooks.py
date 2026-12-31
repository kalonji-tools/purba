import os
import time
from pathlib import Path

FORKS = Path("../forks")


# It hangs in the process of the first test, which is the first fork, and in the process that
# reads the first expectation of the second test alone, which is the third.
def hook() -> None:
    with FORKS.open("a") as forks:
        forks.write("x")
    if len(FORKS.read_text()) in (1, 3):
        time.sleep(60)


os.register_at_fork(after_in_child=hook)


def test_never_starts() -> None:
    assert 1 == 1


def test_reads_two() -> None:
    n = 1
    assert n == 1
    assert n == 1


def test_ends() -> None:
    assert 1 == 1
