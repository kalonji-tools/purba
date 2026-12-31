import threading


def work() -> None:
    raise OSError("disk full")


def test_passes() -> None:
    print("before the thread")
    thread = threading.Thread(target=work, name="worker")
    thread.start()
    thread.join()
    got = 1
    assert got == 1
