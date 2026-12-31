from purba import use
from shop.report import send_until_it_works
from shop.stock import Stock


def test_sends_the_report(stock: dict = use(Stock)) -> None:
    stock["pears"] = 4
    sent = send_until_it_works(stock)
    assert sent == "sent"


def test_starts_with_five_pears(stock: dict = use(Stock)) -> None:
    pears = stock["pears"]
    assert pears == 5
