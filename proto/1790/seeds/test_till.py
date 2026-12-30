from purba import use

from shop.till import Till
from stocks import TillFile


def test_a_till_closes(till: Till = use(TillFile)) -> None:
    till.add(5)
    till.close()

    assert till.state() == "closed"
