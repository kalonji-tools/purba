from purba import case


# purba: suppress[default-with-cases] most cases add one
def test_add(n: int, want: int, step: int = 1) -> None:
    got = n + step
    assert got == want


full = case(test_add, n=1, want=3, step=2)
# The case leaves step out, so step takes its default.
one = case(test_add, n=1, want=2)


# purba: suppress[default-with-cases] the default shows the usual factor
def test_mul(n: int, want: int, k: int = 2) -> None:
    got = n * k
    assert got == want


double = case(test_mul, n=1, want=2, k=2)
triple = case(test_mul, n=1, want=3, k=3)
