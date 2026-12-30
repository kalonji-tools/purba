import os

from folders import count, own


def test_a_file_that_nobody_reads() -> None:
    count("unreadable")
    row = own() / "row"
    row.write_text("1")
    row.chmod(0)
    assert row.stat().st_size == 1
    assert row.exists() is True


# A process stays in a folder that it cannot enter again.
def test_a_working_directory_that_nobody_enters() -> None:
    count("closed")
    box = own() / "box"
    box.mkdir()
    os.chdir(box)
    box.chmod(0o600)
    assert box.name == "box"
    assert box.is_dir() is True
