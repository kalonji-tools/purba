from purba import use


def connect() -> int:
    raise ConnectionError("no")


def db() -> int:
    return connect()


def test_join(n: int = use(db)) -> None:
    got = n
    assert got == 1
