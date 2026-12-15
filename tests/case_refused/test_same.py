from purba import case


def test_add(n: int, want: int) -> None:
    got = n + 1
    assert got == want


first = case(test_add, n=1, want=2)
again = case(test_add, want=2, n=1)
spaced = case(
    test_add,
    n=1,  # the text of first, on lines of its own
    want=2,
)
other = case(test_add, n=1 + 1, want=3)
pos = case(test_add, 1, want=2)
# Another syntax tree of the value of other, so both run.
two = case(test_add, n=2, want=3)
