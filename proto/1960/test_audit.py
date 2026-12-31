import shop.audit


def test_logs() -> None:
    got = shop.audit.LOADED
    assert got > 0
