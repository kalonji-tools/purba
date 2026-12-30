from pathlib import Path


def write_report(name: str, rows: list[int]) -> Path:
    path = Path(f"{name}.csv")
    path.write_text("".join(f"{row}\n" for row in rows))
    return path


def total(rows: list[int]) -> int:
    return sum(rows)
