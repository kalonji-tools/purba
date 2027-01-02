import json
import time
from pathlib import Path


def archive() -> int:
    """Move each old item of the shelf to the archive."""
    folder = Path("archive")
    folder.mkdir(exist_ok=True)
    old = sorted(Path("shelf").glob("old-*.txt"))
    for path in old:
        path.rename(folder / path.name)
        time.sleep(0.005)
    return len(old)


def stamp(year: int) -> int:
    """Write the year into each package and into the prices."""
    paths = [*sorted(Path("packages").glob("*/package.json")), Path("prices.json")]
    for path in paths:
        data = json.loads(path.read_text())
        data["year"] = year
        path.write_text(json.dumps(data))
        time.sleep(0.004)
    return len(paths)


def draw(kind: str, count: int) -> int:
    folder = Path("out")
    folder.mkdir(exist_ok=True)
    for index in range(1, count + 1):
        (folder / f"{kind}-{index}.png").write_bytes(b"png")
        time.sleep(0.008)
    return count


def rate(country: str) -> int:
    time.sleep(0.03)
    return {"nl": 21, "de": 19}[country]
