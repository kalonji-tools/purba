import shutil
import time
from pathlib import Path


def close_year(year: int) -> int:
    """Move the orders of a year to the archive: removes four files, makes four."""
    target = Path("archive") / str(year)
    target.mkdir(parents=True, exist_ok=True)
    paths = sorted(Path("orders").glob(f"{year}-*.csv"))
    for path in paths:
        shutil.move(path, target / path.name)
        time.sleep(0.015)
    return len(paths)


def greet(word: str) -> int:
    """Change the three texts in place, one after another."""
    paths = sorted(Path("texts").glob("*.txt"))
    for path in paths:
        path.write_text(path.read_text() + f"{word}\n")
        time.sleep(0.02)
    return len(paths)


def publish() -> Path:
    """Make a page, a picture and a table, in two folders."""
    Path("site/img").mkdir(parents=True, exist_ok=True)
    for name in ("site/index.html", "site/img/chart 1.svg", "site/table.csv"):
        Path(name).write_text("x")
        time.sleep(0.02)
    return Path("site/index.html")


def sign(name: str) -> str:
    """Change one of the three texts that greet changes too."""
    time.sleep(0.02)
    path = Path("texts/en.txt")
    path.write_text(path.read_text() + f"-- {name}\n")
    return name


def slow_add(left: int, right: int) -> int:
    time.sleep(0.06)
    return left + right
