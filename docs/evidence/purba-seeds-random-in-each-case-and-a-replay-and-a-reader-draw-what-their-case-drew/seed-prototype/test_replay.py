import random
import threading


# A thread alive at the first expectation makes a replay read the second one.
def test_replayed() -> None:
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    got = random.randrange(10**6) % 2
    assert got != -1
    assert got == 0
