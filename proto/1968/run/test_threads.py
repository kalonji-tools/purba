import threading


def test_thread() -> None:
    worker = threading.Thread(target=breakpoint)
    worker.start()
    worker.join()
    assert 1 == 1
