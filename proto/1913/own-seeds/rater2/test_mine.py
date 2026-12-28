from shop.raffle import draw


def test_five_tickets_win() -> None:
    count = len(draw(5))
    assert count == 5


def test_no_ticket_wins_twice() -> None:
    winners = draw(5)
    twice = [ticket for ticket in winners if winners.count(ticket) > 1]
    assert twice == []
