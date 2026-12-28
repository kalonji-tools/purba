from shop.till import discount


def test_discount_is_small() -> None:
    price = discount(100)
    assert price > 98
