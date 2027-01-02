import json
import time
from pathlib import Path


def backup() -> int:
    folder = Path("backup")
    folder.mkdir(exist_ok=True)
    for day in range(1, 5):
        (folder / f"prices-{day}.json").write_text("{}\n")
        time.sleep(0.005)
    return day


def journal() -> int:
    folder = Path("backup/log")
    folder.mkdir(parents=True, exist_ok=True)
    for day in range(1, 4):
        (folder / f"day-{day}.txt").write_text(f"{day}\n")
        time.sleep(0.005)
    return day


def archive() -> int:
    Path("archive").mkdir(exist_ok=True)
    old = sorted(Path("shelf").glob("old-*.txt"))
    for path in old:
        path.rename(Path("archive") / path.name)
        time.sleep(0.003)
    return len(old)


def recount() -> int:
    paths = sorted(Path("packages").glob("*/package.json"))
    for path in paths:
        package = json.loads(path.read_text())
        package["count"] = 1
        path.write_text(json.dumps(package) + "\n")
        time.sleep(0.004)
    return len(paths)


def on_shelf() -> int:
    time.sleep(0.06)
    return sum(1 for _ in Path("shelf").glob("old-*.txt"))


def area(width: int, depth: int) -> int:
    time.sleep(0.03)
    return width * depth
