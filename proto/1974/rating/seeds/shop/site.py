import time
from pathlib import Path


def build(pages: list[str]) -> int:
    made = 0
    for page in pages:
        folder = Path("site") / page
        folder.mkdir(parents=True, exist_ok=True)
        for name in ("index.html", "style.css"):
            (folder / name).write_text(f"{page} {name}\n")
            made += 1
            time.sleep(0.002)
    return made


def receipt(order: int) -> str:
    path = Path(f"receipt-{order}.txt")
    path.write_text(f"order {order}\n")
    time.sleep(0.02)
    return path.stem


def report(week: int) -> int:
    folder = Path("reports")
    folder.mkdir(exist_ok=True)
    for day in range(1, 6):
        (folder / f"week-{week}-{day}.csv").write_text("0\n")
        time.sleep(0.004)
    return day


def title(text: str) -> str:
    time.sleep(0.03)
    return text.title()
