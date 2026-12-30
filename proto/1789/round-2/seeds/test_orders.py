from shop.orders import send


def test_a_sent_order_goes_to_done() -> None:
    folder = send("order-1.json")
    assert folder == "done"
