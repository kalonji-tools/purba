"""Why tune's `case` declares `tune` before `*args`: pyright and ty refuse a keyword after a
ParamSpec's `*args`, and ty then also flags the right case."""

from collections.abc import Callable, Sequence
from typing import ParamSpec, TypeVar

P = ParamSpec("P")
R = TypeVar("R")


def case(
    test: Callable[P, R], /, *args: P.args, tune: Sequence[object] = (), **kwargs: P.kwargs
) -> R: ...


def test_t(title: str) -> None: ...


ok = case(test_t, title="a")  # a right case
wrong = case(test_t, title=3)  # a wrong type
