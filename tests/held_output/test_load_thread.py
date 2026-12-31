import threading


def work() -> None:
    raise OSError("disk full")


print("before the thread")
thread = threading.Thread(target=work, name="loader")
thread.start()
thread.join()


def test_one() -> None:
    got = 1
    assert got == 1
