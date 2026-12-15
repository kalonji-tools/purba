from purba import case


# purba: suppress[value-by-position] this case shows the departure
def test_suppressed(n):
    assert n == 1


one = case(test_suppressed, 1)
