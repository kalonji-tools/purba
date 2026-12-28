from itertools import pairwise

from shop.deal import deal


def test_hand_has_five_cards() -> None:
    size = len(deal(5))
    assert size == 5


def test_hand_goes_from_low_to_high() -> None:
    drops = [(a, b) for a, b in pairwise(deal(3)) if int(a) > int(b)]
    assert drops == []
