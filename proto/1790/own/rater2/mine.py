from pathlib import Path


class Basket:
    def __init__(self) -> None:
        self.prices: list[int] = []

    def add(self, price: int) -> None:
        self.prices.append(price)

    def count(self) -> int:
        return len(self.prices)

    def cheapest(self) -> int:
        self.prices.sort()  # sorts the basket of the caller, in place
        return self.prices[0]


class Receipt:
    def __init__(self, path: Path) -> None:
        self.path = path
        self.file = path.open("w+")

    def print(self, line: str) -> None:
        self.file.write(line + "\n")
        self.file.flush()

    def text(self) -> str:
        with self.file as file:  # closes the file when it has read it
            file.seek(0)
            return file.read()
