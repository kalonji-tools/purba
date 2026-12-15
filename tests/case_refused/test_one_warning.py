from purba import case


# purba: suppress[computed-expected] the lengths are what the reader checks
def test_add(n: int, want: int) -> None:
    got = n + 1
    assert got == want
    assert got - n == len("x")


first = case(test_add, n=1, want=len("ab"))
second = case(test_add, n=2, want=len("abc"))
