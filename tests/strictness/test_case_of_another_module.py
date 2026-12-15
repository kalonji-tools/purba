import test_generator
from purba import case


def test_here():
    total = 1 + 1
    assert total == 2


again = case(test_generator.test_generator)
