"""Writes a report to a file."""


def write_report(path: str, text: str) -> int:
    report = open(path, "w")
    return report.write(text)
