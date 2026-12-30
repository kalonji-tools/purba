from pathlib import Path

from purba import use


def config() -> dict[str, str]:
    return {"name": "shop"}


def report(settings: dict[str, str] = use(config)) -> Path:
    path = Path("report.csv")
    path.write_text(settings["name"])
    return path


def test_exports(path: Path = use(report)) -> None:
    got = path.read_text()

    assert got == "shop"


def test_many() -> None:
    for number in range(500):
        Path(f"part-{number:03}.txt").write_text("a")
    got = Path("part-000.txt").read_text()

    assert got == "a"
