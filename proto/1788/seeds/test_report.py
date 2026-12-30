import tempfile
from pathlib import Path

from shop.ledger import Ledger


def test_a_report_follows_each_sale() -> None:
    here = Path(tempfile.gettempdir())
    ledger = Ledger(here)
    ledger.sell(7)
    assert ledger.total() == 7
    assert ledger.report() == "1 page"
