from pathlib import Path

from own import LateRows, Rows, StuckRows
from purba import use


def test_undoes_late(rows: Path = use(LateRows)) -> None:
    rows.write_text("left by test_undoes_late")
    assert rows.read_text() == "left by test_undoes_late"


# purba undoes the last stock first, so the undo of `Rows` ends.
def test_undo_hangs(stuck: Path = use(StuckRows), rows: Path = use(Rows)) -> None:
    assert [stuck.read_text(), rows.read_text()] == ["", ""]


def test_takes_the_stuck_rows(rows: Path = use(StuckRows)) -> None:
    assert rows.read_text() == ""


def test_takes_the_rows(rows: Path = use(Rows)) -> None:
    assert rows.read_text() == ""
