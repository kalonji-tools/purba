import time

from own import catches


def test_fails_after_the_ask() -> None:
    assert catches() == "slept"


def test_raises_after_the_ask() -> None:
    assert catches() == "caught"
    raise ValueError


def test_catches_each_exception() -> None:
    n = 0
    while n >= 0:
        try:
            time.sleep(60)
        except Exception:
            n += 1
    assert n == -1
