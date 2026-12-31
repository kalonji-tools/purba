import atexit
import threading
import time


def test_leaves_a_thread() -> None:
    threading.Thread(target=time.sleep, args=(60,)).start()
    assert 1 == 1


def test_leaves_an_atexit_function() -> None:
    atexit.register(time.sleep, 60)
    assert 1 == 1


def test_ends() -> None:
    assert 1 == 1
