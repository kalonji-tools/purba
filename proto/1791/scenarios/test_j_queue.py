import queue
import threading


def test_reads_what_a_thread_puts() -> None:
    box: queue.Queue[int] = queue.Queue(maxsize=1)

    def put() -> None:
        for n in (1, 2, 3):
            box.put(n)

    threading.Thread(target=put).start()
    assert box.get() == 1
    assert box.get() == 2
    assert box.get() == 3
