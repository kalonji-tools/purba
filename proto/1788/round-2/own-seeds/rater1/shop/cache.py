from pathlib import Path


class Cache:
    def __init__(self, folder: Path) -> None:
        self.folder = folder / "cache"
        self.folder.mkdir()
        (self.folder / "price").write_text("7")

    def price(self) -> str:
        return (self.folder / "price").read_text()

    def close(self) -> str:
        """Closes the cache: from here on, nobody may even list it."""
        self.folder.chmod(0o000)
        return "closed"
