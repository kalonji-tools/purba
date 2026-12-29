from pathlib import Path

from kept import Named
from purba import use


# ../test_base.py holds a class of this name, on the same base, with rows of
# its own.
class Rows(Named):
    rows = "same.txt"


def test_leaves(rows: Path = use(Rows)) -> None:
    rows.write_text("a")
    assert rows.read_text() == "a"
