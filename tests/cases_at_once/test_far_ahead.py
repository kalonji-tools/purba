from own import log, started, until
from purba import case


# Each test after it runs while it does, though only two run at once.
def test_first() -> None:
    until(lambda: "last" in started())
    got = 1
    assert got == 1


def test_between(number: int) -> None:
    got = number + 1
    assert got > number


one = case(test_between, number=1)
two = case(test_between, number=2)
three = case(test_between, number=3)
four = case(test_between, number=4)
five = case(test_between, number=5)
six = case(test_between, number=6)
seven = case(test_between, number=7)
eight = case(test_between, number=8)
nine = case(test_between, number=9)
ten = case(test_between, number=10)


def test_last() -> None:
    log("+last")
    got = 1
    assert got == 1
