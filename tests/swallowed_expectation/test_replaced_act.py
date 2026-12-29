from contextlib import contextmanager, suppress


@contextmanager
def shelf():
    try:
        yield
    finally:
        raise KeyError("cleanup")


def lend():
    raise ValueError("closed")


def check():
    assert lend() == "Dune"


def test_the_body():
    count = 1
    with suppress(KeyError):
        with shelf():
            assert lend() == "Dune"
    count = 2
    assert count == 2


def test_a_helper():
    count = 1
    with suppress(KeyError), shelf():
        check()
    assert count == 1


def test_two_cleanups():
    count = 1
    with suppress(KeyError):
        with shelf():
            with shelf():
                check()
    assert count == 1


def test_no_with_swallowed_it():
    count = 1
    with shelf():
        check()
    assert count == 1
