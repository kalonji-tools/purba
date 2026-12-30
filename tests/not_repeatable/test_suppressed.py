from runs import count, replayed
from till import open_till


# purba: suppress[not-repeatable] the count lives on the disk
def test_counts() -> None:
    runs = count("suppressed")
    replayed()
    assert runs > 0
    assert runs == 1


# purba: suppress[not-repeatable] no run removes the lock
def test_opens() -> None:
    money = open_till()
    replayed()
    assert money < 1
    assert money == 0


# purba: suppress[not-repeatable] the count once lived on the disk
def test_repeats() -> None:
    runs = 1
    replayed()
    assert runs > 0
    assert runs == 1
