import threading

from daemons import seen


# The thread makes a replay read the second expectation.
def test_waits() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = [seen()]
    assert got == [False]
    assert sum(got) == 0
