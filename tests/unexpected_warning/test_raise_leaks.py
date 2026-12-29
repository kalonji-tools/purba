from contextlib import contextmanager


def lend():
    shelf = open(__file__)
    raise ValueError("closed")


@contextmanager
def shelf():
    kept = open(__file__)
    try:
        yield
    finally:
        raise KeyError("cleanup")


def test_the_call():
    assert lend() == "Dune"


def test_a_cleanup():
    count = 1
    with shelf():
        assert count == 1
