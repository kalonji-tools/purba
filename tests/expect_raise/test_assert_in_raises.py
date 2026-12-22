from purba import raises


class Closed(Exception):
    pass


def lend(shelf):
    shelf.append("Dune")
    raise Closed("the library is closed")


def shelve(shelf):
    shelf.append("Dune")
    return 1


def test_assert_in_raises():
    shelf = []
    with raises(Closed, match="closed"):
        assert lend(shelf) == 1
    assert shelf == ["Dune"]


# purba: suppress[assert-before-expectation] the act checks what lend gives
def test_suppressed():
    shelf = []
    with raises(Closed, match="closed"):
        assert lend(shelf) == 1
    assert shelf == ["Dune"]


def test_piece_fails():
    shelf = []
    with raises(Closed, match="closed"):
        assert shelve(shelf) == 1
    assert shelf == ["Dune"]
