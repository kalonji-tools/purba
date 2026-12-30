from pathlib import Path

from shop.ledger import open_ledger


def test_a_ledger_totals_and_reports(tmp_path: Path) -> None:
    here = tmp_path
    with open_ledger(here) as ledger:
        ledger.sell(7)
        ledger.sell(5)
        assert ledger.total() == 12
        assert ledger.report() == "1 page"
