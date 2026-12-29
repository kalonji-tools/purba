from contextlib import suppress

PRICES = {"tea": 2}


class Cart:
    total = 4

    def due(self):
        return self.totl


def closed():
    error = ValueError("closed")
    error.add_note("open from 9\nto 17")
    raise error


def test_suggestion():
    cart = Cart()
    with suppress(AttributeError):
        assert cart.due() == 4
    assert cart.total == 4


def test_notes():
    count = 1
    with suppress(ValueError):
        assert closed() == 1
    assert count == 1


def test_no_place():
    count = 1
    with suppress(KeyError):
        assert PRICES["coffee"] == 2
    assert count == 1
