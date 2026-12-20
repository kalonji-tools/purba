from purba import case

from app import Account


def test_account(name: str, expect: str) -> None:
    account = Account(name)
    assert name.lower() == expect


ann = case(test_account, name="Ann", expect="ann")
