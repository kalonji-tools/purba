from purba import case


# purba: suppress[default-with-cases] this case shows the departure
def test_suppressed(n=1):
    assert n == 1


one = case(test_suppressed, n=1)
