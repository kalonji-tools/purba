import threading
from pathlib import Path

from purba import use
from stocks import Leaky


# A thread alive at the first expectation would make a replay read the second
# one, but the case leaves its stock changed.
def test_leaks(rows: Path = use(Leaky)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    rows.write_text("a\n")
    got = len(rows.read_text())
    assert got == 2
    assert got == 3
