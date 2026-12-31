import time


def wärtet() -> int:
    time.sleep(60)
    return 1


def test_calls_a_name_beyond_ascii() -> None:
    assert wärtet() == 1


def deep(n: int) -> int:
    if n == 0:
        time.sleep(60)
        return 1
    return deep(n - 1)


def test_goes_deep() -> None:
    assert deep(150) == 1
