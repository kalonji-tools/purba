import time
from pathlib import Path


def report(days: int) -> int:
    Path("reports").mkdir(exist_ok=True)
    for day in range(1, days + 1):
        Path(f"reports/day-{day}.txt").write_text(f"day {day}\n")
        time.sleep(0.01)
    return days


def backup(copies: int) -> int:
    text = Path("prices.json").read_text()
    Path("backup").mkdir(exist_ok=True)
    for copy in range(1, copies + 1):
        Path(f"backup/prices-{copy}.json").write_text(text)
        time.sleep(0.01)
    return copies


def stamp(date: str) -> int:
    pages = sorted(Path("catalog").glob("*.txt"))
    for page in pages:
        page.write_text(f"{page.read_text()}{date}\n")
        time.sleep(0.01)
    return len(pages)


def archive() -> int:
    Path("archive").mkdir(exist_ok=True)
    old = sorted(Path("shelf").glob("old-*.txt"))
    for path in old:
        path.rename(Path("archive") / path.name)
        time.sleep(0.01)
    return len(old)


def weight(item: str) -> int:
    time.sleep(0.05)
    return {"mug": 300, "cup": 200}[item]
