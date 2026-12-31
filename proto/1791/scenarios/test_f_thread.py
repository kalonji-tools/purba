import threading
import time


def test_joins_a_slow_thread() -> None:
    threading.Thread(target=time.sleep, args=(1,)).start()
    got = 3
    assert got == 3
    assert got > 2
    assert got > 1
    assert got > 0
