# The thread that waits makes a replay read each later expectation.
import pdb
import threading

of_the_load = pdb.Pdb()


def count() -> int:
    of_the_load.set_trace()
    return 3


def test_alone() -> None:
    got = count()
    assert got == 3
    assert count() == 3


def test_replays() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = count()
    assert got == 3
    assert got != 4
