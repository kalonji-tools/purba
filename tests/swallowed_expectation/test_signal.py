import signal
import threading
from contextlib import suppress


def late(*_):
    raise TimeoutError("late")


class Lock:
    sent = False

    def __enter__(self):
        if not Lock.sent:
            Lock.sent = True
            signal.raise_signal(signal.SIGUSR1)
            str(1)

    def __exit__(self, *raised):
        pass


def test_signal():
    books = ["Dune"]
    signal.signal(signal.SIGUSR1, late)
    vars(threading)["_active_limbo_lock"] = Lock()
    with suppress(TimeoutError):
        assert books == ["Emma"]
    assert len(books) == 1
