from pathlib import Path

from conftest import report, sales
from oxitest import Fixture

from shop.report import total


def test_a_report_holds_a_line_for_each_sale(report: Fixture[Path]) -> None:
    lines = report.read_text().splitlines()
    assert lines == ["3", "4"]


def test_the_total_adds_each_sale(sales: Fixture[list[int]]) -> None:
    got = total(sales)
    assert got == 7
