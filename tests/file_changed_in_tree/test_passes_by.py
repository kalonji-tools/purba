from pathlib import Path

FOLDERS = ("sub/tools", "sub/tools/lib", "sub/__pycache__", ".purba", ".git")


def test_makes_five() -> None:
    got = [Path(folder, "made").write_text("a") for folder in FOLDERS]
    assert got == [1, 1, 1, 1, 1]
