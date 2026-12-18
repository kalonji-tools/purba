import contextlib

from purba import raises


class Closed(Exception):
    pass


def lend(shelf):
    raise Closed("closed")


# purba: suppress[piece-shares-with] this case shows the departure
def test_suppressed():
    shelf = ["Dune"]
    with raises(Closed, match="closed"), contextlib.nullcontext():
        lend(shelf)
    assert shelf == ["Dune"]
