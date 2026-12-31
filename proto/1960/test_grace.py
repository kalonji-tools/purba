"""A case whose undo runs in the grace, then a case that runs nothing."""

import time
from pathlib import Path

from own import LateRows
from purba import use


def test_undoes_late(rows: Path = use(LateRows)) -> None:
    with rows.open("a") as file:
        file.write("left by test_undoes_late\n")
    time.sleep(300)
    assert rows.read_text() == "never"


def test_ends_after_it() -> None:
    got = 1
    assert got == 1
