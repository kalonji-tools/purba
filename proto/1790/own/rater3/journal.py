from pathlib import Path


class Journal:
    def __init__(self, path: Path) -> None:
        self.path = path
        self.file = path.open("w+")
        self.last = ""

    def note(self, text: str) -> None:
        self.file.write(f"{text}\n")
        self.last = text
