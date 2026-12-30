import threading

from daemons import start, stop

# Each test loads this module in its own process, since the load leaves a thread.
threading.Thread(target=threading.Event().wait, daemon=True).start()


def test_stops() -> None:
    stopped = stop(start())
    assert stopped is True
