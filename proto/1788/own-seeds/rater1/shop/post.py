from pathlib import Path


class Office:
    """Has a drop box: anyone may put a letter in, nobody may look inside."""

    def __init__(self, folder: Path) -> None:
        self.folder = folder
        self.stamps = 3

    def post(self, letter: str) -> str:
        self.stamps -= 1
        box = self.folder / "dropbox"
        box.mkdir()
        (box / "letter").write_text(letter)
        box.chmod(0o300)
        return "posted"
