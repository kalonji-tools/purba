from purba import case


def test_left(name: str) -> None:
    got = name.upper()
    assert name == got


left = case(test_left, name="ann")
