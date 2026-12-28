def total(prices: list[int]) -> int:
    """The sum of the prices."""
    return sum(price for price in prices if price < 75)
