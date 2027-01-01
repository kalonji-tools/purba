import os
from pathlib import Path

from folders import count, own


def test_a_working_directory_that_is_gone() -> None:
    count("gone")
    box = own() / "box"
    box.mkdir()
    os.chdir(box)
    box.rmdir()
    assert box.name == "box"
    assert box.exists() is False


def test_one_outside_the_temporary_directory() -> None:
    count("outside")
    box = Path("../box").absolute()
    box.mkdir()
    os.chdir(box)
    box.rmdir()
    assert box.name == "box"
    assert box.exists() is False
