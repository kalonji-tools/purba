"""Reads the rows of a file."""

from collections.abc import Iterator


def rows(lines: list[str]) -> Iterator[str]:
    left = len(lines)
    try:
        for line in lines:
            left -= 1
            yield line.strip()
    finally:
        if left:
            raise ValueError(f"{left} rows were never read")


def header(lines: list[str]) -> str:
    return next(rows(lines))


def count(lines: list[str]) -> int:
    return len(list(rows(lines)))
