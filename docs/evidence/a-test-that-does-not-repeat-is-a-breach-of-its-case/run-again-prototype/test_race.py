import threading
import time
import uuid


class Counter:
    def __init__(self) -> None:
        self.value = 0

    def add(self) -> None:
        seen = self.value
        time.sleep(uuid.uuid4().int % 4 / 1000)
        self.value = seen + 1


def test_two_threads_add() -> None:
    counter = Counter()
    threading.Thread(target=threading.Event().wait, daemon=True).start()
    first = threading.Thread(target=counter.add)
    second = threading.Thread(target=counter.add)
    first.start()
    time.sleep(0.0015)
    second.start()
    first.join()
    second.join()
    assert counter.value > 0
    assert counter.value == 2
