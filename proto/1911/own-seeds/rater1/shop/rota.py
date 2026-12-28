import random

STAFF = ["Gus", "Hal", "Ivy", "Jon", "Kim"]


def week() -> list[str]:
    """The staff in the order they work, one day each."""
    order = list(STAFF)
    random.shuffle(order)
    return order


def doubles(weeks: int) -> list[str]:
    """Who works the last day of one week and the first day of the next."""
    plan = [week() for _ in range(weeks)]
    return [a[-1] for a, b in zip(plan, plan[1:]) if a[-1] == b[0]]
