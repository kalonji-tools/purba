from purba import raises


class Closed(Exception):
    pass


def lend():
    raise Closed("the library is closed")


def shelve():
    return "Dune"


def test_held():
    with raises(Closed, match="closed") as caught:
        lend()
    assert str(caught.value) == "the library is closed"


def test_alone():
    with raises(Closed, match="^the library is closed$"):
        lend()


def test_no_raise():
    with raises(Closed, match="closed") as caught:
        shelve()
    assert str(caught.value) == "the library is closed"


def test_other_message():
    with raises(Closed, match="open"):
        lend()


def test_other_type():
    with raises(KeyError, match="Dune"):
        lend()


def test_after():
    shelf = []
    with raises(Closed, match="closed"):
        lend()
    shelf.append("Dune")
    assert shelf == ["Dune"]


def test_type_alone():
    with raises(Closed):
        lend()
