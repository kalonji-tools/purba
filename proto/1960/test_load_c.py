"""A module whose load never leaves C code."""

import itertools

TOTAL = sum(itertools.repeat(1, 10**13))


def test_never_runs() -> None:
    got = TOTAL
    assert got == 1
