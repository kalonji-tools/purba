import threading

import keeps


def beside_a_busy_thread():
    stop = threading.Event()
    thread = threading.Thread(target=keeps.busy, args=(stop,))
    thread.start()
    return stop, thread


def test_race():
    stop, thread = beside_a_busy_thread()
    a = sum(range(20000))
    b = sum(range(20001))
    c = sum(range(20002))
    d = sum(range(20003))
    e = sum(range(20004))
    f = sum(range(20005))
    g = sum(range(20006))
    h = sum(range(20007))
    stop.set()
    thread.join()
    assert h > 0
