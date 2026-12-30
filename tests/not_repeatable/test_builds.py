from purba import use
from runs import replayed
from tills import Fourth, Third


def test_third(money: int = use(Third)) -> None:
    seen = [money]
    replayed()
    assert seen.pop() == 0
    assert len(seen) == 0


def test_fourth(money: int = use(Fourth)) -> None:
    seen = [money]
    replayed()
    assert seen.pop() == 0
    assert len(seen) == 0
