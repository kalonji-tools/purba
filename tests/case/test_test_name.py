from purba import case


def test_join(name: str, want: str) -> None:
    got = name.upper()
    assert got == want


test_big = case(test_join, name="big", want="BIG")
