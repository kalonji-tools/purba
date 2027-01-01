import time


def test_first():
    print("first before")
    breakpoint()
    print("first after")
    time.sleep(0.2)
    assert 1 == 1


def test_quick():
    print("quick")
    assert 2 == 3


def test_second():
    print("second before")
    breakpoint()
    assert 3 == 3


def test_later():
    time.sleep(0.1)
    assert 4 == 4


def test_last():
    breakpoint()
    breakpoint()
    assert 5 == 5
