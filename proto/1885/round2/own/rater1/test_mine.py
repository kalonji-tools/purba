from shop.shelf import in_order


def test_keeps_every_price() -> None:
    prices = in_order([3, 7])
    assert sorted(prices) == [3, 7]
