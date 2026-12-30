from shop.stock import left


def test_an_unknown_item_has_none_left() -> None:
    got = left("pen")
    assert got == 0
