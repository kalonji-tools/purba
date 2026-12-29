from pathlib import Path

from kept import Unread, forget
from purba import use


def test_forgets(rows: Path = use(Unread)) -> None:
    rows.write_text("a")
    assert forget() == "kept"


def test_later(rows: Path = use(Unread)) -> None:
    got = rows.read_text()
    assert got == ""
