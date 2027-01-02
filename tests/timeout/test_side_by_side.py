import time
from pathlib import Path


def seen(what: str) -> None:
    with Path("../seen").open("a") as file:
        file.write(f"{what}\n")


# Its cleanup shows that purba keeps what two cases write at once apart.
def hangs(name: str) -> None:
    print(f"the {name} one")
    seen("starts")
    time.sleep(0.2)
    try:
        time.sleep(60)
    finally:
        print(f"the cleanup of the {name} one")
        seen("ends")


def test_hangs() -> None:
    hangs("first")


# purba: timeout[6 s]
def test_ends() -> None:
    time.sleep(3.5)
    assert 1 == 1


def test_hangs_too() -> None:
    hangs("second")


# It starts after one of the others ended, and takes its seat with a whole limit of its own.
# purba: timeout[6 s]
def test_starts_later() -> None:
    time.sleep(4.5)
    assert 1 == 1
