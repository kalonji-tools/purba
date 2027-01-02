import json
import time
from pathlib import Path


def clear_old() -> int:
    old = sorted(Path("shelf").glob("old-*.txt"))
    for path in old:
        path.unlink()
    return len(old)


def raise_price(item: str, by: int) -> int:
    path = Path("prices.json")
    prices = json.loads(path.read_text())
    prices[item] += by
    path.write_text(json.dumps(prices))
    return prices[item]


def note_sale(item: str) -> str:
    time.sleep(0.03)
    with Path("sales.log").open("a") as log:
        log.write(f"{item}\n")
    return item


def in_stock(item: str) -> int:
    time.sleep(0.05)
    return {"mug": 3, "cup": 1}.get(item, 0)
