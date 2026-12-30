from pathlib import Path

from purba import use
from runs import count, replayed
from tills import Sloppy


def test_writes(rows: Path = use(Sloppy)) -> None:
    replayed()
    rows.write_text("a\n")
    seen = [1]
    assert seen.pop() == 1
    assert len(seen) == 0


def test_leaves(rows: Path = use(Sloppy)) -> None:
    runs = count("leaves")
    replayed()
    rows.write_text("a\n")
    assert runs > 0
    assert runs == 1
