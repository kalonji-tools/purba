import contextlib
import warnings

from app import turn_off, warn_now
from narrow import hide_one_message
from purba import Fingerprints, Samples, use

IGNORE = ("ignore", None, Warning, None, 0)


def after_a_library_call() -> int:
    turn_off()
    return warn_now()


def warns_alone() -> int:
    return warn_now()


class QuietUndo(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return 1

    def discard(self, value: int, /) -> None:
        turn_off()
        warn_now()

    def fingerprint(self, value: int, /) -> object:
        return value


class LoudUndo(QuietUndo):
    def discard(self, value: int, /) -> None:
        warn_now()


def edits_and_takes_back() -> int:
    warnings.filters.insert(0, IGNORE)
    got = warn_now()
    warnings.filters.pop(0)
    return got


def warns_after_a_narrow_filter() -> int:
    hide_one_message()
    return warn_now()


def edits_after_a_narrow_filter() -> int:
    hide_one_message()
    warnings.filters.insert(0, IGNORE)
    return warn_now()


def enters_through_contextlib() -> int:
    with contextlib.ExitStack() as stack:
        stack.enter_context(warnings.catch_warnings(action="ignore"))
        return warn_now()


def test_fixture_after_a_library_call(n: int = use(after_a_library_call)) -> None:
    got = n + 1
    assert got == 2


def test_fixture_warns_alone(n: int = use(warns_alone)) -> None:
    got = n + 1
    assert got == 2


def test_undo_after_a_library_call(n: int = use(QuietUndo)) -> None:
    got = n + 1
    assert got == 2


def test_undo_warns_alone(n: int = use(LoudUndo)) -> None:
    got = n + 1
    assert got == 2


def test_import_of_a_module_that_warns_after_a_quiet_one() -> None:
    import warns_after_a_quiet_import

    got = warns_after_a_quiet_import.GOT
    assert got == 1


def test_import_of_a_module_that_warns() -> None:
    import warns_as_it_loads

    got = warns_as_it_loads.GOT
    assert got == 1


def test_own_edit_that_the_statement_takes_back() -> None:
    got = edits_and_takes_back()
    assert got == 1


def test_own_edit_after_a_narrow_filter() -> None:
    got = edits_after_a_narrow_filter()
    assert got == 1


def test_a_narrow_filter_alone() -> None:
    got = warns_after_a_narrow_filter()
    assert got == 1


def test_catch_warnings_that_contextlib_enters() -> None:
    got = enters_through_contextlib()
    assert got == 1
