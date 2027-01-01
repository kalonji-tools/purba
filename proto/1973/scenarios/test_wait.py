import time


def _waits(n):
    time.sleep(0.5)
    print("case", n)
    return n


def test_a():
    assert _waits(1) == 1


def test_b():
    assert _waits(2) == 3


def test_c():
    assert _waits(3) == 3


def test_d():
    assert _waits(4) == 5


def test_e():
    assert _waits(5) == 5


def test_f():
    assert _waits(6) == 6
