import collections.abc
import typing

import app
from app import Order, checkout

from cases import case


# K1: a class's name
def test_k1_name() -> None:
    order = checkout("ann")
    assert isinstance(order, Order)


# K2: a dotted name
def test_k2_dotted() -> None:
    order = checkout("ann")
    assert isinstance(order, app.Order)


# K3: a tuple of names
def test_k3_tuple() -> None:
    order = checkout("ann")
    assert isinstance(order.total, (int, float))


# K4: a union by |
def test_k4_union() -> None:
    order = checkout("ann")
    assert isinstance(order.total, int | None)


# K5: a type that a call computes
def test_k5_computed() -> None:
    order = checkout("ann")
    other = checkout("bob")
    assert isinstance(order, type(other))


# K6: a name that the act binds to a class
def test_k6_local() -> None:
    kind = Order
    order = checkout("ann")
    assert isinstance(order, kind)


# K7: an input that each case gives a class
def test_k7_input(kind: type) -> None:
    order = checkout("ann")
    assert isinstance(order, kind)


k7 = case(test_k7_input, kind=Order)


# K8: a typing alias, which is no class
def test_k8_typing() -> None:
    order = checkout("ann")
    assert isinstance(order.__dict__, typing.Mapping)


# K9: an abc class by a dotted name
def test_k9_abc() -> None:
    order = checkout("ann")
    assert isinstance(order.__dict__, collections.abc.Mapping)


# K10: a value that is no type at all
def test_k10_no_type() -> None:
    order = checkout("ann")
    assert isinstance(order, 5)
