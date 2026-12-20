from purba import case


# purba: suppress[value-by-position] this case shows the departure
def test_suppressed(n):
    got = n
    assert got == 1


one = case(test_suppressed, 1)
