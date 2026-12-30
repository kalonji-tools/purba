from pathlib import Path

CACHE = Path("cache")


def draw(count: int) -> int:
    CACHE.mkdir(exist_ok=True)
    for number in range(count):
        (CACHE / f"thumb-{number:02}.txt").write_text("#")
    return count
