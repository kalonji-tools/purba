from purba import raises


class Closed(Exception):
    pass


def lend(shelf):
    raise Closed("closed")


# purba: suppress[piece-arguments] this case shows the departure
def test_suppressed():
    shelf = ["Dune"]
    with raises((Closed, KeyError), match="closed"):
        lend(shelf)
    assert shelf == ["Dune"]
