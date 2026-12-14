from purba import case


# purba: known_failure[the adder is off by one]
def test_add(n: int, want: int) -> None:
    got = n + 2
    assert got == want


off = case(test_add, n=1, want=2)
held = case(test_add, n=1, want=3)


# purba: suppress[assert-before-expectation] the act checks its own input first
def test_act(n: int, want: int) -> None:
    data = n
    assert data == n
    got = data + 1
    assert got == want


small = case(test_act, n=1, want=2)
big = case(test_act, n=5, want=6)
