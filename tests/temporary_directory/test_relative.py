import os
from pathlib import Path

from folders import own


def test_moves() -> None:
    here = own()
    with Path("../seen.txt").open("a") as file:
        file.write(f"{here}\n")
    os.chdir("/")
    assert here.is_dir() is True
