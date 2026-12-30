from shop.ledger import Ledger


def test_an_archive_counts_its_sales(ledger: Ledger) -> None:
    ledger.sell(3)
    ledger.sell(4)

    assert ledger.archive() == "2 sales"
