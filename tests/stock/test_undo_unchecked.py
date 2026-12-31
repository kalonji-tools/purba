from pathlib import Path

from purba import use
from stocks import Blind


# A case of another module that takes the stock that an earlier case left
# unchecked.
def test_other_module(rows: Path = use(Blind)) -> None:
    Path("../other").touch()
    got = rows.read_text()
    assert got == ""
