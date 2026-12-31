import threading


def test_leaves_a_thread_that_never_ends() -> None:
    threading.Thread(target=threading.Event().wait).start()
    got = 1
    assert got == 1
