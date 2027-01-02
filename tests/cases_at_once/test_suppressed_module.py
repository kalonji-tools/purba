# purba: suppress-module[file-changed-in-tree] a later run reads each file

from pathlib import Path

from own import runs


def test_one() -> None:
    Path("one.txt").write_text("of this run")
    assert runs("one") == "one"


def test_two() -> None:
    Path("two.txt").write_text("of this run")
    assert runs("two") == "two"
