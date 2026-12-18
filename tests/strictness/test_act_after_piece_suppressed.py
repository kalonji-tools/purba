from purba import raises


class Closed(Exception):
    pass


def lend(shelf):
    raise Closed("closed")


# purba: suppress[act-after-piece] this case shows the departure
def test_suppressed():
    shelf = ["Dune"]
    with raises(Closed, match="closed"):
        lend(shelf)
    shelf.append("Emma")
    assert shelf == ["Dune", "Emma"]
