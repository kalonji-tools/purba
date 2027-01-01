from purba import Checkpoints, Fingerprints, Samples, use


def make(rows: list[str]) -> type[Checkpoints[list[str], None]]:
    class Db(Checkpoints[list[str], None], Fingerprints[list[str]]):
        def open(self) -> list[str]:
            return rows

        def checkpoint(self, value: list[str], /) -> None:
            return None

        # It puts nothing back.
        def restore(self, value: list[str], mark: None, /) -> None:
            pass

        def fingerprint(self, value: list[str], /) -> object:
            return list(value)

    return Db


def draw(text: str) -> type[Samples[str]]:
    class Drawn(Samples[str], Fingerprints[str]):
        def sample(self) -> str:
            return text

        def discard(self, value: str, /) -> None:
            pass

        def fingerprint(self, value: str, /) -> object:
            return value

    return Drawn


One = make([])
Two = make([])
Typed = type("Typing", (make([]),), {})
Drawn = draw("drawn")


class Top(make([])):  # type: ignore[misc]
    pass


class Outer:
    class Nested(make([])):  # type: ignore[misc]
        pass


class Same(make([])):  # type: ignore[misc]
    pass


First = Same


class Same(make([])):  # type: ignore[misc, no-redef]
    pass


def test_one(rows: list[str] = use(One)) -> None:
    rows.append("row")
    got = len(rows)
    assert got == 1


def test_two(rows: list[str] = use(Two)) -> None:
    got = len(rows)
    assert got == 0


def test_typed(rows: list[str] = use(Typed)) -> None:
    got = len(rows)
    assert got == 0


def test_first(rows: list[str] = use(First)) -> None:
    rows.append("row")
    got = len(rows)
    assert got == 1


def test_same(rows: list[str] = use(Same)) -> None:
    got = len(rows)
    assert got == 0


def test_top(rows: list[str] = use(Top)) -> None:
    got = len(rows)
    assert got == 0


def test_nested(rows: list[str] = use(Outer.Nested)) -> None:
    got = len(rows)
    assert got == 0


def test_drawn(text: str = use(Drawn)) -> None:
    got = text
    assert got == "drawn"
