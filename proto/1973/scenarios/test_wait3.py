import time


def test_one():
    breakpoint()
    assert 1 == 1


def test_two():
    try:
        breakpoint()
    finally:
        print("two undone")
    assert 1 == 1


def test_three():
    breakpoint()
    assert 1 == 1


def test_four():
    time.sleep(0.1)
    assert 1 == 1
