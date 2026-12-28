import time


def test_long() -> None:
    print("long writes")
    time.sleep(60)
    got = 1
    assert got == 1


def test_debugged() -> None:
    total = 41
    breakpoint()
    assert total == 41


def test_waits() -> None:
    total = 42
    time.sleep(0.3)
    breakpoint()
    assert total == 42


def test_done() -> None:
    got = 1
    assert got == 1
