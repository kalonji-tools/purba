import atexit
import warnings
from collections.abc import Callable

from debugger import end, monitor, trace
from purba import Fingerprints, Samples, case, raises, use, warns


class Lost(LookupError):
    def __str__(self) -> str:
        return "no book"


class Bent(UserWarning):
    def __str__(self) -> str:
        return "a bent page"


class Closed(LookupError):
    def __str__(self) -> str:
        end()
        return "closed"


class Shelf:
    def __init__(self) -> None:
        self.books = 3

    def __eq__(self, other: object) -> bool:
        return self.books == other

    __hash__ = None  # type: ignore[assignment]

    def __repr__(self) -> str:
        return "Shelf"

    def count(self) -> int:
        return self.books

    def drop(self) -> None:
        raise Lost

    def bend(self) -> None:
        warnings.warn(Bent(), stacklevel=2)

    def shut(self) -> None:
        raise Closed

    def close(self) -> None:
        self.books = 0


class Shelves(Samples[Shelf], Fingerprints[Shelf]):
    start: Callable[[], None]

    def sample(self) -> Shelf:
        shelf = Shelf()
        type(self).start()
        return shelf

    def discard(self, value: Shelf, /) -> None:
        value.books = 0

    def fingerprint(self, value: Shelf, /) -> object:
        return Count(value.books)


# purba compares two of them, and no debugger sees that.
class Count(int):
    def __ne__(self, other: object) -> bool:
        return int(self) != other


class Traced(Shelves):
    start = trace


class Monitored(Shelves):
    start = monitor


def test_holds(shelf: Shelf) -> None:
    atexit.register(shelf.close)
    got = shelf.count()
    assert got == 3
    assert shelf == 3
    assert shelf.count() < 50


def test_raises(shelf: Shelf) -> None:
    with raises(Lost, match="book") as caught:
        shelf.drop()
    assert caught.value.args == ()


def test_warns(shelf: Shelf) -> None:
    with warns(Bent, match="bent") as caught:
        shelf.bend()
    assert isinstance(caught.value, Bent)


def test_raised(shelf: Shelf) -> None:
    shelf.drop()
    assert shelf == 3


def test_fails(shelf: Shelf) -> None:
    assert shelf == 4


def test_ends(shelf: Shelf) -> None:
    got = shelf.count()
    end()
    assert got == 3


def test_ends_in_text(shelf: Shelf) -> None:
    with raises(Closed, match="closed"):
        shelf.shut()
    assert shelf.count() == 3


holds_traced = case(test_holds, shelf=use(Traced))
holds_monitored = case(test_holds, shelf=use(Monitored))
raises_traced = case(test_raises, shelf=use(Traced))
raises_monitored = case(test_raises, shelf=use(Monitored))
warns_traced = case(test_warns, shelf=use(Traced))
warns_monitored = case(test_warns, shelf=use(Monitored))
raised_traced = case(test_raised, shelf=use(Traced))
raised_monitored = case(test_raised, shelf=use(Monitored))
fails_traced = case(test_fails, shelf=use(Traced))
fails_monitored = case(test_fails, shelf=use(Monitored))
ends_traced = case(test_ends, shelf=use(Traced))
ends_monitored = case(test_ends, shelf=use(Monitored))
ends_in_text_traced = case(test_ends_in_text, shelf=use(Traced))
ends_in_text_monitored = case(test_ends_in_text, shelf=use(Monitored))
