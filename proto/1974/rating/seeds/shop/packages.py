import json
import time
from pathlib import Path


def write_schemas() -> int:
    folders = sorted(Path("packages").iterdir())
    for folder in folders:
        (folder / "schema.json").write_text('{"type": "object"}\n')
        time.sleep(0.006)
    return len(folders)


def release(name: str) -> int:
    path = Path("packages") / name / "package.json"
    package = json.loads(path.read_text())
    package["version"] += 1
    path.write_text(json.dumps(package) + "\n")
    time.sleep(0.02)
    return package["version"]


def names() -> int:
    time.sleep(0.03)
    return sum(1 for _ in Path("packages").iterdir())


def slug(text: str) -> str:
    time.sleep(0.03)
    return text.lower().replace(" ", "-")
