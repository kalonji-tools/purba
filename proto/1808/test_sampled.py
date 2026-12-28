from purba import case


def test_price(cents: int, want: str) -> None:
    text = f"{cents / 100:.2f}"
    breakpoint()
    assert text == want


low = case(test_price, cents=5, want="0.05")
high = case(test_price, cents=500, want="5.00")
