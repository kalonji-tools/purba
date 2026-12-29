from pathlib import Path

from kept import Named
from purba import use


# No module `one` or `two` exists, so purba finds no file for either class.
class Bare(Named):
    __module__ = "one"
    rows = "one.txt"


One = Bare


class Bare(Named):
    __module__ = "two"
    rows = "two.txt"


def test_leaves(rows: Path = use(One)) -> None:
    rows.write_text("a")
    assert rows.read_text() == "a"


def test_later(rows: Path = use(One)) -> None:
    got = rows.read_text()
    assert got == ""


def test_other(rows: Path = use(Bare)) -> None:
    got = rows.read_text()
    assert got == ""
