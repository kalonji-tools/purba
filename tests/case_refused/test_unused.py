from purba import case


# purba: suppress[same-inputs] no case gives the inputs of another
def test_add(n: int, want: int) -> None:
    got = n + 1
    assert got == want


one = case(test_add, n=1, want=2)
two = case(test_add, n=2, want=3)


# purba: suppress[value-by-position] each case gives its values by key
def test_sub(n: int, want: int) -> None:
    got = n - 1
    assert got == want


low = case(test_sub, n=1, want=0)


# purba: suppress[default-with-cases] the test keeps no default
def test_mul(n: int, want: int) -> None:
    got = n * 2
    assert got == want


double = case(test_mul, n=1, want=2)
