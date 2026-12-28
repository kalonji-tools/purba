import random

DRUM = random.Random()


def draw() -> int:
    """A ticket from the drum, 1 to 200."""
    return DRUM.randint(1, 200)


def printed(ticket: int) -> str:
    """The ticket number in three digits."""
    return f"{ticket:02}"


def misprints(tickets: list[int]) -> list[int]:
    """The tickets whose printed number has no three digits."""
    return [ticket for ticket in tickets if len(printed(ticket)) != 3]
