import threading
from pathlib import Path

from purba import use
from stocks import Web, add

# purba cannot fork past this thread. So the process of each test loads the module itself.
threading.Thread(target=threading.Event().wait, daemon=True).start()


def test_quiet(rows: Path = use(Web)) -> None:
    got = rows.read_text()
    assert got == ""


def test_adds(rows: Path = use(Web)) -> None:
    add(rows)
    got = rows.read_text()
    assert got == "x"


def test_reads(rows: Path = use(Web)) -> None:
    got = rows.read_text()
    assert got == ""
