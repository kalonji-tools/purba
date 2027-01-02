import json
import shutil
import time
from pathlib import Path


def move_old() -> int:
    folder = Path("archive") / "2026"
    folder.mkdir(parents=True, exist_ok=True)
    old = sorted(Path("shelf").glob("old-*.txt"))
    for path in old:
        path.rename(folder / path.name)
        time.sleep(0.005)
    return len(old)


def bump(names: list[str]) -> int:
    for name in names:
        path = Path("packages") / name / "package.json"
        package = json.loads(path.read_text())
        package["version"] += 1
        path.write_text(json.dumps(package) + "\n")
        time.sleep(0.005)
    return len(names)


def thumbs(item: str) -> int:
    folder = Path("thumbs")
    folder.mkdir(exist_ok=True)
    for size in range(1, 5):
        (folder / f"{item}-{size}.png").write_text(item)
        time.sleep(0.01)
    return size


def drop(name: str) -> str:
    folder = Path("packages") / name
    shutil.rmtree(folder)
    time.sleep(0.02)
    return name


def draft(text: str) -> str:
    path = Path("draft.txt")
    path.write_text(text)
    time.sleep(0.02)
    read = path.read_text()
    path.unlink()
    return read


def wait(number: int) -> int:
    time.sleep(0.03)
    return number
