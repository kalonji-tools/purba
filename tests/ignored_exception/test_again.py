import atexit
import threading


class Shelf:
    def __del__(self) -> None:
        raise RuntimeError("left open")


def count() -> int:
    Shelf()
    return 3


def save() -> None:
    raise LookupError("no file")


def test_reads_alone() -> None:
    got = 3
    assert got == 3
    assert count() == 3


# The thread that waits makes a replay read the later expectation.
def test_replays() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    atexit.register(save)
    got = count()
    assert got == 3
    assert got != 4
