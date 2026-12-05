"""Item 7 of #1437: the runner walks the folder it started in before and after each case. check.sh
writes touched.txt before the run, and removes it and leftover.txt after."""

from __future__ import annotations

from pathlib import Path


def test_leaves_a_file() -> None:
    """FAIL: its check holds. Says "the case made or changed leftover.txt, which is kept" """
    Path("leftover.txt").write_text("left\n")
    assert Path("leftover.txt").read_text() == "left\n"


def test_changes_a_file() -> None:
    """FAIL. Says "the case made or changed touched.txt, which is kept" """
    with open("touched.txt", "a") as f:
        f.write("more\n")
    assert Path("touched.txt").read_text().endswith("more\n") is True


def test_runs_after_them() -> None:
    """PASS: a file left in the tree blocks no later case."""
    total = 1 + 1
    assert total == 2
