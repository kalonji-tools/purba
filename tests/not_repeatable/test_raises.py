from runs import count, replayed
from till import close_till, open_till


def test_opens() -> None:
    money = open_till()
    replayed()
    assert money < 1
    assert money == 0


def test_closes() -> None:
    money = close_till()
    replayed()
    assert money < 1
    assert money == 5


# The reading itself raises, in the test's own code.
def test_own() -> None:
    names = ["Emma"][count("own") - 1 :]
    replayed()
    assert len(names) < 2
    assert names[0] == "Emma"
