from shop.orders import Orders


def test_the_first_order_comes_first(orders: Orders) -> None:
    orders.place("tea")
    orders.place("milk")

    assert orders.next() == "tea"
