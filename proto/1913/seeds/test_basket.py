import random

from shop.basket import total

PRICES = random.sample(range(1, 100), 6)


def test_total_counts_each_price() -> None:
    missing = sum(PRICES) - total(PRICES)
    assert missing == 0
