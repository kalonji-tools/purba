from pathlib import Path

from kept import Kept, forget
from purba import use


# purba builds `name` first, so the module is gone before `Kept.open`.
def test_forgets(name: str = use(forget), rows: Path = use(Kept)) -> None:
    rows.write_text(name)
    assert rows.read_text() == "kept"


def test_later(rows: Path = use(Kept)) -> None:
    got = rows.read_text()
    assert got == ""
