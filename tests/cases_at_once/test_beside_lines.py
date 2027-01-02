import os
import random
import threading

from own import if_asked, log


# With WAITS set, it ends after each test below it ended.
def test_first() -> None:
    if_asked("WAITS", "last")
    got = 1
    assert got == 1


def test_raises() -> None:
    raise ValueError("of the test")


def test_thread_raises() -> None:
    def raises() -> None:
        raise ValueError("of the thread")

    thread = threading.Thread(target=raises)
    thread.start()
    thread.join()
    got = 1
    assert got == 1


def test_leaves_a_process() -> None:
    child = os.posix_spawnp("sleep", ["sleep", "60"], os.environ)
    assert child > 0


def test_random() -> None:
    got = random.random()
    assert got == 2


def test_random_too() -> None:
    got = random.random()
    assert got == 2


def test_last() -> None:
    log("+last")
    got = 1
    assert got == 1
