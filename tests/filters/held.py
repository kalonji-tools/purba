"""An import that a thread holds open, from `begin` until `ends` is set."""

import threading

began = threading.Event()
ends = threading.Event()


def begin() -> threading.Thread:
    thread = threading.Thread(target=__import__, args=("slow",))
    thread.start()
    if not began.wait(30):
        raise TimeoutError("the import never began")
    return thread
