import threading

from library import import_for, keep_busy


def beside_a_busy_thread() -> tuple[threading.Event, threading.Thread]:
    stop = threading.Event()
    thread = threading.Thread(target=keep_busy, args=(stop,))
    thread.start()
    return stop, thread


def test_busy() -> None:
    stop, thread = beside_a_busy_thread()
    one = sum(range(20000))
    two = sum(range(20001))
    three = sum(range(20002))
    four = sum(range(20003))
    five = sum(range(20004))
    six = sum(range(20005))
    stop.set()
    thread.join()
    assert six > 0


def test_busy_imports() -> None:
    stop, thread = beside_a_busy_thread()
    got = import_for(0.3)
    stop.set()
    thread.join()
    assert got == 1
