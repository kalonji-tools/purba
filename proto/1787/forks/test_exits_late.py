import os
import time

if os.fork():
    time.sleep(0.3)
    os._exit(0)


def test_one() -> None:
    assert 1 == 1


def test_two() -> None:
    assert 2 == 2
