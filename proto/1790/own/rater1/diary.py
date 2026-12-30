from pathlib import Path


class Diary:
    def __init__(self, path: Path) -> None:
        self.file = path.open("w+")

    def note(self, line: str) -> None:
        self.file.write(line + "\n")

    def text(self) -> str:
        self.file.seek(0)
        return self.file.read()

    def last(self) -> str:
        with self.file:
            return self.text().splitlines()[-1]
