from purba import case, use

TWO = 2


def two() -> int:
    return 2


def test_add(n: int, want: int) -> None:
    got = n + 1
    assert got == want


summed = case(test_add, n=1, want=1 + 1)
counted = case(test_add, n=1, want=len("ab"))
named = case(test_add, n=1, want=TWO)
built = case(test_add, n=1, want=use(two))


# purba: suppress[default-with-cases] the default shows the usual want
def test_sub(n: int, want: int = use(two)) -> None:
    got = n + 1
    assert got == want


left = case(test_sub, n=1)


# purba: suppress[computed-expected] the length is what the reader checks
def test_len(n: int, want: int) -> None:
    got = n + 1
    assert got == want


length = case(test_len, n=1, want=len("ab"))
mixed = case(test_add, 2, want=len("abc"))
