from purba import Checkpoints, Fingerprints, use


def make(rows: list[str]) -> type:
    class Db(Checkpoints[list[str], None], Fingerprints[list[str]]):
        def open(self) -> list[str]:
            return rows

        def checkpoint(self, value: list[str], /) -> None:
            return None

        def restore(self, value: list[str], mark: None, /) -> None:
            pass

        def fingerprint(self, value: list[str], /) -> object:
            return list(value)

    return Db


One = make([])
Two = make([])


def test_a(db: list[str] = use(One)) -> None:
    db.append("row")
    assert db == ["row"]


def test_b(db: list[str] = use(Two)) -> None:
    count = len(db)
    assert count == 0
