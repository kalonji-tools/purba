import os

from folders import given, own


def remove() -> str:
    given().rmdir()
    return "gone"


def remove_with_its_row() -> str:
    (own() / "row").unlink()
    return remove()


def test_a_reading_removes_the_directory() -> None:
    here = own()
    (here / "row").write_text("1")
    assert os.listdir(here) == ["row"]
    assert remove_with_its_row() == "gone"


def test_the_act_removes_the_directory() -> None:
    got = remove()
    assert got == "gone"
