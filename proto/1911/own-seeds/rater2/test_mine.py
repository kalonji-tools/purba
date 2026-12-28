from shop.raffle import prize, repeated, tickets


def test_no_ticket_is_sold_twice() -> None:
    twice = repeated(tickets(24))
    assert twice == []


def test_second_prize_is_half() -> None:
    amount = prize(2)
    assert amount == 50
