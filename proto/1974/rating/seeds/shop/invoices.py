import time
from pathlib import Path


def number(year: int, order: int) -> str:
    return f"{year}-{order:03}"


def total(lines: list[int]) -> int:
    time.sleep(0.03)
    return sum(lines)


def discount(price: int) -> int:
    time.sleep(0.03)
    return price - price // 20


def customer(name: str) -> str:
    time.sleep(0.03)
    return name.strip()


def export(year: int, orders: int) -> list[Path]:
    folder = Path("invoices")
    folder.mkdir(exist_ok=True)
    paths = [folder / f"{number(year, order)}.txt" for order in range(1, orders + 1)]
    for path in paths:
        path.write_text(f"invoice {path.stem}\n")
        time.sleep(0.001)
    return paths
