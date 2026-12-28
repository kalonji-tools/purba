import uuid


def draw() -> int:
    return uuid.uuid4().int % 2


def test_draw() -> None:
    first = 1
    assert first == 1
    assert draw() == 0
