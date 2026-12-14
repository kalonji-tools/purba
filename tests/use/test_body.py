from purba import use


def db() -> int:
    return 1


def test_body() -> None:
    marker = use(db)
    assert not isinstance(marker, int)
