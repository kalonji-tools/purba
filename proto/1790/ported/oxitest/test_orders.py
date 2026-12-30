from conftest import orders
from oxitest import Fixture

from shop.orders import Orders


def test_the_first_order_comes_first(orders: Fixture[Orders]) -> None:
    orders.place("tea")
    orders.place("milk")

    assert orders.next() == "tea"
