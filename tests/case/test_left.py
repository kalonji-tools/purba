from purba import case


def test_add(n: int, want: int, step: int = 1) -> None:
    got = n + step
    assert got == want


# The case leaves step out, so step takes its default.
one = case(test_add, n=1, want=2)
