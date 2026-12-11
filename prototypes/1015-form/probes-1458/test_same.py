"""Scratch probe for #1458: which cases of one test give the same inputs, and does the 1015 runner
run each? Not committed."""

from __future__ import annotations

import random
from collections.abc import Callable

from cases import case, use


class Library:
    def __init__(self, books: tuple[str, ...]) -> None:
        self.books = list(books)


def stocked(books: tuple[str, ...] = ("Dune", "Emma")) -> Library:
    return Library(books)


def test_count(expected: int, library: Library) -> None:
    assert len(library.books) == expected, f"{len(library.books)} books"


two = case(test_count, expected=2, library=use(stocked))
two_again = case(test_count, expected=2, library=use(stocked))  # same text
two_sum = case(test_count, library=use(stocked), expected=1 + 1)  # same value, other text


def test_shout(fmt: Callable[[str], str], expected: str) -> None:
    assert fmt("a") == expected, "shouted"


up = case(test_shout, fmt=lambda s: s.upper(), expected="A")
up_again = case(test_shout, fmt=lambda s: s.upper(), expected="A")  # same text, two lambdas


def test_draw(top: int) -> None:
    n = random.randint(1, top)
    assert n <= 3, f"drew {n}"


draw = case(test_draw, top=6)
draw_again = case(test_draw, top=6)  # same text; the seed comes from the case's name
