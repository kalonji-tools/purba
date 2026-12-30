from shop.ledger import book


def test_a_booked_sale_adds_to_the_count() -> None:
    count = book("milk", 3)
    assert count == 5
