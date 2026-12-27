import time


def test_plain() -> None:
    time.sleep(5)
    got = 1
    assert got == 1


def test_tty() -> None:
    with open("/dev/tty") as tty:
        tty.readline()
    got = 1
    assert got == 1
