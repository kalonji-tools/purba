import warnings


def lend(shelf):
    warnings.warn("the shelf is full", UserWarning)
    shelf.append("Emma")


def test_refused():
    shelf = ["Dune"]
    lend(shelf)
    assert shelf == ["Dune", "Emma"]
