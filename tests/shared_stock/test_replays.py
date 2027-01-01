import threading
from pathlib import Path

from purba import use
from stocks import Web, add, log


# Its thread would make purba run it again for its second expectation.
def test_adds(rows: Path = use(Web)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    log("test_adds")
    add(rows)
    got = rows.read_text()
    assert got == "x"
    assert len(got) == 1


# Its thread makes purba run it again for its second expectation, and that run alone adds
# the row. Its third expectation would need one more run.
def test_replay_adds(rows: Path = use(Web)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    log("test_replay_adds")
    got = rows.read_text()
    assert got == ""
    assert len(got) + add_later(rows) == 0
    assert got.strip() == ""


def add_later(rows: Path) -> int:
    """Adds a row in each run but the first."""
    ran = Path("../ran")
    if ran.exists():
        add(rows)
    ran.touch()
    return 0


def test_reads(rows: Path = use(Web)) -> None:
    got = rows.read_text()
    assert got == ""


def add_once(rows: Path) -> str:
    """Adds a row where there is none, so each reading of it gives the same."""
    if rows.read_text() == "":
        add(rows)
    return rows.read_text()


def test_reading_adds(rows: Path = use(Web)) -> None:
    assert add_once(rows) == "x"
