from pathlib import Path

from purba import use
from stocks import Locked


# The restore raises, and the fingerprint after it differs.
def test_spill(rows: Path = use(Locked)) -> None:
    rows.write_text("a\n")
    got = rows.read_text()
    assert got == "a\n"


def test_next(rows: Path = use(Locked)) -> None:
    Path("../next").touch()
    got = rows.read_text()
    assert got == ""
