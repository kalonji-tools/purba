"""Two imports on two threads: `second` begins in `first`, and ends after it."""

import importlib
import threading
import warnings

first_began = threading.Event()
second_began = threading.Event()
first_ended = threading.Event()


def meet(event: threading.Event) -> None:
    if not event.wait(30):
        raise TimeoutError("the other import never came")


def load_first() -> None:
    importlib.import_module("first")
    first_ended.set()


def load_second() -> None:
    meet(first_began)
    importlib.import_module("second")


def filters_left_by_both() -> int:
    threads = [threading.Thread(target=load) for load in (load_first, load_second)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    return sum("hidden by a thread" in str(held[1]) for held in warnings.filters)
