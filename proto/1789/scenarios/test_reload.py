import logging
from pathlib import Path

HANDLER = logging.FileHandler("app.log", mode="w")


def test_one() -> None:
    got = 1 + 1

    assert got == 2


def test_two() -> None:
    got = 1 + 2

    assert got == 3
