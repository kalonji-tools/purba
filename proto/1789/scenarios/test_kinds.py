import os
import shutil
from pathlib import Path


def test_makes() -> None:
    Path("deep/new.txt").write_text("a")
    got = Path("deep/new.txt").exists()

    assert got == True


def test_changes() -> None:
    Path("old.txt").write_text("OLD\n")
    got = Path("old.txt").read_text()

    assert got == "OLD\n"


def test_removes() -> None:
    Path("kept.txt").unlink()
    got = Path("kept.txt").exists()

    assert got == False


def test_renames() -> None:
    Path("old.txt").rename("renamed.txt")
    got = Path("old.txt").exists()

    assert got == False


def test_three_files() -> None:
    for name in ("a.txt", "b.txt", "c.txt"):
        Path(name).write_text(name)
    got = Path("a.txt").read_text()

    assert got == "a.txt"


def test_empty_folder() -> None:
    Path("empty").mkdir()
    got = Path("empty").is_dir()

    assert got == True


def test_cleans_up() -> None:
    Path("tmp.txt").write_text("a")
    got = Path("tmp.txt").read_text()
    Path("tmp.txt").unlink()

    assert got == "a"


def test_link_to_a_folder() -> None:
    Path("link").symlink_to("deep")
    got = Path("link").is_symlink()

    assert got == True


def test_mode() -> None:
    os.chmod("deep/er/file.txt", 0o600)
    got = Path("deep/er/file.txt").read_text()

    assert got == "x\n"


def test_locks_a_folder() -> None:
    os.chmod("deep/er", 0)
    got = os.access("deep/er", os.R_OK)

    assert got == False


def test_after_the_lock() -> None:
    os.chmod("deep/er", 0o755)
    got = os.access("deep/er", os.R_OK)

    assert got == True


def test_passed_by() -> None:
    Path(".venv/lib/x.py").write_text("a")
    Path("__pycache__/x.pyc").write_text("a")
    got = Path(".venv/lib/x.py").read_text()

    assert got == "a"


def test_fails_and_makes() -> None:
    Path("beside.txt").write_text("a")
    got = Path("beside.txt").read_text()

    assert got == "b"


# purba: suppress[file-changed-in-tree] the log is the point of this test
def test_suppressed() -> None:
    Path("log.txt").write_text("a")
    got = Path("log.txt").read_text()

    assert got == "a"


def test_last() -> None:
    got = Path("log.txt").exists()

    assert got == True
