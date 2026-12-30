from pathlib import Path

from folders import count, given, lock, own, replayed

# Each of the first two cases would read its second expectation by a replay.


def test_passes() -> None:
    count("passes")
    replayed()
    box = lock(own() / "box")
    assert box.name == "box"
    assert box.is_dir() is True


def test_fails() -> None:
    count("fails")
    replayed()
    box = lock(own() / "box")
    assert box.name == "chest"
    assert box.is_dir() is True


# Nobody can list the folder, so the folder itself is what stays.
def test_unlisted() -> None:
    box = lock(own() / "box", 0)
    assert box.name == "box"


# What stays is the link. Nobody can list the folder that it names, outside the directory.
def test_a_link_in_a_locked_folder() -> None:
    shut = lock(Path("shut"), 0)
    box = own() / "box"
    box.mkdir()
    (box / "link").symlink_to(shut.absolute())
    box.chmod(0o500)
    assert box.name == "box"


def test_locks_the_directory_itself() -> None:
    here = given()
    here.chmod(0)
    assert here.exists() is True
