from purba import raises


class Closed(Exception):
    pass


def lend(shelf):
    raise Closed("closed")


def test_refused():
    shelf = ["Dune"]
    with raises(Closed, match="closed"):
        lend(shelf)
    shelf.append("Emma")
    assert shelf == ["Dune", "Emma"]
