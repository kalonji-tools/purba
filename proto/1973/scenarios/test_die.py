import os
import signal
import time

ZYGOTE = os.getpid()


def test_kills():
    time.sleep(0.2)
    os.kill(ZYGOTE, signal.SIGKILL)
    assert 1 == 1


def test_needs_a_replay():
    time.sleep(0.5)
    got = [1]
    assert got == [2]
    assert got == [3]


def test_needs_too():
    time.sleep(0.4)
    got = [1]
    assert got == [1]
    assert got == [3]


def test_passes():
    time.sleep(0.6)
    assert 1 == 1


def test_left():
    assert 1 == 1


def test_left_2():
    assert 1 == 1
