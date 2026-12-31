"""Tests that return, whose process then never ends."""

import atexit
import threading
import time


def test_leaves_a_thread() -> None:
    threading.Thread(target=time.sleep, args=(300,)).start()
    got = 1
    assert got == 1


def test_leaves_an_atexit_function() -> None:
    atexit.register(time.sleep, 300)
    got = 1
    assert got == 1


def test_ends() -> None:
    got = 1
    assert got == 1
