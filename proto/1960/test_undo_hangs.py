"""An undo that never ends, then a case of the same stock."""

from pathlib import Path

from own import SlowRows
from purba import use


def test_undo_hangs(rows: Path = use(SlowRows)) -> None:
    got = rows.read_text()
    assert got == ""


def test_takes_the_rows(rows: Path = use(SlowRows)) -> None:
    got = rows.read_text()
    assert got == ""
