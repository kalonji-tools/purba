import threading
import time


def test_replayed() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = 1
    assert got == 1
    assert got == 1
    assert got == 1


def test_1() -> None:
    time.sleep(0.1)
    got = 1
    assert got == 1


def test_2() -> None:
    time.sleep(0.1)
    got = 1
    assert got == 1


def test_3() -> None:
    time.sleep(0.1)
    got = 1
    assert got == 1


def test_4() -> None:
    time.sleep(0.1)
    got = 1
    assert got == 1


def test_5() -> None:
    time.sleep(0.1)
    got = 1
    assert got == 1


def test_6() -> None:
    time.sleep(0.1)
    got = 1
    assert got == 1


