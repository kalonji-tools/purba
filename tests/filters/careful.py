"""A library that looks after the warning filters by itself."""

import signal
import sys
import threading
import types
import warnings
from collections.abc import Callable, Iterator
from contextlib import suppress

import library


def turn_off_and_back() -> int:
    warnings.simplefilter("ignore")
    warnings.filters.pop(0)
    return 1


def load_warnings_anew() -> int:
    kept = sys.modules.pop("warnings")
    __import__("warnings")
    sys.modules["warnings"] = kept
    return 1


class Pattern:
    """A pattern that imports a module as Python deletes it."""

    def match(self, _text: str) -> None:
        return None

    def __del__(self) -> None:
        library.import_once()


def edit_in_a_catch() -> int:
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        aware = sys.version_info >= (3, 14)
        filters = warnings._get_filters() if aware else warnings.filters
        filters.insert(0, ("ignore", Pattern(), Warning, None, 0))
    return 1


# Counts down to the lookup of the filters that calls `strike`.
left: Iterator[int] = iter(())


def strike() -> None:
    signal.raise_signal(signal.SIGUSR1)


class Struck(types.ModuleType):
    def __getattribute__(self, name: str) -> object:
        if name in {"filters", "_get_filters"} and next(left, None) == 0:
            strike()
        return super().__getattribute__(name)


def strike_at(look: int, act: Callable[[], object]) -> None:
    global left
    warnings.__class__ = Struck
    left = iter(range(look, -1, -1))
    act()
    left = iter(())


def late(_number: int, _frame: object) -> None:
    raise TimeoutError


def turn_off_or_time_out() -> None:
    with suppress(TimeoutError):
        warnings.simplefilter("ignore")


def turn_off_struck_at(look: int) -> int:
    signal.signal(signal.SIGUSR1, late)
    strike_at(look, turn_off_or_time_out)
    return 1


def import_elsewhere() -> None:
    thread = threading.Thread(target=library.import_once)
    thread.start()
    thread.join()


def import_plainly() -> None:
    sys.modules.pop("made", None)
    __import__("made")


def left_by_an_import_elsewhere_at(look: int) -> int:
    """How many filters stay when another thread imports a library at `look`."""
    global strike
    strike = import_elsewhere
    before = len(warnings.filters)
    strike_at(look, import_plainly)
    return len(warnings.filters) - before
