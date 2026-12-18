class Order:
    def __init__(self, total: int) -> None:
        self.total = total


def checkout(name: str) -> Order:
    return Order(len(name))


def handle(name: str) -> str:
    return f"{name}-lee"
