import test_generator
from purba import case


# purba: suppress[case-of-another-module] this case shows the departure
def test_suppressed():
    total = 1 + 1
    assert total == 2


again = case(test_generator.test_generator)
