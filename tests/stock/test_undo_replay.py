import threading
from pathlib import Path

from purba import use
from stocks import Blind, Held, Locked


# A thread alive at the first expectation would make a replay read the second
# one, but the undo of each case raises.
def test_locked(rows: Path = use(Locked)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = len(rows.read_text())
    assert got == 0
    assert got == 1


def test_held(held: str = use(Held)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = len(held)
    assert got == 4
    assert got == 5


def test_blind(rows: Path = use(Blind)) -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = len(rows.read_text())
    assert got == 0
    assert got == 1
