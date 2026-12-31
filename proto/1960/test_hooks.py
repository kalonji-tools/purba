"""A fork hook that hangs in the process of the first test, and one that hangs in a process that reads one expectation alone."""

import os
import pathlib
import time

FORKS = pathlib.Path(os.environ["PROBE_KEPT"], "forks.txt")


def counts() -> None:
    with FORKS.open("a") as file:
        file.write("x")
    if len(FORKS.read_text()) in (1, 3):
        time.sleep(300)


os.register_at_fork(after_in_child=counts)


def test_never_starts() -> None:
    got = 1
    assert got == 1


def test_reads_two() -> None:
    got = 1
    assert got == 1
    assert got == 1


def test_ends() -> None:
    got = 1
    assert got == 1
