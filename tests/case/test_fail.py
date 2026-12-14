from purba import case


def test_add(a: int, want: int) -> None:
    got = a + 1
    assert got == want


right = case(test_add, a=1, want=2)
wrong = case(test_add, a=1, want=3)
