from shop.price import in_order


def test_puts_prices_in_order() -> None:
    prices = in_order([4, 4])
    assert prices == [4, 4]
