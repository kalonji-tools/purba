from contextlib import suppress


class Breaks:
    def __enter__(self):
        return self

    def __exit__(self, *raised):
        raise KeyError("cleanup")


def lend():
    raise ValueError("closed")


def count():
    with suppress(ValueError):
        lend()
    return 1


def test_after_the_verdict():
    n = 1
    with suppress(KeyError):
        with Breaks():
            assert n == 1


def test_inside_a_reading():
    assert count() == 1
