import sys
from pathlib import Path

from purba import use

# tests/stock.bats makes `linked`, a symbolic link to `pack`.
sys.path.insert(0, str(Path(__file__).parent / "pack" / ".." / "linked"))
from kept import Kept


def test_dotted(rows: Path = use(Kept)) -> None:
    rows.write_text("a")
    assert rows.read_text() == "a"
