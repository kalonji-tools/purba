from contextlib import contextmanager, suppress

from purba import raises


@contextmanager
def shelf():
    try:
        yield
    finally:
        raise KeyError("cleanup")


class Shut:
    def __enter__(self):
        raise KeyError("entry")

    def __exit__(self, *raised):
        return None


def lend():
    raise ValueError("closed")


def test_a_line_follows():
    count = 1
    with suppress(KeyError):
        with shelf():
            assert count == 1
        assert count == 1


def test_the_body_raised():
    count = 1
    with suppress(KeyError):
        with shelf():
            lend()
            count = 2
    assert count == 1


def test_the_second_round():
    count = 0
    for text in ("1", "x"):
        with suppress(KeyError):
            with shelf():
                count += int(text)
                count += 10
    assert count == 11


def test_the_entry():
    count = 1
    with suppress(KeyError):
        with Shut():
            count = 2
    assert count == 1


def test_a_branch():
    count = 0
    with raises(KeyError, match="cleanup"):
        with shelf():
            if count == 0:
                count = 1
    assert count == 1


def test_a_raises_that_failed():
    count = 0
    with suppress(AssertionError):
        with raises(KeyError, match="cleanup"):
            count = 3
