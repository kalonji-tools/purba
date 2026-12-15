from purba import case


# purba: suppress[same-inputs] each copy runs on its own
def test_add(n: int, want: int) -> None:
    got = n + 1
    assert got == want


first = case(test_add, n=1, want=2)
again = case(test_add, n=1, want=2)
third = case(test_add, n=1, want=2)
