from purba import use
from test_x import make


class One(make([])):
    pass


class Two(make([])):
    pass


def test_a(db: list[str] = use(One)) -> None:
    db.append("row")
    assert db == ["row"]


def test_b(db: list[str] = use(Two)) -> None:
    count = len(db)
    assert count == 0
