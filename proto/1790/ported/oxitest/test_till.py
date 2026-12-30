from conftest import till
from oxitest import Fixture

from shop.till import Till


def test_a_till_closes(till: Fixture[Till]) -> None:
    till.add(5)
    till.close()

    assert till.state() == "closed"
