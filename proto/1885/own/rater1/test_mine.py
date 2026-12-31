from shop.shelf import tidy


def test_keeps_every_item() -> None:
    items = [1, 7]
    shelf = tidy(items)
    assert len(shelf) == 2
