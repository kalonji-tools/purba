from shop.shelf import cheapest


def test_finds_the_cheapest_price() -> None:
    price = cheapest([0, 5])
    assert price == 0
