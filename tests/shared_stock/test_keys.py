from purba import use
from test_faults import Right


class One:
    class Web(Right):
        def start(self) -> object:
            return "one"


class Two:
    class Web(Right):
        def start(self) -> object:
            return "two"


def test_one(value: object = use(One.Web)) -> None:
    got = value
    assert got == "one"


def test_two(value: object = use(Two.Web)) -> None:
    got = value
    assert got == "two"
