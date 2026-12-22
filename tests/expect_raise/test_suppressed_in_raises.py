from purba import raises


class Closed(Exception):
    pass


def lend(shelf):
    shelf.append("Dune")
    raise Closed("the library is closed")


def lend_checked(shelf):
    assert shelf == []
    shelf.append("Dune")
    raise Closed("the library is closed")


def tick(shelf):
    shelf.append("tick")
    return len(shelf)


# purba: suppress[assert-before-expectation] the act checks what lend gives
def test_read_alone():
    shelf = []
    with raises(Closed, match="closed"):
        assert lend(shelf) == 1
    assert tick(shelf) == 2
    assert tick(shelf) == 3


# purba: suppress[assert-before-expectation] the act checks what lend_checked gives
def test_helper_asserts():
    shelf = []
    with raises(Closed, match="closed"):
        assert lend_checked(shelf) == 1
    assert shelf == ["Dune"]
