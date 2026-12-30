import contextlib
import os
import shutil
from pathlib import Path

from folders import append, locked, own

# Each test has a later expectation, so purba puts its directory back.


def unlink(path: Path) -> str:
    path.unlink()
    return "gone"


def test_a_link_to_nothing() -> None:
    link = own() / "link"
    link.symlink_to("nowhere")
    assert os.readlink(link) == "nowhere"
    assert unlink(link) == "gone"


# `outside` is a folder beside this file, which no put-back changes.
def test_a_link_to_a_folder_outside() -> None:
    link = own() / "link"
    link.symlink_to(Path("outside").resolve())
    assert link.is_symlink() is True
    assert unlink(link) == "gone"


# The link stays, so purba meets it as it empties the directory, and as it removes it.
def test_a_link_that_stays() -> None:
    link = own() / "link"
    link.symlink_to(Path("outside").resolve())
    os.utime(link, ns=(5_000, 7_000), follow_symlinks=False)
    assert link.is_symlink() is True
    assert link.lstat().st_mtime_ns == 7_000
    assert append(own() / "row") == 1


def state(path: Path) -> tuple[int, int]:
    is_now = path.stat()
    return is_now.st_mode & 0o777, is_now.st_mtime_ns


def replace(path: Path) -> str:
    if path.is_dir():
        path.chmod(0o700)
        shutil.rmtree(path)
        path.mkdir()
    else:
        path.unlink()
        path.write_text("2")
    return "new"


def test_the_mode_and_the_time_of_a_file() -> None:
    row = own() / "row"
    row.write_text("1")
    os.utime(row, ns=(5_000, 7_000))
    row.chmod(0o400)
    assert state(row) == (0o400, 7_000)
    assert replace(row) == "new"


# The file keeps its group when the user of the run has no other one to give it. In a user
# namespace, the kernel can refuse each other one.
def give_to_another_group(row: Path) -> int:
    for group in set(os.getgroups()) - {row.stat().st_gid}:
        with contextlib.suppress(OSError):
            os.chown(row, -1, group)
    return row.stat().st_gid


def test_the_group_of_a_file() -> None:
    row = own() / "row"
    row.write_text("1")
    group = give_to_another_group(row)
    assert (row.stat().st_gid == group) is True
    assert row.name == "row"


# purba reads the file for its copy, and the copy for each put-back.
def test_the_time_of_the_last_read() -> None:
    row = own() / "row"
    row.write_text("1")
    os.utime(row, ns=(5_000, 7_000))
    assert row.exists() is True
    assert row.name == "row"
    assert row.stat().st_atime_ns == 5_000


def test_the_mode_and_the_time_of_a_folder() -> None:
    box = own() / "box"
    box.mkdir()
    (box / "row").write_text("1")
    box.chmod(0o750)
    os.utime(box, ns=(5_000, 7_000))
    assert state(box) == (0o750, 7_000)
    assert replace(box) == "new"


def test_the_mode_and_the_time_of_the_directory() -> None:
    here = own()
    here.chmod(0o750)
    os.utime(here, ns=(5_000, 7_000))
    assert state(here) == (0o750, 7_000)
    assert append(here / "row") == 1


def test_a_folder_that_a_with_locks() -> None:
    row = own() / "row"
    with locked(own() / "box") as box:
        assert (box / "key").read_text() == "1"
        assert append(row) == 1


def test_a_working_directory_inside() -> None:
    box = own() / "box"
    box.mkdir()
    os.chdir(box)
    Path("row").write_text("1")
    assert Path("row").read_text() == "1"
    assert append(Path("row")) == 2
