import os
from pathlib import Path

from folders import given, own

# Each test but the last puts a link to `outside`, a folder beside this file, in the place
# of the directory. What `outside` holds is not of the case.


def swap() -> str:
    here = given()
    here.rmdir()
    here.symlink_to(Path(__file__).resolve().parent / "outside")
    return "swapped"


def swap_with_its_row() -> str:
    (own() / "row").unlink()
    return swap()


def test_a_reading_swaps_the_directory() -> None:
    here = own()
    (here / "row").write_text("1")
    assert os.listdir(here) == ["row"]
    assert swap_with_its_row() == "swapped"


def test_the_act_swaps_the_directory() -> None:
    got = swap()
    assert got == "swapped"


def test_a_file_in_the_place_of_the_directory() -> None:
    here = given()
    here.rmdir()
    here.write_text("1")
    assert here.read_text() == "1"
