import os
import signal
import time


def test_plain() -> None:
    time.sleep(4)
    got = 1
    assert got == 1


def test_self() -> None:
    time.sleep(0.5)
    os.kill(os.getpid(), signal.SIGINT)
    time.sleep(0.1)
    got = 1
    assert got == 1


def test_third() -> None:
    time.sleep(4)
    got = 1
    assert got == 1


def test_fourth() -> None:
    time.sleep(4)
    got = 1
    assert got == 1


def test_later() -> None:
    got = 1
    assert got == 1
