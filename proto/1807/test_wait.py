import signal
import subprocess
import time


def test_plain() -> None:
    time.sleep(5)
    got = 1
    assert got == 1


def test_child() -> None:
    child = subprocess.Popen(["sleep", "5.25"])
    child.wait()
    got = 1
    assert got == 1


def test_deaf() -> None:
    signal.signal(signal.SIGINT, signal.SIG_IGN)
    time.sleep(5)
    got = 1
    assert got == 1


def test_fourth() -> None:
    time.sleep(5)
    got = 1
    assert got == 1


def test_later() -> None:
    got = 1
    assert got == 1
