# The thread that waits makes a replay read each later expectation.
import pdb
import threading


def count() -> int:
    pdb.set_trace()
    return 3


def test_alone() -> None:
    got = 3
    assert got == 3
    assert count() == 3
    assert count() == 3


def test_replays() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    mine = pdb.Pdb()
    mine.set_trace()
    got = count()
    assert got == 3
    assert got != 4
    assert got < 5
