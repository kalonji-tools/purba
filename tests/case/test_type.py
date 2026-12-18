from purba import case


class Order:
    def __init__(self, total: int) -> None:
        self.total = total


def checkout(name: str) -> Order:
    return Order(len(name))


def test_kind(kind: type) -> None:
    order = checkout("ann")
    assert isinstance(order.total, kind)


count = case(test_kind, kind=int)
total = case(test_kind, kind=Order)
