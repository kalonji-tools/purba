from purba import case


# purba: suppress[immutable-input] this case shows the departure
def test_suppressed(name, expect):
    assert name.lower() == expect


ann = case(test_suppressed, name="Ann", expect="ann")
