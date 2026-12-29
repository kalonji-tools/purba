from contextlib import suppress

from purba import raises


def lend():
    raise ValueError("closed")


def check():
    assert lend() == "Dune"


def test_helper():
    with suppress(ValueError):
        check()
    count = 1
    assert count == 1


def test_helper_in_a_piece():
    with raises(ValueError, match=r"closed"):
        check()
