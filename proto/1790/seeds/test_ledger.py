from purba import use

from shop.ledger import Ledger
from stocks import LedgerFile


def test_an_archive_counts_its_sales(ledger: Ledger = use(LedgerFile)) -> None:
    ledger.sell(3)
    ledger.sell(4)

    assert ledger.archive() == "2 sales"
