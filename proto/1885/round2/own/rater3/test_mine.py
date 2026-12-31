from shop.shelf import shelve


def test_shelves_every_pen() -> None:
    pens = [1, 7]
    shelf = shelve(pens)
    assert len(shelf) == 2
