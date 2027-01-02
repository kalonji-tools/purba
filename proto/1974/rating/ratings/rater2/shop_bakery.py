import time
from pathlib import Path


def print_menus(days: list[str]) -> int:
    for day in days:
        Path(f"menu-{day}.txt").write_text(f"{day}: bread\n")
        time.sleep(0.01)
    return len(days)


def print_receipts(count: int) -> int:
    for order in range(1, count + 1):
        Path(f"a-receipt-{order}.txt").write_text(f"receipt {order}\n")
        time.sleep(0.01)
    return count


def relabel_shelf() -> int:
    old = sorted(Path("shelf").glob("old-*.txt"))
    for path in old:
        path.write_text("stale\n")
        time.sleep(0.01)
    return len(old)


def archive_prices() -> str:
    return Path("prices.json").rename("prices.bak").name


def weigh(grams: int) -> float:
    time.sleep(0.04)
    return grams / 1000
