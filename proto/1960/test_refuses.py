"""Tests that a soft stop does not end, or that try not to end by it."""

import itertools
import signal
import time

from own import catches, stubborn


def test_catches_exception() -> None:
    got = "ran on"
    try:
        time.sleep(300)
    except Exception:
        got = "caught it"
    assert got == "never"


def test_catches_everything_and_ends() -> None:
    got = catches(300)
    assert got == "caught it"


def test_catches_everything_and_goes_on() -> None:
    got = stubborn(300)
    assert got == 300


def test_blocks_the_signal() -> None:
    signal.pthread_sigmask(signal.SIG_BLOCK, [signal.SIGUSR1])
    time.sleep(300)
    got = 1
    assert got == 1


def test_runs_c_code() -> None:
    got = sum(itertools.repeat(1, 10**13))
    assert got == 1


def test_uses_the_signal_itself() -> None:
    signal.signal(signal.SIGUSR1, lambda signum, frame: None)
    time.sleep(300)
    got = 1
    assert got == 1


def test_ends() -> None:
    got = 1
    assert got == 1
