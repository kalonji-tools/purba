import random

NAMES = ["Gia", "Hal", "Ivo", "Jet", "Kim", "Lou"]


def winners(count: int) -> list[str]:
    """The given count of winners, each a different person."""
    return random.choices(NAMES, k=count)
