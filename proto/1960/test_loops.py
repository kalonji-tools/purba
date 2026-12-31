"""Loops in the body of a test, which never end."""

import time


def test_computes() -> None:
    n = 0
    while n >= 0:
        n += 1
    assert n == 1


def test_waits_in_a_loop() -> None:
    n = 0
    while n >= 0:
        n += 1
        time.sleep(0.01)
    assert n == 1


def spin() -> int:
    n = 0
    while n >= 0:
        n += 1
    return n


def test_calls_a_loop() -> None:
    got = spin()
    assert got == 1


def test_ends() -> None:
    got = 1
    assert got == 1
