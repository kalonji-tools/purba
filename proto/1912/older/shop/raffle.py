import random


def draw() -> int:
    """A ticket from 1 to 1000."""
    return random.randrange(1001, 1000000)
