from pathlib import Path

FOLDER = Path("drafts")


def discard(name: str) -> list[str]:
    (FOLDER / name).unlink()
    return sorted(path.name for path in FOLDER.iterdir())
