from purba import use
from stocks import Held, Server


def test_held(url: str = use(Server), held: str = use(Held)) -> None:
    got = held
    assert got == "held"


# A discard that raised blocks no later case.
def test_again(held: str = use(Held)) -> None:
    got = held
    assert got == "held"
