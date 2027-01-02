from own import runs


def test_before() -> None:
    assert runs("before") == "before"
