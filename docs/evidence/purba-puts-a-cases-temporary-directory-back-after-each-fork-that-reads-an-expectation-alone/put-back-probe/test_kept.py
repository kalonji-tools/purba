import os
import subprocess
import tempfile
from pathlib import Path


def row() -> Path:
    path = Path(tempfile.gettempdir()) / "row"
    path.write_text("1")
    os.setxattr(path, "user.note", b"kept")
    return path


def birth(path: Path) -> str:
    return subprocess.run(
        ["stat", "--format=%w", path], check=True, capture_output=True, text=True
    ).stdout


# purba reads the second expectation of each test alone, and puts the directory back,
# before it reads the first.
def test_the_time_of_the_last_change() -> None:
    path = row()
    was = path.stat().st_ctime_ns
    assert (path.stat().st_ctime_ns == was) is True
    assert path.name == "row"


# The fork that reads the second expectation comes before the first put-back.
def test_the_time_of_the_last_change_in_the_first_fork() -> None:
    path = row()
    was = path.stat().st_ctime_ns
    assert path.name == "row"
    assert (path.stat().st_ctime_ns == was) is True


def test_the_time_of_the_birth() -> None:
    path = row()
    was = birth(path)
    assert (birth(path) == was) is True
    assert path.name == "row"


def inodes(box: Path) -> dict[str, int]:
    return {path.name: path.stat().st_ino for path in box.iterdir()}


def test_the_inode_numbers_of_five_files() -> None:
    box = Path(tempfile.gettempdir()) / "five"
    box.mkdir()
    for name in "abcde":
        (box / name).write_text(name)
    was = inodes(box)
    assert (inodes(box) == was) is True
    assert box.name == "five"


def test_an_extended_attribute() -> None:
    path = row()
    assert os.listxattr(path) == ["user.note"]
    assert path.name == "row"


def test_the_time_of_the_last_change_with_no_second_expectation() -> None:
    path = row()
    was = path.stat().st_ctime_ns
    assert (path.stat().st_ctime_ns == was) is True


# The descriptor stays open from the act to the end of the test.
def test_a_descriptor_of_the_directory() -> None:
    path = row()
    folder = os.open(path.parent, os.O_RDONLY)
    assert ("row" in os.listdir(folder)) is True
    assert path.name == "row"


def test_a_descriptor_of_a_folder_in_the_directory() -> None:
    box = Path(tempfile.gettempdir()) / "box"
    box.mkdir()
    folder = os.open(box, os.O_RDONLY)
    os.mkdir(box / "in")
    assert os.listdir(folder) == ["in"]
    assert box.name == "box"
