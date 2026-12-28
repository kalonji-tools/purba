from shop.queue import first, served


def test_ann_is_first() -> None:
    who = first()
    assert who == "Ann"


def test_one_is_served_in_a_minute() -> None:
    count = served(1)
    assert count == 1


def test_none_is_served_at_once() -> None:
    count = served(0)
    assert count == 0
