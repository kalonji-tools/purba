from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from shop.printer import clean, render


class Ledger:
    def __init__(self, folder: Path) -> None:
        self.folder = folder
        self.file = folder / "sales"
        self.file.write_text("")

    def sell(self, amount: int) -> None:
        with self.file.open("a") as file:
            file.write(f"{amount}\n")

    def total(self) -> int:
        return sum(int(line) for line in self.file.read_text().split())

    def report(self) -> str:
        return render(self.folder)


@contextmanager
def open_ledger(folder: Path) -> Iterator[Ledger]:
    try:
        yield Ledger(folder)
    finally:
        clean(folder)
