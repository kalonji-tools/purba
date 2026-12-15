from pathlib import Path

from purba import use
from stocks import Locked, Server


def test_stuck(url: str = use(Server), rows: Path = use(Locked)) -> None:
    got = rows.read_text()
    assert got == ""


# The fingerprint after the restore that raised does not differ, so no case is
# blocked.
def test_after(rows: Path = use(Locked)) -> None:
    got = rows.read_text()
    assert got == ""
