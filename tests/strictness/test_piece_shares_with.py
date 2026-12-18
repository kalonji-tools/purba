import contextlib

from purba import raises


class Closed(Exception):
    pass


def lend(shelf):
    raise Closed("closed")


def test_refused():
    shelf = ["Dune"]
    with raises(Closed, match="closed"), contextlib.nullcontext():
        lend(shelf)
    assert shelf == ["Dune"]
