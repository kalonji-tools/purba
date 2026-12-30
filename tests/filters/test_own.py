import contextlib
import threading
import warnings

from library import warn_now, wrapped
from purba import Fingerprints, Samples, use, warns


def quietly() -> int:
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        return warn_now()


def quietly_by_a_stack() -> int:
    with contextlib.ExitStack() as stack:
        stack.enter_context(warnings.catch_warnings(action="ignore"))
        return warn_now()


def in_a_thread() -> int:
    thread = threading.Thread(target=quietly)
    thread.start()
    thread.join()
    return 1


class Undo(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return 1

    def discard(self, value: int, /) -> None:
        warnings.simplefilter("ignore")

    def fingerprint(self, value: int, /) -> object:
        return value


def test_act() -> None:
    warnings.simplefilter("ignore")
    got = warn_now()
    assert got == 1


def test_reset() -> None:
    warnings.resetwarnings()
    got = 1
    assert got == 1


def test_catch_with_a_filter() -> None:
    with warnings.catch_warnings(action="ignore"):
        got = warn_now()
    assert got == 1


def test_catch_with_no_filter() -> None:
    with warnings.catch_warnings(record=True) as seen:
        warn_now()
    assert len(seen) == 1


def test_helper() -> None:
    got = quietly()
    assert got == 1


def test_stack() -> None:
    got = quietly_by_a_stack()
    assert got == 1


def test_in_a_warns() -> None:
    with warns(UserWarning, match="now"):
        warn_now() + quietly()


def test_reading() -> None:
    assert quietly() == 1


def test_fixture(n: int = use(quietly)) -> None:
    got = n + 1
    assert got == 2


def test_undo(n: int = use(Undo)) -> None:
    got = n + 1
    assert got == 2


def test_thread() -> None:
    got = in_a_thread()
    assert got == 1


# purba: suppress[foreign-decorator] the library wraps the test
@wrapped
def test_wrapped() -> None:
    got = quietly()
    assert got == 1


def once() -> int:
    warnings.simplefilter("default")
    return 1


def quietly_and_raises() -> int:
    warnings.simplefilter("ignore")
    raise ValueError("no")


def test_first_of_two() -> None:
    got = quietly() + once()
    assert got == 2


def test_raises_too() -> None:
    got = quietly_and_raises()
    assert got == 1


def test_reading_raises_too() -> None:
    assert quietly_and_raises() == 1


def test_always_in_a_catch() -> None:
    with warnings.catch_warnings(record=True) as seen:
        warnings.simplefilter("always")
        warn_now()
    assert len(seen) == 1
