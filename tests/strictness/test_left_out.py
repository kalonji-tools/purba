from purba import case


def test_left_out(a, b):
    assert a == 1


few = case(test_left_out, a=1)
