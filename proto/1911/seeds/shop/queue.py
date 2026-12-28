import random
import time

PEOPLE = ["Ann", "Ben", "Cas", "Dee", "Eve", "Fay"]


def first() -> str:
    """Who is served first."""
    return random.choice(PEOPLE)


def served(minutes: int) -> int:
    """Waits, and says how many were served."""
    time.sleep(60 * minutes)
    return minutes
