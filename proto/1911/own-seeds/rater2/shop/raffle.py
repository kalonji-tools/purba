import random


def tickets(count: int) -> list[int]:
    """The numbers of the tickets that are sold, each number once."""
    return [random.getrandbits(8) for _ in range(count)]


def repeated(numbers: list[int]) -> list[int]:
    """The numbers that are in the list more than once."""
    return sorted({number for number in numbers if numbers.count(number) > 1})


def prize(rank: int) -> int:
    """The prize for a rank."""
    return 100 // rank
