from pathlib import Path

import oxitest
from oxitest import Fixture

from shop.report import write_report

fx = oxitest.Fixtures()


@fx.fixture
def sales() -> list[int]:
    return [3, 4]


@fx.fixture
def report(sales: Fixture[list[int]]) -> Path:
    return write_report("sales", sales)
