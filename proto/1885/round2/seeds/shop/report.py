"""Writes the report of a day."""


def write_report(path: str, text: str) -> int:
    report = open(path, "w", encoding="utf-8")
    return report.write(text)


def sold(count: int, name: str) -> str:
    return f"{count} {name} sold"
