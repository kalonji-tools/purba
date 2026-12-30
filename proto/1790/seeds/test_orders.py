from purba import use

from shop.orders import Orders
from stocks import OrdersDb


def test_the_first_order_comes_first(orders: Orders = use(OrdersDb)) -> None:
    orders.place("tea")
    orders.place("milk")

    assert orders.next() == "tea"
