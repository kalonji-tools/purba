"""A library that changes the warning filters as a test calls it."""

import functools
import sys
import threading
import time
import warnings
from collections.abc import Callable, Iterator
from contextlib import contextmanager, suppress


def warn_now() -> int:
    warnings.warn("now", UserWarning, stacklevel=2)
    return 1


def turn_off() -> int:
    warnings.simplefilter("ignore")
    return 1


def turn_off_and_raise() -> int:
    warnings.simplefilter("ignore")
    raise ValueError("no")


def show_once() -> int:
    warnings.simplefilter("default")
    return 1


def reset() -> int:
    warnings.resetwarnings()
    return 1


def turn_into_raises() -> int:
    warnings.simplefilter("error")
    return 1


def edit() -> int:
    warnings.filters.insert(0, ("ignore", None, Warning, None, 0))
    return 1


@contextmanager
def quiet() -> Iterator[int]:
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        yield 1


@contextmanager
def turns_off_as_it_ends() -> Iterator[int]:
    yield 1
    warnings.simplefilter("ignore")


@contextmanager
def edits_as_it_begins() -> Iterator[int]:
    edit()
    yield 1


def keep_busy(stop: threading.Event) -> None:
    while not stop.is_set():
        warnings.filterwarnings("ignore", message="busy")
        warnings.simplefilter("always")


def import_once() -> int:
    sys.modules.pop("quiet_all", None)
    return __import__("quiet_all").VALUE


def import_for(seconds: float) -> int:
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        import_once()
    return 1


def fail_to_load() -> int:
    with suppress(ImportError):
        import fails
    return 1


def import_quietly() -> int:
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        import hides

        return hides.noisy()


def wrapped(test: Callable[[], None]) -> Callable[[], None]:
    @functools.wraps(test)
    def run() -> None:
        test()

    return run
