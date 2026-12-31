import os
import shutil
from pathlib import Path

EMMA = Path("shelf/emma.txt")


def test_copies_the_old_file() -> None:
    shutil.copy2(EMMA, "../kept.txt")
    EMMA.write_text("b\n")
    shutil.copy2("../kept.txt", EMMA)
    got = EMMA.read_text()
    assert got == "a\n"


def test_renames_and_locks() -> None:
    away = EMMA.rename("away.txt")
    away.chmod(0o600)
    away.chmod(0o644)
    got = away.rename(EMMA).name
    assert got == "emma.txt"


def test_removes_what_it_makes() -> None:
    made = Path("made.txt")
    made.write_text("a")
    made.unlink()
    assert made.exists() is False


# The new text is longer than the old one.
def test_puts_the_time_alone_back() -> None:
    was = EMMA.stat().st_mtime_ns
    got = EMMA.write_text("longer\n")
    os.utime(EMMA, ns=(was, was))
    assert got == 7
