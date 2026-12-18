import app
from app import Order, checkout

from cases import case


# F1: a class's name
def test_f1_name() -> None:
    order = checkout("ann")
    assert isinstance(order, str)


# F2: a dotted name
def test_f2_dotted() -> None:
    order = checkout("ann")
    assert isinstance(order.total, app.Order)


# F3: a tuple
def test_f3_tuple() -> None:
    order = checkout("ann")
    assert isinstance(order, (int, float))


# F4: a union
def test_f4_union() -> None:
    order = checkout("ann")
    assert isinstance(order, int | None)


# F5: an input that a case gives a class
def test_f5_input(kind: type) -> None:
    order = checkout("ann")
    assert isinstance(order.total, kind)


f5 = case(test_f5_input, kind=Order)


# F6: an input inside a tuple
def test_f6_input_tuple(kind: type) -> None:
    order = checkout("ann")
    assert isinstance(order.total, (kind, str))


f6 = case(test_f6_input_tuple, kind=Order)


# F7: an input that a case gives a computed type
def test_f7_input_computed(kind: type) -> None:
    order = checkout("ann")
    assert isinstance(order, kind)


f7 = case(test_f7_input_computed, kind=type(checkout("bob")))
