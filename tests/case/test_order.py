from purba import case


def test_a(n: int, want: int) -> None:
    got = n + 1
    assert got == want


def test_b() -> None:
    got = 1 + 1
    assert got == 2


# The cases of test_a sit below test_b, and run in the place of test_a.
one = case(test_a, n=1, want=2)
two = case(test_a, n=2, want=3)
