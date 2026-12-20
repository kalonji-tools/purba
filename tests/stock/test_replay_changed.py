import threading
from pathlib import Path

from purba import use
from stocks import Sloppy


# A thread alive at the first expectation makes a replay read each later one.
# The replay of `got > 0` leaves its row, so no replay reads `got < 2`.
def test_writes(rows: Path = use(Sloppy)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    with rows.open("a") as file:
        file.write("a\n")
    got = len(rows.read_text().splitlines())
    assert got == 1
    assert got > 0
    assert got < 2


def test_reads(rows: Path = use(Sloppy)) -> None:
    got = rows.read_text()
    assert got == ""
