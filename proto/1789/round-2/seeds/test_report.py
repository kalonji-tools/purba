from pathlib import Path

from purba import use

from shop.report import total, write_report


def sales() -> list[int]:
    return [3, 4]


def report(rows: list[int] = use(sales)) -> Path:
    return write_report("sales", rows)


def test_a_report_holds_a_line_for_each_sale(path: Path = use(report)) -> None:
    lines = path.read_text().splitlines()
    assert lines == ["3", "4"]


def test_the_total_adds_each_sale(rows: list[int] = use(sales)) -> None:
    got = total(rows)
    assert got == 7
