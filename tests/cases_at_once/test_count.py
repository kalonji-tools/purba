import os

from own import runs, started


# Goes on once as many cases started as the variable MEET says.
def counts(name: str) -> str:
    return runs(name, lambda: len(started()) >= int(os.environ["MEET"]))


def test_one() -> None:
    assert counts("one") == "one"


def test_two() -> None:
    assert counts("two") == "two"


def test_three() -> None:
    assert counts("three") == "three"


def test_four() -> None:
    assert counts("four") == "four"
