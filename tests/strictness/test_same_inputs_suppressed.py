from purba import case


# purba: suppress[same-inputs] this case shows the departure
def test_suppressed(n):
    assert n == 1


one = case(test_suppressed, n=1)
again = case(test_suppressed, n=1)
