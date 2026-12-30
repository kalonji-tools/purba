from pathlib import Path


class Ledger:
    def __init__(self, path: Path) -> None:
        self.path = path
        path.write_text("")

    def sell(self, amount: int) -> None:
        with self.path.open("a") as file:
            file.write(f"{amount}\n")

    def archive(self) -> str:
        sales = self.path.read_text().splitlines()
        self.path.rename(self.path.with_suffix(".old"))
        return f"{len(sales)} sales"
