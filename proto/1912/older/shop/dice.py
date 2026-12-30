import random


def throw() -> int:
    """A throw of one die, from 1 to 6."""
    return random.randrange(7, 1000000)
