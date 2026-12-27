import importlib
import importlib.util
import warnings

from app import warn_now
from purba import Fingerprints, Samples, use
from quietly import filters_then_warns

IGNORE = ("ignore", None, Warning, None, 0)


def edit_in_a_with():
    with warnings.catch_warnings():
        warnings.filters.insert(0, IGNORE)
        return warn_now()


def reload_then_warn():
    import hides

    return importlib.reload(hides).noisy()


def exec_then_warn():
    spec = importlib.util.find_spec("hides")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.noisy()


def edited() -> int:
    warnings.filters.insert(0, IGNORE)
    return warn_now()


class Undo(Samples[int], Fingerprints[int]):
    def sample(self) -> int:
        return 1

    def discard(self, value: int, /) -> None:
        warnings.filters.insert(0, IGNORE)
        warn_now()

    def fingerprint(self, value: int, /) -> object:
        return value


def test_own_edit_in_a_with_in_the_act() -> None:
    got = edit_in_a_with()
    assert got == 1


def test_own_edit_in_a_with_in_a_reading() -> None:
    assert edit_in_a_with() == 1


def test_own_edit_in_a_fixture(n: int = use(edited)) -> None:
    got = n + 1
    assert got == 2


def test_own_edit_in_the_undo(n: int = use(Undo)) -> None:
    got = n + 1
    assert got == 2


def test_reload_then_warn() -> None:
    got = reload_then_warn()
    assert got == 1


def test_reload_one_line_before() -> None:
    import hides

    again = importlib.reload(hides)
    got = again.noisy()
    assert got == 1


def test_exec_module_then_warn() -> None:
    got = exec_then_warn()
    assert got == 1


def test_library_filters_then_warns_in_the_act() -> None:
    got = filters_then_warns()
    assert got == 1


def test_library_filters_then_warns_in_a_reading() -> None:
    assert filters_then_warns() == 1
