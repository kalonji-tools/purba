"""Keeps notes, and saves them as the program ends."""

import atexit
from pathlib import Path


class Journal:
    def __init__(self, path: Path | None = None) -> None:
        self.path = path
        self.notes: list[str] = []
        atexit.register(self.save)

    def note(self, text: str) -> int:
        self.notes.append(text)
        return len(self.notes)

    def save(self) -> None:
        if self.path is None:
            raise LookupError(f"no file for {len(self.notes)} notes")
        self.path.write_text("\n".join(self.notes))


def first_note(text: str) -> int:
    return Journal().note(text)
