"""Each way a case or a stage of test_home.py reaches this module."""

from __future__ import annotations

from cases import case, use
from test_home import holder, one, tally, test_count
from test_home import test_count as counted

two = case(test_count, n=2, box=use(tally))  # a case of a test of another module
three = case(counted, n=3, box=use(tally))  # the same, through an alias
four = case(tally, start=4)  # a case of a fixture


def wrapped(inner: list[int] = use(one)) -> list[int]:  # a fixture whose default is a stage
    return inner


def test_more(box: list[int]) -> list[int]:
    box.append(9)
    assert box == [0, 1, 9]
    return box


more = case(test_more, box=use(one))  # takes the stage itself


def test_product(box: list[int]) -> None:
    assert box == [0, 1]


product = case(test_product, box=one.product)  # takes its product


def test_through(box: list[int]) -> None:
    assert box == [0, 1]


through = case(test_through, box=use(wrapped))  # through a fixture's default


def test_nested(box: list[int]) -> None:
    assert box == [0, 1]


nested = case(test_nested, box=use(holder, inner=use(one)))  # through a nested use


def test_after(box: list[int]) -> None:
    assert box == [0, 1, 9]


after = case(test_after, box=use(more))  # a stage of this module, on one of another
