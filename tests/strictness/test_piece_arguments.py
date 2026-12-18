from purba import raises


class Closed(Exception):
    pass


def lend(shelf):
    raise Closed("closed")


def test_refused():
    shelf = ["Dune"]
    with raises((Closed, KeyError), match="closed"):
        lend(shelf)
    assert shelf == ["Dune"]
