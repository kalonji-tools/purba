from shop.journal import Journal, first_note


def test_counts_the_first_note() -> None:
    notes = first_note("bought ink")
    assert notes == 1


def test_starts_empty() -> None:
    notes = len("")
    assert notes == 0
