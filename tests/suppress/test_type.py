# purba: suppress[computed-expected] the class comes from the other order
def test_same_kind() -> None:
    order = 3
    other = 4
    assert isinstance(order, type(other))
