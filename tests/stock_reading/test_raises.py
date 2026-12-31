from purba import Fingerprints, Samples, use
from stocks import Late, drop


def test_before(rows: dict[str, int] = use(Late)) -> None:
    drop(rows)
    assert len(rows) == 0


def test_after(rows: dict[str, int] = use(Late)) -> None:
    rows["sold"] = 2
    assert drop(rows) == "dropped"


def test_after_the_second(rows: dict[str, int] = use(Late)) -> None:
    rows["sold"] = 2
    assert len(rows) == 2
    assert drop(rows) == "dropped"


def test_after_one_that_does_not_hold(rows: dict[str, int] = use(Late)) -> None:
    rows["sold"] = 2
    assert drop(rows) == "kept"


async def later() -> int:
    return 1


class Lazy(Samples[list[int]], Fingerprints[list[int]]):
    def sample(self) -> list[int]:
        return []

    def discard(self, value: list[int], /) -> None:
        pass

    def fingerprint(self, value: list[int], /) -> object:
        return later()


def test_a_coroutine(rows: list[int] = use(Lazy)) -> None:
    rows.append(1)
    assert rows == [1]


# A fingerprint whose `!=` raises.
class Array:
    def __ne__(self, other: object) -> bool:
        raise ValueError("which item?")

    def __repr__(self) -> str:
        return "Array()"


class Arrays(Lazy):
    def fingerprint(self, value: list[int], /) -> object:
        return Array()


def test_a_compare_that_raises(rows: list[int] = use(Arrays)) -> None:
    rows.append(1)
    assert rows == [1]


class Noted(Lazy):
    def fingerprint(self, value: list[int], /) -> object:
        err = ValueError("no table")
        err.add_note("connect first")
        raise err


def test_a_note(rows: list[int] = use(Noted)) -> None:
    rows.append(1)
    assert rows == [1]


# No signal caused it, so it is a raise of the fingerprint.
class Breaks(Lazy):
    def fingerprint(self, value: list[int], /) -> object:
        raise KeyboardInterrupt


def test_an_interrupt(rows: list[int] = use(Breaks)) -> None:
    rows.append(1)
    assert rows == [1]


# No signal caused this one either.
class Ends(Array):
    def __ne__(self, other: object) -> bool:
        raise SystemExit(3)

    def __repr__(self) -> str:
        return "Ends()"


class Exits(Lazy):
    def fingerprint(self, value: list[int], /) -> object:
        return Ends()


def test_a_compare_that_exits(rows: list[int] = use(Exits)) -> None:
    rows.append(1)
    assert rows == [1]
