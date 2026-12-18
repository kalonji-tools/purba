from app import Order, checkout

from cases import case


# M1: a class that the test picks by a condition, as loguru's test does
def test_m1_condition(colors: bool) -> None:
    order = checkout("ann")
    assert isinstance(order, Order if colors else int)


m1 = case(test_m1_condition, colors=True)


# M2: an input with a default, in a test with no case
def test_m2_default(kind: type = Order) -> None:
    order = checkout("ann")
    assert isinstance(order, kind)


# M3: a dotted name whose head is an input
def test_m3_input_attr(kind: type) -> None:
    order = checkout("ann")
    assert isinstance(order, kind.__base__)


m3 = case(test_m3_input_attr, kind=Order)


# M4: a dotted name that a case gives
def test_m4_input_dotted(kind: type) -> None:
    order = checkout("ann")
    assert isinstance(order, kind)


import app  # noqa: E402

m4 = case(test_m4_input_dotted, kind=app.Order)
