# The thread that waits makes a replay read each later expectation.
import pdb
import threading


def count() -> int:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    pdb.set_trace()
    return 3


def test_replays() -> None:
    got = count()
    assert got == 3
    assert got != 4
    assert got < 5
