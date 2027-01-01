from pathlib import Path

from purba import case, use
from stocks import Web, add


def first_row(rows: Path = use(Web)) -> str:
    return rows.read_text()[:1]


def test_through_a_fixture(row: str = use(first_row)) -> None:
    got = row
    assert got == ""


def test_given(rows: Path) -> None:
    add(rows)
    got = rows.read_text()
    assert got == "x"


picked = case(test_given, rows=use(Web))
