from purba import case


# purba: suppress[value-by-position] the table reads in the order of the inputs
def test_add(n: int, want: int) -> None:
    got = n + 1
    assert got == want


pos = case(test_add, 1, 2)
mixed = case(test_add, 2, want=3)
# A key that names the input that a value by position fills keeps its own value.
both = case(test_add, 5, n=1, want=2)
