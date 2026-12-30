from shop.drafts import discard


def test_a_discarded_draft_is_gone() -> None:
    left = discard("old.txt")
    assert left == ["new.txt"]
