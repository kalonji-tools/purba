import time


def test_hangs() -> None:
    print("connecting")
    time.sleep(60)
    assert time.time() > 0


def test_never() -> None:
    got = 1
    assert got == 1
