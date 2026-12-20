import warnings


def lend(shelf):
    warnings.warn("the shelf is full", UserWarning)
    shelf.append("Emma")


# purba: suppress[unexpected-warning] this case shows the departure
def test_suppressed():
    shelf = ["Dune"]
    lend(shelf)
    assert shelf == ["Dune", "Emma"]
