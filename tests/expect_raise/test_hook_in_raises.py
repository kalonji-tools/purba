import sys

from purba import raises


class Closed(Exception):
    pass


def lend(shelf):
    shelf.append("Dune")
    sys.unraisablehook = print
    raise Closed("the library is closed")


def test_hook_in_raises():
    shelf = []
    with raises(Closed, match="closed"):
        lend(shelf)
    assert shelf == ["Dune"]
