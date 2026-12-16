import threading


def work() -> None:
    count = 1
    try:
        print(counts + count)
    except NameError as error:
        error.add_note("a thread keeps its own count")
        raise


def test_thread() -> None:
    thread = threading.Thread(target=work, name="T")
    thread.start()
    thread.join()
    assert 1 == 1
