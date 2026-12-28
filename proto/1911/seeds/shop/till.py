import random


def discount(price: int) -> int:
    """The price less a random discount of 0 to 9."""
    return price - random.randrange(10)
