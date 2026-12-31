import threading
from pathlib import Path

from purba import use
from stocks import Sloppy


# A thread alive at the first expectation makes a replay read each later one.
# The act raises only in the replay, where `restored` exists, before its
# expectation. So the replay returns, and its undo runs after the test.
def test_writes(rows: Path = use(Sloppy)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    with rows.open("a") as file:
        file.write("a\n")
    got = int(["1", "only in the replay"][Path("../restored").exists()])
    assert got == 1
    assert got > 0


def test_reads(rows: Path = use(Sloppy)) -> None:
    got = rows.read_text()
    assert got == ""
