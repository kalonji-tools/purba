import random


def deal(count: int) -> list[str]:
    """A hand of that many cards, 1 to 13, low to high."""
    deck = [str(card) for card in range(1, 14)]
    random.shuffle(deck)
    return sorted(deck[:count])
