import os
from pathlib import Path

from runs import count


# Writes a file when something takes its `repr`.
class Price:
    cents = 1

    def __eq__(self, other: object) -> bool:
        return self.cents == other

    def __repr__(self) -> str:
        Path("../repr.txt").touch()
        return f"Price({self.cents})"


# A fork counts the first run, the case counts the second, and the first extra run
# counts the third.
def test_again() -> None:
    names = ["Emma"]
    assert len(names) == 1
    assert count("again") == 2


# A fork that reads an expectation alone runs the function, and a replay does not.
def test_holds() -> None:
    shelf = ["Emma"]
    os.register_at_fork(after_in_child=shelf.clear)
    assert len(shelf) < 2
    assert shelf == []


def test_raises() -> None:
    shelf = ["Emma"]
    os.register_at_fork(after_in_child=shelf.clear)
    assert len(shelf) < 2
    assert shelf[0] == "Emma"


def test_takes_no_repr() -> None:
    price = Price()
    os.register_at_fork(after_in_child=lambda: setattr(price, "cents", 2))
    assert price != 3
    assert price == 1
