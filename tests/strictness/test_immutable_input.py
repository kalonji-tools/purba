from purba import case


def test_refused(name, expect):
    assert name.lower() == expect


ann = case(test_refused, name="Ann", expect="ann")
