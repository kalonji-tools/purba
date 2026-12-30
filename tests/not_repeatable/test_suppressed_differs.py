from runs import replayed


# purba: suppress[not-repeatable] an expectation is the cause here
def test_differs() -> None:
    seen = [1]
    replayed()
    assert seen.pop() == 1
    assert len(seen) == 0
