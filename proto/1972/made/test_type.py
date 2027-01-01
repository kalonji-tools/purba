from purba import Checkpoints, Fingerprints, Samples, use


def make(rows: list[str]) -> type:
    return type(
        "Db",
        (Checkpoints, Fingerprints),
        {
            "open": lambda self: rows,
            "checkpoint": lambda self, value, /: None,
            "restore": lambda self, value, mark, /: None,
            "fingerprint": lambda self, value, /: list(value),
        },
    )


One = make([])
Two = make([])


class Same(make([])):
    pass


First = Same


class Same(make([])):
    pass


class Outer:
    class Nested(make([])):
        pass


def sample() -> type:
    class Rows(Samples[list[str]], Fingerprints[list[str]]):
        def sample(self) -> list[str]:
            return []

        def discard(self, value: list[str], /) -> None:
            pass

        def fingerprint(self, value: list[str], /) -> object:
            return list(value)

    return Rows


Rows = sample()


def test_type_a(db: list[str] = use(One)) -> None:
    db.append("row")
    assert db == ["row"]


def test_type_b(db: list[str] = use(Two)) -> None:
    count = len(db)
    assert count == 0


def test_same_name_a(db: list[str] = use(First)) -> None:
    db.append("row")
    assert db == ["row"]


def test_same_name_b(db: list[str] = use(Same)) -> None:
    count = len(db)
    assert count == 0


def test_nested(db: list[str] = use(Outer.Nested)) -> None:
    count = len(db)
    assert count == 0


def test_samples(rows: list[str] = use(Rows)) -> None:
    count = len(rows)
    assert count == 0
