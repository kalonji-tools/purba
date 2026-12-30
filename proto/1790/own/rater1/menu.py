class Menu:
    def __init__(self) -> None:
        self.dishes: list[tuple[int, str]] = []

    def add(self, price: int, dish: str) -> None:
        self.dishes.append((price, dish))

    def size(self) -> int:
        return len(self.dishes)

    def cheapest(self) -> str:
        self.dishes.sort()
        return self.dishes[0][1]
