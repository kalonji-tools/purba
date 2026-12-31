"""A thread of the load writes while each case runs."""

import threading
import time


def ticks() -> None:
    while True:
        time.sleep(0.1)
        print("a thread of the load", flush=True)


threading.Thread(target=ticks, daemon=True).start()


def test_fails() -> None:
    print("of the case")
    time.sleep(0.25)
    got = 1
    assert got == 2
