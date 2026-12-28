from shop.raffle import winners


def test_there_are_three_winners() -> None:
    count = len(winners(3))
    assert count == 3


def test_nobody_wins_twice() -> None:
    names = winners(5)
    twice = [name for name in names if names.count(name) > 1]
    assert twice == []
