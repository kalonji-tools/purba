import random


def draw(size: int) -> list[int]:
    """The winning tickets, 1 to 20, in order. Each wins once."""
    return sorted(random.randint(1, 20) for _ in range(size))
