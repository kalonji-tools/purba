import time


class Shelf:
    def __del__(self) -> None:
        time.sleep(60)


def test_waits() -> None:
    print("before the ask")
    time.sleep(60)
    print("HIDDEN after the raise")
    assert 1 == 1


def test_waits_in_a_del() -> None:
    print("before the ask")
    shelf = Shelf()
    del shelf
    print("after the ask")
    assert 1 == 1


def test_goes_on() -> None:
    print("before the ask")
    n = 0
    while n < 10**12:
        try:
            n += 1
            time.sleep(60)
        except BaseException as error:
            print("after the ask:", error)
    assert n == 1


def test_passes() -> None:
    print("HIDDEN in a pass")
    assert 1 == 1
