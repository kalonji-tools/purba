from pathlib import Path


def freeze(folder: Path) -> str:
    """Locks the folder it was given."""
    (folder / "index").write_text("3")
    folder.chmod(0o500)
    return "frozen"


def hide(folder: Path) -> str:
    """A cache that nobody may list."""
    cache = folder / "cache" / "ab"
    cache.mkdir(parents=True)
    for name in ("one", "two", "three"):
        (cache / name).write_text(name)
    cache.chmod(0o000)
    return "hidden"


def note(folder: Path) -> str:
    (folder / "note").write_text("x")
    return "noted"
