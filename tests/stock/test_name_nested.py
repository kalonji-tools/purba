from pathlib import Path

from kept import Named
from purba import use


class One:
    class Rows(Named):
        rows = "one.txt"


class Two:
    class Rows(Named):
        rows = "two.txt"


def test_leaves(rows: Path = use(One.Rows)) -> None:
    rows.write_text("a")
    assert rows.read_text() == "a"


def test_other(rows: Path = use(Two.Rows)) -> None:
    got = rows.read_text()
    assert got == ""
