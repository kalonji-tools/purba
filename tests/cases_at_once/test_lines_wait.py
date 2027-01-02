import os
import time
from pathlib import Path

HOW = os.environ.get("HOW", "")


def hangs(mark: str) -> None:
    try:
        Path(mark).touch()
        time.sleep(60)
    finally:
        if HOW == "goes on":
            time.sleep(60)


# The lines of the two after it wait, since it still runs at the interrupt.
def test_hangs() -> None:
    hangs("../first")


def test_fails() -> None:
    print("what it wrote")
    got = 1
    assert got == 2


def test_passes() -> None:
    got = 1
    assert got == 1


# The interrupt comes once this one runs.
def test_hangs_too() -> None:
    hangs("../marker")


def test_never_starts() -> None:
    got = 1
    assert got == 1
