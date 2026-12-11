"""The home of a test, a fixture and a stage, which test_away.py takes."""

from __future__ import annotations

from cases import case, use


def tally(start: int = 0) -> list[int]:
    return [start]


def holder(inner: list[int] = use(tally)) -> list[int]:
    return inner


def test_count(n: int, box: list[int]) -> list[int]:
    box.append(n)
    assert box == [0, n]
    return box


one = case(test_count, n=1, box=use(tally))
