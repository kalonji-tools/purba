"""Scratch probe for #1458: two traps for "the same inputs". Not committed."""

from __future__ import annotations

import numpy as np

from cases import case


def test_n(x: int) -> None:
    doubled = x * 2
    assert doubled != 0, "nonzero"


n = 1
first_n = case(test_n, x=n)
n = 2
second_n = case(test_n, x=n)  # same text, other value


def test_grid(grid: np.ndarray) -> None:
    total = int(grid.sum())
    assert total == 3, "sum"


grid = case(test_grid, grid=np.array([1, 2]))
grid_again = case(test_grid, grid=np.array([1, 2]))  # numpy: == gives an array
