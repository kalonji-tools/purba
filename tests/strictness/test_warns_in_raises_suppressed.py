import warnings

from purba import raises, warns


class Closed(Exception):
    pass


def lend(shelf):
    warnings.warn("late", UserWarning)
    raise Closed("closed")


# purba: suppress[warns-in-raises] this case shows the departure
def test_suppressed():
    shelf = ["Dune"]
    with raises(Closed, match="closed"):
        with warns(UserWarning, match="late"):
            lend(shelf)
    assert shelf == ["Dune"]
