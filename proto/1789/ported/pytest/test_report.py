from pathlib import Path

import pytest

from shop.report import total, write_report


@pytest.fixture
def sales() -> list[int]:
    return [3, 4]


@pytest.fixture
def report(sales: list[int]) -> Path:
    return write_report("sales", sales)


def test_a_report_holds_a_line_for_each_sale(report: Path) -> None:
    lines = report.read_text().splitlines()
    assert lines == ["3", "4"]


def test_the_total_adds_each_sale(sales: list[int]) -> None:
    got = total(sales)
    assert got == 7
