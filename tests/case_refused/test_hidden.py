from purba import case


# purba: suppress[same-inputs] the copies wait until the default goes
def test_add(n: int, want: int = 2) -> None:
    got = n + 1
    assert got == want


one = case(test_add, n=1, want=2)
again = case(test_add, n=1, want=2)
