from pathlib import Path

from pack.kept import Kept
from purba import use


def test_long(rows: Path = use(Kept)) -> None:
    rows.write_text("a")
    assert rows.read_text() == "a"
