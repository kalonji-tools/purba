from shop.raffle import draw


def test_a_ticket_is_at_most_1000() -> None:
    ticket = draw()
    assert ticket <= 1000
