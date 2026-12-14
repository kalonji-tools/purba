from purba import case


# Selection refuses a test that returns a value, so it refuses the test once,
# and not each of its cases.
def test_back(n: int, want: int) -> int:
    got = n
    assert got == want
    return got


one = case(test_back, n=1, want=1)
two = case(test_back, n=2, want=2)
