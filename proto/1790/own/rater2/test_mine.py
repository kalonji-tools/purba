from purba import use

from shop.mine import Basket, Receipt
from stocks import BasketStock, ReceiptFile


def test_a_basket_knows_its_cheapest_price(basket: Basket = use(BasketStock)) -> None:
    basket.add(9)
    basket.add(2)
    basket.add(5)

    assert basket.count() == 3
    assert basket.cheapest() == 2


def test_a_receipt_shows_its_lines(receipt: Receipt = use(ReceiptFile)) -> None:
    receipt.print("tea 3")

    assert receipt.text() == "tea 3\n"
