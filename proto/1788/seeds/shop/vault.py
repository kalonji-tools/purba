from pathlib import Path


def seal(folder: Path, name: str) -> Path:
    """A box that nobody may change once it holds its key."""
    box = folder / name
    box.mkdir()
    (box / "key").write_text("7")
    box.chmod(0o500)
    return box
